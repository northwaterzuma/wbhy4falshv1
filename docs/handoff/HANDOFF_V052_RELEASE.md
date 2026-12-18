# RustCatch v0.5.2 Release 交接文档

```yaml
release: "v0.5.2"
status: "published_and_verified"
updated_at_utc: "2026-12-18T10:56:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "5505b11"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.2"
release_workflow_run_id: 50279470825
main_ci_run_id: 50279464504
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v052-release"
```

---

## 1. 用户反馈问题根因与修复（含 `v0.5.1` + `v0.5.2`）`[已验证]`

1. **Windows 控制台黑窗弹出（`tsf_oime.cpp` 中文输入法调试日志）**：
   - **根因**：`crates/app/src/main.rs` 缺少 `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`，导致 Release 版 `rustcatch.exe` 以 `IMAGE_SUBSYSTEM_WINDOWS_CUI (3)` 编译，运行时自动弹出控制台窗口并接收第三方 TSF 输入法（`tsf_oime.cpp`）输出；同时 `ffprobe`/`yt-dlp` 与 `cmd /C start` 子进程未传 `CREATE_NO_WINDOW`。
   - **修复**：`v0.5.1`（`ad60637`）在 `main.rs` 启用 `windows_subsystem = "windows"`，并在 `runner.rs` 与 `ui.rs` 注入 `CREATE_NO_WINDOW` (`0x0800_0000`)。
2. **哔哩哔哩（B站）下载失败的真实双根因**：
   - **根因 A（地址栏拼接污染）**：用户日志中实际 URL 为 `https://www.yohttps//www.bilibili.com/video/BV1cckXzrEo9?t=0.0utube.com%2Fshorts%2FeSE5mmB5l2k%3Ffeature%3Dshare`（新链接粘贴时落入了旧 YouTube 地址内部）。`v0.5.1` 新增 `looks_like_concatenated_url` 前置拦截提示、任务提交后自动清空地址栏与地址栏旁 `×` 一键清空按钮，并将 B 站等视频页默认后缀与分类改为 `.mp4` / `视频 (Video)`（`v0.5.2` `ipc_task_add` 与 `ipc_media_inspect` 同步跟进）。
   - **根因 B（中文 Windows 下 `yt-dlp` 管道非 UTF-8 导致 `Errno 22 Invalid argument`）**：本机复现干净 B 站链接 `https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0` 时，由 `site-dialogue` 日志直接捕获 `yt-dlp` 在读取含中文标题/输出时抛 `ERROR: [Errno 22] Invalid argument` / `OSError: [Errno 22] Invalid argument`（因为未注入 `PYTHONUTF8=1` 且 `runner.rs` 使用 `BufReader::lines()` 严格 UTF-8 遇到非 UTF-8 字节后中断并关闭 stdout 管道）。`v0.5.2`（`5505b11`）在 `crates/tools/src/proc.rs` 为 `clean_env` 注入 `PYTHONUTF8=1` 与 `PYTHONIOENCODING=utf-8:replace`，并在 `runner.rs` 改为字节安全 `read_lossy_lines` (`read_until(b'\n')` + `from_utf8_lossy`) 与 `Stdio::null()` stdin。
3. **微博 / B 站视频浮动下载框不显示**：
   - **根因**：除 `v0.4.1` 尚无新版扩展外，`v0.5.0` 的 `extension/video.js` 未穿透开放 Shadow DOM、未识别 B 站 `<bwp-video>` 与微博 `.wbpv-video-wrap`/`.wbpv-tech`/`.bpx-player-video-area`、且因 `opacity === 0` 跳过未点播放的微博海报底层 `<video>`；同时 `extension/background.js` `isCanonicalVideoSitePage` 缺微博（`video.weibo.com`、`/tv/show/`、`/show`、`t.cn`）、B 站 `/bangumi/play/`、`b23.tv` 等规则。
   - **修复**：`v0.5.1`（`ad60637`）重构 `collectCandidateElements`、`extractVideoMetadata`、`findBestVisibleVideo` 与 `background.js` 规范视频页路由（均已包含在 `v0.5.2` 便携包 `extension/` 中）。
4. **可见窗口退出时 IPC 端点残留竞态**：
   - **根因与修复**：当主窗口处于可见态并执行 `daemon stop` / 托盘退出 / 菜单退出时，`app.rs` 主 UI 线程先于 `rustcatch-reactor` 线程消耗退出信号但未置 `self.ipc_server = None;`。`v0.5.2`（`5505b11`）在 `app.rs` 三个退出分支补全 `self.persist_state();` 与 `self.ipc_server = None;`。

---

## 2. Release 产物与 CI 矩阵验证 `[已验证]`

- **`v0.5.2` Release（Workflow Run `50279470825`, Job `155081768851`, 3m42s `success`）**：
  - 发布页面：[`v0.5.2`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.2)
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.5.2/rustcatch-win64-portable.zip)
  - 文件字节数：**213,653,301 B**（`203.76 MB`）
  - SHA-256：`af0aad1a3195c84f3f7915a4da8bd1c178f897d35c25e34b28f4a3c95835e277`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `5505b11`，Run `50279464504`）**：
  - `Contract Schema & Offline Protocol Suite` (`155081745428`): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未修改）
  - `Rust Build & Test (windows-latest)` (`155081858429`): `success` — **129 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155081858390`): `success` — **129 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155081858478`): 归档时仍在队列排队 (`queued`, `[未验证]`)
- **JS 扩展语法检查**：`node --check extension/video.js`, `extension/background.js`, `extension/popup.js` 均返回退出码 `0`。
- **附记 `v0.5.1`（过渡版本 `ad60637`）**：Release Run `50276600067` `success`（`213,656,150 B`，SHA-256 `0c4af8390d6f16386f99cef5ec6943c9f6a03c57167fffd99141fda18ad29a02`），CI `50276590998` 中 Win/Ubuntu 均 **129/40 passed, 0 failed, 0 warns**。建议直接使用包含完整 UTF-8 修复的 `v0.5.2`。

---

## 3. `v0.5.2` 本机解包真机与哔哩哔哩端到端实测（`verify_v052_release.py`）`[已验证]`

1. **PE 子系统头实测**：`PE_SUBSYSTEM rustcatch.exe = 2`（`IMAGE_SUBSYSTEM_WINDOWS_GUI`，非 Console 子系统 `3`）。
2. **组件与默认设置**：`doctor --verify-components` 返回 `resolved_verified`、`clipboard_monitor_enabled=True`。
3. **弹窗与向导实测**：`ui prompt-download "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0"` 成功唤醒前置主窗口（`hidden_to_tray=False`）并弹出 `DownloadInfo`（`filename=BV1cckXzrEo9.mp4`、`category=视频 (Video)`）；`ui open-dialog browser` 返回 `BrowserIntegration`。
4. **内存与退出清理**：`rustcatch.exe` 内存 **`WorkingSet_MB=114.16`**、`CLEAN_EXIT_CODE=0`、**`ENDPOINT_CLEANED_UP=True`**。
5. **真实哔哩哔哩视频端到端下载**：执行 `rustcatch-cli.exe task add "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0" --out-dir ... --wait` 返回 `EXIT=0`、`state="Completed"`、`category="视频 (Video)"`、`phase="Commit"`；落盘文件 `BV1cckXzrEo9.mp4` 实测大小 **198,141,164 B**，包内 `ffprobe.exe` 实测音视频流为 **`av1 1920x1080` + `aac` 音频**（实测完后已清理测试视频大文件）。

---

## 4. 未解决/外部环境保留项 `[未验证]` / `needs_env`

- **真实 Chrome/Edge 加载 `v0.5.2` 解压包内 `extension/` 后在微博/哔哩哔哩网页手工悬停点击浮动条**：已通过 `node --check`、Shadow DOM/海报容器与规范 URL 规则改造，并验证后端与哔哩哔哩真实下载链路，但真实浏览器页面渲染与用户鼠标点击仍需真机重新加载 `v0.5.2` 扩展后确认。
- **`v0.5.2` CI Run `50279464504` 的 `macos-latest` (`155081858478`)**：归档时仍处于 `queued`，待 GitHub 队列分配。
