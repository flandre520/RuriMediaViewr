use reqwest::{header::LOCATION, redirect::Policy, Client};
use semver::Version;
use std::{fs, io, path::Path, process::Command, time::Duration};
use tauri::{async_runtime::Mutex, ipc::Channel, AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

const RELEASES: &str = "https://github.com/flandre520/RuriMediaViewr/releases";
const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const INSTALLER: &str = "windows-x86_64-nsis";
const PORTABLE: &str = "windows-x86_64-portable";
const STAGING_PREFIX: &str = ".ruri-update-";
const STAGING_ENV: &str = "RURI_UPDATE_STAGING";

// Only Rust chooses the target, URL and signature. Never install bytes supplied by the webview.
pub type PendingUpdate = Mutex<Option<Update>>;

fn release_version(location: &str) -> Option<Version> {
    let tag = location.strip_prefix(RELEASES)?.strip_prefix("/tag/v")?;
    let version = Version::parse(tag).ok()?;
    (version.pre.is_empty() && version.build.is_empty()).then_some(version)
}

async fn latest_version() -> Result<Version, String> {
    // Older releases have no latest.json. Resolve Latest before requesting a pinned manifest.
    let response = Client::builder()
        .user_agent(concat!("RuriMediaViewr/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .redirect(Policy::none())
        .timeout(CHECK_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?
        .get(format!("{RELEASES}/latest"))
        .send()
        .await
        .map_err(|e| format!("无法连接 GitHub，请检查网络后重试。\n{e}"))?;
    if !response.status().is_redirection() {
        return Err(format!("无法获取 GitHub 发布信息（{}）", response.status()));
    }
    response
        .headers()
        .get(LOCATION)
        .and_then(|h| h.to_str().ok())
        .and_then(release_version)
        .ok_or_else(|| "无法识别 GitHub 发布的版本号".into())
}

fn update_target(exe: &Path) -> &'static str {
    // The portable binary and the one bundled by NSIS have the same embedded bundle type.
    let installed = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\RuriMediaViewr")
        .and_then(|key| key.get_value::<String, _>("InstallLocation"))
        .and_then(|dir| {
            Path::new(dir.trim_matches('"'))
                .join("RuriMediaViewr.exe")
                .canonicalize()
        });
    match (installed, exe.canonicalize()) {
        (Ok(path), Ok(current)) if path == current => INSTALLER,
        _ => PORTABLE,
    }
}

fn asset_name(target: &str, version: &Version) -> String {
    if target == INSTALLER {
        format!("RuriMediaViewr_{version}_x64-setup.exe")
    } else {
        "RuriMediaViewr.exe".into()
    }
}

fn validate_update(update: &Update, version: &Version, target: &str) -> Result<(), String> {
    let asset = asset_name(target, version);
    let url = format!("{RELEASES}/download/v{version}/{asset}");
    if update.version != version.to_string() || update.download_url.as_str() != url {
        return Err("更新清单中的版本或文件地址不匹配，已取消更新。".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    state: State<'_, PendingUpdate>,
) -> Result<Option<String>, String> {
    let mut pending = state.try_lock().map_err(|_| "更新正在进行中")?;
    *pending = None;
    let version = latest_version().await?;
    if version <= app.package_info().version {
        return Ok(None);
    }
    let target = update_target(&std::env::current_exe().map_err(|e| e.to_string())?);
    let manifest = format!("{RELEASES}/download/v{version}/latest.json");
    let mut update = app
        .updater_builder()
        .target(target)
        .endpoints(vec![manifest.parse().map_err(|_| "更新地址无效")?])
        .and_then(|builder| {
            builder
                .timeout(CHECK_TIMEOUT)
                .configure_client(|client| client.https_only(true))
                .build()
        })
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| format!("无法读取 v{version} 的更新清单，请稍后重试。\n{e}"))?
        .ok_or("更新清单与发布版本不一致")?;
    validate_update(&update, &version, target)?;
    update.timeout = Some(Duration::from_secs(300));
    *pending = Some(update);
    Ok(Some(version.to_string()))
}

#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    state: State<'_, PendingUpdate>,
    version: String,
    progress: Channel<u8>,
) -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Err("开发模式下不覆盖程序，请在正式版中更新。".into());
    }
    let mut pending = state.try_lock().map_err(|_| "更新正在进行中")?;
    let update = pending
        .take()
        .filter(|u| u.version == version)
        .ok_or("请重新检查更新")?;
    let mut received = 0u64;
    let mut last = 0;
    // download() verifies the signature and its signed version before returning bytes.
    let bytes = update
        .download(
            |chunk, total| {
                received += chunk as u64;
                if let Some(total) = total.filter(|n| *n > 0) {
                    let percent = (received * 100 / total).min(99) as u8;
                    if percent > last {
                        let _ = progress.send(percent);
                        last = percent;
                    }
                }
            },
            || {},
        )
        .await
        .map_err(|e| format!("下载或签名验证失败，已取消更新。\n{e}"))?;
    let _ = progress.send(100);
    if update.target == INSTALLER {
        return update
            .install(&bytes)
            .map_err(|e| format!("无法启动安装程序。\n{e}"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    replace_portable(&exe, &bytes, |command| command.spawn().map(|_| ()))
        .map_err(|e| format!("无法替换免安装版，请检查文件夹写入权限。\n{e}"))?;
    app.exit(0);
    Ok(())
}

fn replace_portable(
    exe: &Path,
    bytes: &[u8],
    launch: impl FnOnce(&mut Command) -> io::Result<()>,
) -> io::Result<()> {
    // Stage on the same volume. Windows lets us rename a running executable, not overwrite it.
    let dir = tempfile::Builder::new()
        .prefix(STAGING_PREFIX)
        .rand_bytes(12)
        .tempdir_in(exe.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
    let new = dir.path().join("new.exe");
    let old = dir.path().join("previous.exe");
    fs::write(&new, bytes)?;
    fs::rename(exe, &old)?;
    let mut command = Command::new(exe);
    command.env(STAGING_ENV, dir.path().file_name().unwrap());
    if let Err(error) = fs::rename(&new, exe).and_then(|_| launch(&mut command)) {
        if let Err(rollback) = fs::rename(&old, exe) {
            let _ = dir.keep();
            return Err(io::Error::other(format!(
                "请从 {} 恢复原程序。{rollback}",
                old.display()
            )));
        }
        return Err(error);
    }
    Ok(())
}

// Windows locks the old image until this process exits. Only the restarted copy
// knows which staging folder to clean. Never accept an arbitrary path or recurse.
pub fn cleanup_after_restart() {
    let (Ok(name), Ok(exe)) = (std::env::var(STAGING_ENV), std::env::current_exe()) else {
        return;
    };
    if !name
        .strip_prefix(STAGING_PREFIX)
        .is_some_and(|s| s.len() == 12 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
    {
        return;
    }
    let dir = exe.with_file_name(name);
    std::thread::spawn(move || cleanup_previous(&dir));
}

fn cleanup_previous(dir: &Path) {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    for _ in 0..50 {
        let Ok(meta) = dir.symlink_metadata() else {
            return;
        };
        if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return;
        }
        match fs::remove_file(dir.join("previous.exe")) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                std::thread::sleep(Duration::from_millis(200));
            }
            _ => {
                let _ = fs::remove_dir(dir);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_stable_release_tags_from_this_repo() {
        let parse = |tag: &str| release_version(&format!("{RELEASES}/tag/{tag}"));
        assert!(parse("v0.1.10").unwrap() > parse("v0.1.2").unwrap());
        for tag in ["v1.2.3-beta", "v1.2.3+build", "v1.2.3/extra", "latest"] {
            assert!(parse(tag).is_none());
        }
        assert!(release_version("https://example.com/releases/tag/v1.2.3").is_none());
    }

    #[test]
    #[ignore = "requires the packages and manifest from scripts/build-update.ps1"]
    fn verify_release_assets() {
        let version = Version::parse(env!("CARGO_PKG_VERSION")).unwrap();
        let dir = Path::new("target/update").join(format!("v{version}"));
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("latest.json")).unwrap()).unwrap();
        let app = tauri::test::mock_builder()
            .plugin(tauri_plugin_updater::Builder::new().build())
            .build(tauri::generate_context!())
            .unwrap();
        for target in [INSTALLER, PORTABLE] {
            let updater = app
                .updater_builder()
                .target(target)
                .endpoints(vec![RELEASES.parse().unwrap()])
                .unwrap()
                .version_comparator(|_, _| true)
                .build()
                .unwrap();
            let mut update = updater.restore_update(manifest.clone()).unwrap().unwrap();
            validate_update(&update, &version, target).unwrap();
            let mut bytes = fs::read(dir.join(asset_name(target, &version))).unwrap();
            update.verify(&bytes).unwrap();
            bytes[0] ^= 1;
            assert!(update.verify(&bytes).is_err());
            bytes[0] ^= 1;
            update.version = format!("{}.{}.{}", version.major, version.minor, version.patch + 1);
            assert!(update.verify(&bytes).is_err());
        }
    }

    #[test]
    fn portable_restarts_at_original_path_and_rolls_back_on_failure() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("媒体 浏览.exe");
        fs::write(&exe, b"old").unwrap();
        let result = replace_portable(&exe, b"bad", |_| Err(io::ErrorKind::InvalidData.into()));
        assert!(result.is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        replace_portable(&exe, b"new", |cmd| {
            assert_eq!(cmd.get_program(), exe.as_os_str());
            assert_eq!(fs::read(cmd.get_program())?, b"new");
            Ok(())
        })
        .unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn portable_replaces_a_running_executable() {
        // Exercise Windows' file locking rules using only a disposable copy of this test binary.
        let current = std::env::current_exe().unwrap();
        if current.file_name().unwrap() == "portable-test-copy.exe" {
            if std::env::var_os(STAGING_ENV).is_some() {
                cleanup_after_restart();
                for _ in 0..50 {
                    if fs::read_dir(current.parent().unwrap()).unwrap().count() == 1 {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                panic!("staging directory left behind");
            }
            let bytes = fs::read(&current).unwrap();
            replace_portable(&current, &bytes, |command| {
                command
                    .arg("portable_replaces_a_running_executable")
                    .spawn()?;
                Ok(())
            })
            .unwrap();
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("portable-test-copy.exe");
        fs::copy(&current, &exe).unwrap();
        let result = Command::new(&exe)
            .arg("portable_replaces_a_running_executable")
            .env_remove(STAGING_ENV)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
