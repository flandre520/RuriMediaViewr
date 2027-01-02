<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="RuriMediaViewr icon" />

# RuriMediaViewr

**A local image, animation, and video masonry browser for Windows**

Drop a folder into the window to browse photos, animations, and videos across all subfolders in one masonry gallery, with simultaneous multi-video previews.

[简体中文](README.md) · **English**

[Download Latest](https://github.com/flandre520/RuriMediaViewr/releases/latest) · [▶ Watch Demo on Bilibili](https://www.bilibili.com/video/BV15T2tzNEAR/) · [Report an Issue](https://github.com/flandre520/RuriMediaViewr/issues)

![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=flat-square)
![Framework](https://img.shields.io/badge/Built%20with-Tauri%202%20%2B%20Rust-F97316?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)

</div>

---

## Features

- **Drag, Drop & Flatten Subfolders**: Drop any folder into the window to recursively scan and display all images, animations, and videos in a single unified view.
- **Aspect-Ratio Masonry & Smooth Zoom**: Every item keeps its original aspect ratio without cropping. Resize cards smoothly from 25% to 300% with `Ctrl + mouse wheel`.
- **Multi-Video Preview**: Preview multiple videos at once in silent loops, with automatic resource unloading off-screen. Hover any card to seek or adjust volume, or control all previews globally.
- **Filter, Search & Lightbox**: Filter by type (All / Images / Videos), search by filename, sort by name/path/size, open items in the lightbox to flip through filtered results, and reveal files in Explorer.
- **Lightweight & Self-Updating**: Built with Tauri 2 + Rust. Available as a portable single executable or Windows installer, with signed in-app updates.

---

## Download & Install

Visit the [latest GitHub Release](https://github.com/flandre520/RuriMediaViewr/releases/latest) and choose a Windows x64 build under **Assets**:

| Build | File | Notes |
| --- | --- | --- |
| **Portable** | `RuriMediaViewr.exe` | Double-click to run directly (place in a writable folder if using in-app updates) |
| **Installer** | `RuriMediaViewr_*_x64-setup.exe` | Follow the Windows setup wizard |

> [!NOTE]
> Requires **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11 and modern Windows 10 systems).

<details>
<summary><b>In-app updates (v0.1.2+)</b></summary>

- Windows x64 builds support in-app updates starting with **v0.1.2**. Users on **v0.1.1 or earlier** should upgrade manually once.
- The app checks GitHub for the latest stable release in the background at startup. You can also click **检查更新** (Check for updates) next to the version number in the lower-left corner.
- When an update is available, click **更新至 v… 并重启** (Update and restart) to download, verify the signature, install, and restart (restarting interrupts playback).
- The **installed build** runs the Windows installer; the **portable build** replaces the executable in place while keeping its filename.
- Local browsing works fully offline; you can check for updates later when back online.

</details>

---

## Quick Start

> The app UI uses Chinese labels. Screen labels are included below for reference.

1. **Open a folder**: Click **选择文件夹** (Choose folder) or drag a folder into the window. Try the bundled [test-images](test-images) folder to explore sample files.
2. **Filter & sort**: Switch between **全部类型** (All), **图片** (Images, including animations), and **视频** (Videos), combine with filename search, and sort by name, path, or file size.
3. **Preview & inspect**:
   - Hover over a video card to pause, seek, mute, or adjust its individual volume.
   - Click any item to open the lightbox viewer, step through the filtered list, or locate the file on disk.
4. **Global controls**: Click **展开** (Expand) to adjust global gallery volume, mute all, or pause/resume all previews. Drag the app title or folder path in the top bar to move the window.

> [!TIP]
> **Video loading behavior**: Videos load only when entering the viewport and unload completely once scrolled out of view (restarting from the beginning when scrolled back). Opening the lightbox pauses background previews. When **全部暂停** (Pause all) is active, newly visible video cards also stay paused.

---

## Keyboard Shortcuts

Active while the application window has focus:

| Shortcut | Action |
| --- | --- |
| <kbd>Ctrl</kbd> + mouse wheel | Resize gallery cards |
| <kbd>Ctrl</kbd> + <kbd>+</kbd> / <kbd>-</kbd> | Enlarge / shrink gallery cards |
| <kbd>Ctrl</kbd> + <kbd>0</kbd> | Reset card size to 100% |
| <kbd>Alt</kbd> + <kbd>W</kbd> / <kbd>E</kbd> | Increase / decrease global gallery volume by 5% (0%–100%) |
| <kbd>Alt</kbd> + <kbd>A</kbd> / <kbd>S</kbd> | Pause all previews / resume visible videos |
| <kbd>←</kbd> / <kbd>→</kbd> | Previous / next item in the lightbox (handled by the player when video controls have focus) |
| <kbd>Esc</kbd> | Close the lightbox or collapse the **展开** menu |

---

## Supported Media Formats

| Type | File Extensions | Notes |
| --- | --- | --- |
| **Images / Animations** | `PNG` `JPG` `JPEG` `GIF` `WebP` `BMP` `SVG` `AVIF` `ICO` | Detects animated GIFs, animated WebP, and APNG files with `.png` extension |
| **Videos** | `MP4` `M4V` `WebM` `MOV` | Decoded via system WebView; playback depends on file codecs (tested on Windows with H.264 in MP4/M4V/MOV and VP9 in WebM) |

---

## Development & Build

Built with **Tauri 2, Rust, TypeScript, and Vite**. On Windows, install Node.js & npm, the Rust MSVC toolchain, Visual Studio Build Tools (C++), the Windows SDK, and WebView2.

```bash
git clone https://github.com/flandre520/RuriMediaViewr.git
cd RuriMediaViewr
npm ci
npm run tauri -- dev
```

### Common Commands

| Command | Purpose |
| --- | --- |
| `npm run tauri -- dev` | Start Vite and the Tauri desktop window (folder scanning and window controls require the desktop runtime) |
| `npm run build` | Check TypeScript types and build the frontend |
| `cargo test --manifest-path src-tauri/Cargo.toml --lib` | Run unit tests for media detection, version parsing, portable replacement, and rollback |
| `npm run tauri -- build` | Build the desktop binary (`src-tauri/target/release/RuriMediaViewr.exe`) and installers (`src-tauri/target/release/bundle/`) |

<details>
<summary><b>Code Overview</b></summary>

- **Backend (Rust / Tauri)**
  - [src-tauri/src/lib.rs](src-tauri/src/lib.rs): Recursive folder scanning and local asset scope authorization
  - [src-tauri/src/media_info.rs](src-tauri/src/media_info.rs): File extension classification and animation detection
  - [src-tauri/src/updates.rs](src-tauri/src/updates.rs): GitHub release checks, URL & signature verification, installation, and rollback
- **Frontend (TypeScript / Vite)**
  - [src/main.ts](src/main.ts): Window controls, folder picker, drag-and-drop, and global shortcuts
  - [src/gallery.ts](src/gallery.ts): Filtering, sorting, masonry layout, and viewport-based video loading/unloading
  - [src/preview-controls.ts](src/preview-controls.ts): Per-video seek bar and volume controls
  - [src/lightbox.ts](src/lightbox.ts): Mixed-media lightbox navigation, video playback, and reveal-in-folder
  - [src/updater.ts](src/updater.ts): Version indicator and update progress UI

</details>

<details>
<summary><b>Maintainer Guide: Publishing Signed Windows x64 Updates</b></summary>

1. Bump the version to the same `X.Y.Z` across these four files (Cargo updates `Cargo.lock` during the build):
   - `package.json`
   - `package-lock.json`
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
2. From the repository root, run [scripts/build-update.ps1](scripts/build-update.ps1) in PowerShell:
   ```powershell
   ./scripts/build-update.ps1
   ```
   The script builds and signs both portable and installer packages, generates `latest.json`, and verifies the output against the embedded public key.
3. Once verified, create a draft GitHub Release tagged `vX.Y.Z`, upload these files from `src-tauri/target/update/vX.Y.Z/` with their filenames unchanged, and publish it as the latest stable release:
   - `RuriMediaViewr.exe`
   - `RuriMediaViewr_X.Y.Z_x64-setup.exe`
   - `latest.json`

> [!WARNING]
> By default, the signing script reads the private key at `$HOME/.tauri/RuriMediaViewr/updater.key` (and its `.pub` counterpart; override with `-KeyPath`). Back up the private key securely and **never commit it or upload it to a release**. Existing clients only accept updates signed with the key matching their embedded public key.

</details>

---

## License

Released under the [MIT License](LICENSE).
