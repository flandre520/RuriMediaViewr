# RuriMediaViewr

<img src="src-tauri/icons/128x128.png" width="88" alt="RuriMediaViewr icon" align="right">

[简体中文](README.md) · **English**

RuriMediaViewr is a desktop viewer for local images and videos. Drop a folder into the window to browse photos, animations, and videos from all its subfolders in one masonry gallery. Each item keeps its original aspect ratio, and you can preview several videos at once.

**[▶ Watch the RuriMediaViewr demo on Bilibili](https://www.bilibili.com/video/BV15T2tzNEAR/)**

## Download and install

Open the [latest GitHub release](https://github.com/flandre520/RuriMediaViewr/releases/latest) and choose a Windows x64 build under **Assets**.

- **Portable** — Download `RuriMediaViewr.exe` and double-click it to launch the app.
- **Installer** — Download the file ending in `-setup.exe` and follow the setup wizard.

Both builds require the Microsoft Edge WebView2 Runtime.

### Check for updates

Windows x64 builds support in-app updates starting with v0.1.2. If you use v0.1.1 or earlier, download and install a newer version manually once.

The app checks GitHub for the latest stable release in the background at startup. You can also click **检查更新** (Check for updates) next to the version number in the lower-left corner. When an update is available, click **更新至 v… 并重启** (Update and restart). The app downloads the update, verifies its signature, installs it, and restarts. Restarting interrupts playback.

The installed build runs the Windows installer. The portable build replaces the executable in place and keeps its filename, so save it in a folder you can write to. You can keep browsing local files offline and check for updates later.

## Browse a folder

The app uses Chinese labels. The steps below include the text you'll see on screen.

1. Click **选择文件夹** (Choose folder) or drag a folder into the window. To try the viewer with sample files, open the [test-images](test-images) folder in this repository.
2. Filter by **全部类型** (All), **图片** (Images), or **视频** (Videos). Animations count as images. You can also search by filename and sort by name, path, or file size.
3. Hover over a video to pause, seek, mute, or adjust its volume. Click an image or video to open it in the larger viewer, then move through the filtered results in order.
4. Open **展开** (Expand) to adjust the volume for all previews, mute them, or pause and resume playback. To move the window, drag the app name or folder path in the top bar.

Video previews loop silently by default. A video loads when it enters the visible area. Once it scrolls completely out of view, the app releases its resources. It starts from the beginning when you scroll back. Opening the larger viewer stops background previews. If you choose **全部暂停** (Pause all), videos that scroll into view also stay paused.

## Keyboard shortcuts

These shortcuts work while the app window has focus.

| Shortcut | Action |
| --- | --- |
| Alt + W / Alt + E | Raise or lower the gallery volume by 5 percentage points, from 0% to 100% |
| Alt + A / Alt + S | Pause all previews or resume visible videos |
| Ctrl + mouse wheel | Resize gallery cards |
| Ctrl + plus / Ctrl + minus | Enlarge or shrink gallery cards |
| Ctrl + 0 | Reset card size to 100% |
| ← / → | Go to the previous or next item in the larger viewer. When video controls have focus, the player handles these keys. |
| Esc | Close the larger viewer or collapse the **展开** menu |

## Media formats

| Type | File extensions |
| --- | --- |
| Images | PNG, JPG, JPEG, GIF, WebP, BMP, SVG, AVIF, ICO |
| Videos | MP4, M4V, WebM, MOV |

The app detects animated GIFs, animated WebP files, and APNG files with a `.png` extension. Video playback uses the system WebView and depends on the audio and video codecs in each file. Tested samples on Windows include H.264 in MP4, M4V, and MOV files, and VP9 in WebM files.

## Run from source

RuriMediaViewr uses Tauri 2, Rust, TypeScript, and Vite. On Windows, install Node.js with npm, the Rust MSVC toolchain, Visual Studio Build Tools with C++ support, the Windows SDK, and WebView2.

```sh
git clone https://github.com/flandre520/RuriMediaViewr.git
cd RuriMediaViewr
npm ci
npm run tauri -- dev
```

The development command starts both Vite and the Tauri desktop window. Folder scanning and window controls require the desktop environment.

### Test and build

| Command | Purpose |
| --- | --- |
| `npm run build` | Check TypeScript types and build the frontend |
| `cargo test --manifest-path src-tauri/Cargo.toml --lib` | Test media detection, version parsing, portable updates, and rollback |
| `npm run tauri -- build` | Build the desktop app and installers |

The default Windows build writes the executable to `src-tauri/target/release/RuriMediaViewr.exe` and the installers to `src-tauri/target/release/bundle/`.

### Publish a Windows x64 update

1. Set the same `X.Y.Z` version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`. Cargo updates `Cargo.lock` during the build.
2. From the repository root, run [`./scripts/build-update.ps1`](scripts/build-update.ps1) in PowerShell. The script builds and signs both packages, generates the update manifest, and verifies the packages with the app's embedded public key.
3. After verification succeeds, create a draft GitHub release with the tag `vX.Y.Z`. Upload `RuriMediaViewr.exe`, `RuriMediaViewr_X.Y.Z_x64-setup.exe`, and `latest.json` from `src-tauri/target/update/vX.Y.Z/`. Keep the filenames unchanged and publish the release as the latest stable version.

The signing script looks for the private key at `$HOME/.tauri/RuriMediaViewr/updater.key` and the matching public key at the same path with `.pub` appended. Use `-KeyPath` to specify a different location. Back up the private key securely. Never commit it or upload it to a release. Existing clients only accept updates signed with the key that matches their embedded public key.

## Code overview

- [Folder scanning](src-tauri/src/lib.rs) walks subfolders and grants access to local files. [Media detection](src-tauri/src/media_info.rs) classifies files by extension and detects animations.
- [Frontend entry point](src/main.ts) handles window controls, folder selection, drag and drop, and keyboard shortcuts.
- [Update controls](src/updater.ts) show the version and download progress. The [update service](src-tauri/src/updates.rs) checks GitHub, validates download URLs and signatures, and installs updates.
- The [gallery](src/gallery.ts) handles filtering, sorting, layout, and loading and unloading visible videos. [Preview controls](src/preview-controls.ts) handle seeking and volume for each video.
- The [lightbox](src/lightbox.ts) lets you navigate between images and videos, play videos, and locate files on disk.

## License

[MIT](LICENSE)
