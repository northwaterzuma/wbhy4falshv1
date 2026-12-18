# RustCatch v0.5.0 Release 交接文档

```yaml
release: "v0.5.0"
status: "published_and_verified"
updated_at_utc: "2026-12-18T10:22:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "d0d2c33"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.0"
release_workflow_run_id: 50273851738
main_ci_run_id: 50273844333
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v050-release"
```

---

## 1. 版本改动与 Release 产物清单 `[已验证]`

- **核心交付（提交 `d0d2c33`）**：
  - **浏览器视频浮动下载条 (`extension/video.js`, `extension/background.js`)**：持续追踪视口内最大可见 `<video>`（适配 `MutationObserver`、`scroll`/`resize`、全屏切换及动态浮层），显示 `↓ 用 RustCatch 下载` 与 `×` 隐藏按钮；点击后经 Native Messaging 发送 `rustcatch.download_video` (`promptDialog: true`)，并返回真实回执状态（`已弹出下载框 ✓` 或具体错误）。
  - **桌面自动前置弹出下载信息窗 (`ui.rs`, `app.rs`, `tray.rs`, `ipc_dispatch.rs`, `cli`)**：新增 `ui.prompt_download` IPC 与 `ui prompt-download` CLI；默认自动显示并前置主窗口（Win32 `SetWindowPos` Topmost 脉冲 + `ShowWindow` + `SetForegroundWindow`）打开 `DownloadInfo`（按 `Enter` 立即开始，支持在 `Options` 勾选“跳过下载框直接开始后台下载” `browser_auto_start_without_dialog`）。
  - **剪贴板可下载 URL 监听 (`clipboard.rs`, `main.rs`, `store.rs`)**：默认开启（`clipboard_monitor_enabled = true`，可在 `Options` 勾选关闭），通过 Win32 `GetClipboardSequenceNumber` 零轮询开销变更检测捕获以 `http://`/`https://`/`ftp://`/`ftps://` 开头的可下载链接并弹出 `DownloadInfo`（支持 `RUSTCATCH_DISABLE_CLIPBOARD_MONITOR=1`）。
  - **`nmhost` 自动拉起桌面端 (`crates/nmhost/src/lib.rs`)**：浏览器扩展触发下载时若本机 Core 未启动，自动拉起 `rustcatch.exe` 并等待 IPC 就绪后再转交 `ui.prompt_download`（支持 `RUSTCATCH_DISABLE_NMHOST_AUTOSTART`）。
  - **应用内一键“浏览器集成”向导 (`app.rs`, `ui.rs`, `store.rs`)**：工具栏新增 `浏览器集成` 按钮及 `UiDialog::BrowserIntegration`（支持 Chrome/Edge/Chromium/Firefox 四浏览器一键注册/卸载 Native Host、`chrome://extensions` 复制按钮与打开内置 `extension/` 目录、`ui open-dialog browser`）。
- **Release 构建（Workflow Run `50273851738`, Job `155062697080`, 5m19s `success`）**：
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.5.0/rustcatch-win64-portable.zip)
  - 文件字节数：**213,651,042 B**（`203.75 MB`）
  - SHA-256：`915dd5f74508e2344006b008a5052dc5f19dbdb1043b4f0fca0cd4830e66bf72`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。

---

## 2. `main` 分支三平台 CI 复核（Run `50273844333`）`[已验证]`

- **4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155062672383`): `success`（`TEST-01A`..`TEST-17A` 25/25 离线套件全过，33 个 `docs/agent-spec/` 校验未改）
  - `Rust Build & Test (windows-latest)` (`155062777309`): `success` — **127 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155062777328`): `success` — **127 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155062777335`, `aarch64-apple-darwin`): `success` — **127 passed across 40 binaries, max_failed=0, warns=0**
- 扩展 JS 语法校验：`node --check extension/video.js`, `extension/background.js`, `extension/popup.js` 全部退出码 `0`。

---

## 3. 本机解包便携包真机冒烟实测（`verify_v050_release.py`）`[已验证]`

1. 打包与组件检查：`ZIP` SHA-256 与 GitHub Release 摘要一致；`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）；`doctor --verify-components` 正常，`clipboard_monitor_enabled=True`。
2. `ui prompt-download` 实测：传入测试视频地址后自动前置唤醒主窗口（`hidden_to_tray=False`）并打开 `DownloadInfo`（预填文件名 `youtube_zEYbS2DuGQ4.mp4`）。
3. `ui open-dialog browser` 实测：成功打开 `BrowserIntegration` 向导窗口。
4. 运行时内存与退出：`rustcatch.exe` 实测 **`WorkingSet_MB=120.68`**，`daemon stop` 返回 **`CLEAN_EXIT_CODE=0`**、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 补记：`v0.4.1` YouTube 403/代理热修复发布记录 `[已验证]`

- **提交与标签**：`bec1833` -> [`v0.4.1`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.4.1)（Release Run `50048588717` `success`；`rustcatch-win64-portable.zip` 大小 **213,587,845 B**，SHA-256 `ad72bf3703035f8c8df688ac7c4ae2ea6dbc85a8c099f2ae58d96fedfef01b11`）。
- **CI 状态**：Run `50048579741` 中 `Contract Suite`、`ubuntu-latest` 与 `windows-latest` 均 `success`，`macos-latest` 被取消（未跑完）。
- **实机验证**：修复 `IpBlocked` 分类、`yt-dlp` `--proxy ""` (`direct`) 与 `system` 代理透传、可选 `ytdlp_cookies_file`，真机下载 `https://www.youtube.com/shorts/zEYbS2DuGQ4?feature=share` 落盘 `youtube_zEYbS2DuGQ4.webm`（`6,180,044 B`，`av1 720x1280 + opus`）。

---

## 5. 未解决/外部环境保留项 `[未验证]` / `needs_env`

- **真实 Chrome/Edge 浏览器加载未打包扩展后点击网页视频浮动条的肉眼交互体验**：扩展逻辑已通过 `node --check`、WebCrypto HMAC 与 `nmhost` (`v03_phase_b_bridge.rs`) 集成测试，但未在真机打开 Chrome/Edge 鼠标悬停 YouTube 播放页实点验证。
- 其余外部企业/跨平台环境（AD 域控 SSPI、公网正式 CA FTPS、macOS/Linux 物理桌面 GUI）继续记为 `[未验证]` / `needs_env`。
