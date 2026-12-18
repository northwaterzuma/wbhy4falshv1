# RustCatch v0.6.1 Release 交接文档

```yaml
release: "v0.6.1"
status: "published_and_verified"
updated_at_utc: "2026-12-18T12:07:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "912610b"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.1"
release_workflow_run_id: 50290595685
main_ci_run_id: 50290590746
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v061-release"
```

---

## 1. 图标接入范围（来自 `video_downloader_icons_v3 (1).zip`）`[已验证]`

1. **Windows 可执行文件 PE 图标（`.exe` 资源管理器 / 快捷方式 / 任务栏）**：
   - 资产落盘：`assets/icons/app.ico`（`123,702 B`）、`assets/icons/icon-256.png`（`79,030 B`）、`assets/icons/icon-64.png`（`7,152 B`）、`assets/icons/app.icns`（`1,231,234 B`）。
   - 新增零外部依赖的 `crates/app/build.rs`：在 `windows + msvc` 构建时自动定位 Windows SDK `rc.exe`，编译 `1 ICON "<repo>/assets/icons/app.ico"` 为 `.res` 并通过 `cargo:rustc-link-arg-bin=rustcatch=...` 嵌入 `rustcatch.exe`（非 MSVC/Linux/macOS 目标安全跳过）。
2. **桌面窗口 / 任务栏标题栏图标（`crates/app/src/main.rs`）**：
   - `include_bytes!("../../../assets/icons/icon-256.png")` 解码为 `egui::IconData` 并通过 `ViewportBuilder::with_icon` 注入跨平台窗口图标。
3. **Windows 系统托盘图标（`crates/app/src/tray.rs`）**：
   - `win_tray::SystemTrayHandle::start` 优先通过 `LoadIconW(h_instance, 1usize as *const u16)` 加载内嵌在 `rustcatch.exe` 的主图标资源，不可用时再安全回退 `IDI_APPLICATION`。
4. **浏览器扩展图标（`extension/manifest.json`, `extension/icons/`）**：
   - 提取 `icon-16.png`（`805 B`）、`icon-32.png`（`2,407 B`）、`icon-48.png`（`4,462 B`）、`icon-128.png`（`23,534 B`）至 `extension/icons/`，同步写入 `manifest.json` 的顶层 `icons` 与 `action.default_icon`（随 Release 自动打包）。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.1` Release（Workflow Run `50290595685`, Job `155119492241`, 4m31s `success`）**：
  - 发布页面：[`v0.6.1`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.1)
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.1/rustcatch-win64-portable.zip)
  - 文件字节数：**213,960,926 B**（`204.05 MB`）
  - SHA-256：`b132cba18fbd5bc48e1b75166714b4017fe6f9f70d9f4a45a5ced12bc55b225e`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `912610b`，Run `50290590746`）— 4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155119477148`): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155119575869`): `success` — **135 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155119575813`): `success` — **135 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155119575872`, `aarch64-apple-darwin`): `success` — **135 passed across 40 binaries, max_failed=0, warns=0**

---

## 3. 本机解包 PE 资源表与冒烟实测（`verify_v061_release.py`）`[已验证]`

1. **PE 子系统与内嵌 `.rsrc` 图标资源硬校验**：
   - `PE_SUBSYSTEM = 2`（`IMAGE_SUBSYSTEM_WINDOWS_GUI`）
   - `RSRC_SIZE = 124160` B、`RSRC_TYPES = [3, 14]`（直接解析 PE DataDirectory[2] 确认同时包含 `RT_ICON=3` 与 `RT_GROUP_ICON=14`）。
2. **扩展包图标校验**：`extension/icons/icon-{16,32,48,128}.png` 全部存在且与 `manifest.json` 声明一致。
3. **运行时冒烟**：`doctor --verify-components` 为 `resolved_verified`，GUI 常驻内存 **`WorkingSet_MB=113.75`**，`CLEAN_EXIT_CODE=0`，`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **Windows 桌面托盘区域、资源管理器文件列表及 Chrome/Edge 工具栏的肉眼视觉展示**：已通过 PE 资源目录解析（`[3, 14]`、`124,160 B`）和 256px PNG 解码单测验证底层嵌入完整，实际桌面图标像素显示待用户在升级运行 `v0.6.1` 后目视确认。
