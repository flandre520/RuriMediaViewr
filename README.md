<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="RuriMediaViewr 图标" />

# RuriMediaViewr

**本地图片、动图与视频瀑布流浏览器**

拖入文件夹，即可在同一个瀑布流界面中浏览所有子目录的图片、动图和视频，支持多路视频同时预览。

**简体中文** · [English](README.en.md)

[下载最新版](https://github.com/flandre520/RuriMediaViewr/releases/latest) · [▶ 哔哩哔哩介绍视频](https://www.bilibili.com/video/BV15T2tzNEAR/) · [反馈问题](https://github.com/flandre520/RuriMediaViewr/issues)

![Platform](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=flat-square)
![Framework](https://img.shields.io/badge/Built%20with-Tauri%202%20%2B%20Rust-F97316?style=flat-square)
![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)

</div>

---

## 核心特性

- **拖入即看，打通子目录**：将文件夹拖入窗口或通过按钮选择，自动递归扫描子目录中的所有图片、动图与视频并统一展示。
- **原比例瀑布流与自由缩放**：卡片按原始宽高比排列、不裁切；支持 `Ctrl + 滚轮` 在 25%～300% 间自由缩放。
- **多路视频同屏预览**：瀑布流中的视频默认静音循环播放，滚出可视区自动释放资源；悬停即可拖动单个进度条或调音，也支持一键全局静音/暂停。
- **筛选、搜索与大图查看**：支持按类型（全部 / 图片 / 视频）筛选、文件名搜索及按名称 / 路径 / 大小排序；点击可进入大图查看器按当前筛选顺序翻页，并支持「在文件夹中显示」。
- **轻量原生 & 应用内更新**：基于 Tauri 2 + Rust 构建，提供单文件免安装版与安装版，支持签名校验的应用内自动更新。

---

## 下载与安装

前往 [GitHub Releases](https://github.com/flandre520/RuriMediaViewr/releases/latest)，在 **Assets** 中选择 Windows x64 版本：

| 版本 | 文件 | 说明 |
| --- | --- | --- |
| **免安装版** | `RuriMediaViewr.exe` | 下载后双击直接运行（如需应用内更新，请放在有写入权限的目录） |
| **安装版** | `RuriMediaViewr_*_x64-setup.exe` | 下载后按 Windows 安装向导完成安装 |

> [!NOTE]
> 运行本应用需要 **Microsoft Edge WebView2 Runtime**（Windows 11 及新版 Windows 10 通常已内置）。

<details>
<summary><b>应用内自动更新说明（v0.1.2+）</b></summary>

- Windows x64 从 **v0.1.2** 起支持应用内更新；**v0.1.1 及更早版本**需先手动下载升级一次。
- 应用启动时会在后台检查 GitHub 最新正式版，也可点击左下角版本号旁的 **「检查更新」** 手动触发。
- 发现新版后点击 **「更新至 v… 并重启」**，应用会自动下载、校验签名、安装并重启（重启会中断当前播放）。
- **安装版**会调用对应的 Windows 安装程序；**免安装版**会在原位置替换可执行文件并保留原文件名。
- 离线或网络不可用时仍可正常浏览本地文件，稍后再手动检查更新即可。

</details>

---

## 快速上手

1. **打开目录**：点击顶部 **「选择文件夹」**，或直接将文件夹拖入窗口（首次体验可直接拖入仓库里的 [test-images](test-images)）。
2. **筛选与排序**：使用 **「全部类型 / 图片 / 视频」** 切换分类（动图归入图片），可叠加文件名搜索，并按名称、路径或文件大小排序。
3. **预览与查看**：
   - 鼠标悬停在视频卡片上，可单独暂停、拖动进度条、静音或调节音量。
   - 点击任意卡片打开大图查看器，可按当前筛选顺序翻页或在资源管理器中定位文件。
4. **全局控制**：点击顶部 **「展开」** 可统一调节瀑布流音量、一键静音或暂停/恢复全部预览；拖动顶部应用名称或路径区域可移动窗口。

> [!TIP]
> **视频加载与节能机制**：视频仅在进入可视区域时加载，完全滚出后自动释放资源（重新滚入时从头播放）。打开大图查看器时后台预览会自动暂停；开启 **「全部暂停」** 后，新滚入的视频卡片也会保持暂停状态。

---

## 快捷键

窗口获得焦点时可使用以下快捷键：

| 快捷键 | 功能 |
| --- | --- |
| <kbd>Ctrl</kbd> + 滚轮 | 调整瀑布流卡片大小 |
| <kbd>Ctrl</kbd> + <kbd>+</kbd> / <kbd>-</kbd> | 放大 / 缩小卡片 |
| <kbd>Ctrl</kbd> + <kbd>0</kbd> | 恢复卡片 100% 默认大小 |
| <kbd>Alt</kbd> + <kbd>W</kbd> / <kbd>E</kbd> | 瀑布流全局音量 +5% / -5%（范围 0%～100%） |
| <kbd>Alt</kbd> + <kbd>A</kbd> / <kbd>S</kbd> | 全部暂停 / 恢复可见视频播放 |
| <kbd>←</kbd> / <kbd>→</kbd> | 大图查看器切换上一项 / 下一项（焦点在视频控件上时由播放器接管） |
| <kbd>Esc</kbd> | 关闭大图查看器或收起「展开」菜单 |

---

## 支持的媒体格式

| 类型 | 支持扩展名 | 说明 |
| --- | --- | --- |
| **图片 / 动图** | `PNG` `JPG` `JPEG` `GIF` `WebP` `BMP` `SVG` `AVIF` `ICO` | 自动识别 GIF、动态 WebP 及 `.png` 扩展名的 APNG |
| **视频** | `MP4` `M4V` `WebM` `MOV` | 由系统 WebView 解码，实际兼容性取决于音视频编码（Windows 已验证 H.264 的 MP4/M4V/MOV 与 VP9 的 WebM） |

---

## 开发与构建

本项目基于 **Tauri 2、Rust、TypeScript、Vite**。Windows 开发环境需准备：Node.js & npm、Rust MSVC 工具链、Visual Studio C++ 生成工具、Windows SDK 及 WebView2。

```bash
git clone https://github.com/flandre520/RuriMediaViewr.git
cd RuriMediaViewr
npm ci
npm run tauri -- dev
```

### 常用命令

| 命令 | 说明 |
| --- | --- |
| `npm run tauri -- dev` | 启动 Vite 与 Tauri 桌面开发窗口（文件夹扫描与窗口控制依赖桌面环境） |
| `npm run build` | 检查 TypeScript 类型并构建前端 |
| `cargo test --manifest-path src-tauri/Cargo.toml --lib` | 运行媒体识别、版本解析及免安装版替换/回滚单元测试 |
| `npm run tauri -- build` | 构建发布版可执行文件（`src-tauri/target/release/RuriMediaViewr.exe`）与安装包（`src-tauri/target/release/bundle/`） |

<details>
<summary><b>代码结构导航</b></summary>

- **后端（Rust / Tauri）**
  - [src-tauri/src/lib.rs](src-tauri/src/lib.rs)：递归扫描文件夹与本地资源访问授权
  - [src-tauri/src/media_info.rs](src-tauri/src/media_info.rs)：媒体扩展名分类与动图检测
  - [src-tauri/src/updates.rs](src-tauri/src/updates.rs)：GitHub 版本查询、下载地址与签名校验、安装及回滚
- **前端（TypeScript / Vite）**
  - [src/main.ts](src/main.ts)：窗口控制、文件夹选择、拖放事件与全局快捷键
  - [src/gallery.ts](src/gallery.ts)：筛选、排序、瀑布流布局及可见视频加载/释放
  - [src/preview-controls.ts](src/preview-controls.ts)：单个视频卡片的进度条与音量控件
  - [src/lightbox.ts](src/lightbox.ts)：大图混合媒体翻页、视频播放与文件定位
  - [src/updater.ts](src/updater.ts)：版本号展示与更新进度界面

</details>

<details>
<summary><b>维护者指南：发布 Windows x64 签名更新</b></summary>

1. 同步更新以下四个文件中的版本号为 `X.Y.Z`（构建时 Cargo 会自动更新 `Cargo.lock`）：
   - `package.json`
   - `package-lock.json`
   - `src-tauri/Cargo.toml`
   - `src-tauri/tauri.conf.json`
2. 在项目根目录使用 PowerShell 运行 [scripts/build-update.ps1](scripts/build-update.ps1)：
   ```powershell
   ./scripts/build-update.ps1
   ```
   脚本会自动打包免安装版与安装版、进行签名、生成 `latest.json` 清单，并使用应用内置公钥校验产物。
3. 校验通过后，在 GitHub 创建标签为 `vX.Y.Z` 的 Release 草稿，将 `src-tauri/target/update/vX.Y.Z/` 中的以下文件保持原名上传并发布为最新正式版：
   - `RuriMediaViewr.exe`
   - `RuriMediaViewr_X.Y.Z_x64-setup.exe`
   - `latest.json`

> [!WARNING]
> 签名私钥默认位于 `$HOME/.tauri/RuriMediaViewr/updater.key`（公钥为同名 `.pub` 文件，可通过 `-KeyPath` 指定其他路径）。请务必单独安全备份私钥，**切勿提交到仓库或上传到 Release**；已有客户端仅信任与内置公钥匹配的签名。

</details>

---

## 许可证

本项目基于 [MIT License](LICENSE) 开源。
