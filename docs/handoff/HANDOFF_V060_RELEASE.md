# RustCatch v0.6.0 Release 交接文档

```yaml
release: "v0.6.0"
status: "published_and_verified"
updated_at_utc: "2026-12-18T11:58:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "6f8651e"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.0"
release_workflow_run_id: 50288629348
main_ci_run_id: 50288621789
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v060-release"
```

---

## 1. 核心特性交付（IDM 风格视频分辨率选择器）`[已验证]`

1. **受控 `yt-dlp` 清晰度探测与缓存引擎（`proc.rs`, `runner.rs`）**：
   - 新增 `build_ytdlp_probe_command`（`--ignore-config --no-playlist --dump-single-json --no-warnings --skip-download`、`PYTHONUTF8=1`、`PYTHONIOENCODING=utf-8:replace`）。
   - 新增 `parse_ytdlp_formats_json`，过滤 `mhtml`/缩略图条目，按 `(height, fps>=50)` 分组选优并生成易读标签（如 `1080p · 30fps · h264 · ~371.3 MB`）+ 1 档最优纯音频（`仅音频 · codec · ~size`）。
   - 在 `WorkerHandle` 接入 5 分钟 TTL 内存缓存（键含 `url + network_mode + proxy_url`）与 `probe_media_formats_blocking` / `spawn_media_formats_probe`。
   - 升级 `runner::format_expr(Option<&MediaIntent>)`，真实执行 `selected_format_ids`（`<id>+ba/<id>`）、`max_height`（`bv*[height<=H]+ba/b[height<=H]/bv*+ba/b`）与 `MediaKind::AudioOnly`（`ba/b`）。
2. **桌面 `DownloadInfo` 画质下拉框 + 非阻塞 `media.formats` IPC/CLI（`ui.rs`, `app.rs`, `ipc_dispatch.rs`, `cli/src/lib.rs`, `agent.md`）**：
   - 视频页弹出 `DownloadInfo` 时自动后台探测可用清晰度（不阻塞主界面与点击“确定”），提供 `画质 / 分辨率` 下拉框（`最高画质 (自动最佳)`、实测探测格式、快速上限预设及 `仅音频`，选择仅音频自动切换 `.m4a` + `音乐 (Music)` 分类）。
   - `drain_ipc_requests` 对 `media.formats` 独立起线程执行，零阻塞 GUI/Reactor 锁；CLI 新增 `media formats <url>`，并在 `task add` 与 `ui prompt-download` 增加 `--max-height` / `--format-id` / `--audio-only`（同步写入 `agent.md`）。
3. **浏览器浮动条点击弹出分辨率下拉菜单（`nmhost/src/lib.rs`, `extension/background.js`, `extension/video.js`）**：
   - 浮动按钮文案更新为 `↓ 用 RustCatch 下载 ▾`，点击后就地展开 `#rustcatch-idm-quality-menu` 下拉菜单：首帧即呈现预设分辨率与 `仅音频`，后台经 Native Messaging 调用 `media.formats` 返回真实清晰度/帧率/编码/预估大小后原地无缝刷新列表；选中任意档位后自动前置弹出 `DownloadInfo` 确认框。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.0` Release（Workflow Run `50288629348`, Job `155112840140`, 5m7s `success`）**：
  - 发布页面：[`v0.6.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.0)
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.0/rustcatch-win64-portable.zip)
  - 文件字节数：**213,719,502 B**（`203.82 MB`）
  - SHA-256：`c81784bdb98ba4582aea9e93ed6d40e6013880122a11a0aef2d1cf489ac12fb0`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `6f8651e`，Run `50288621789`）— 4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155112816832`): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155112928085`): `success` — **134 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155112928064`): `success` — **134 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155112928189`, `aarch64-apple-darwin`): `success` — **134 passed across 40 binaries, max_failed=0, warns=0**
- **JS 扩展语法检查**：`node --check extension/video.js`, `extension/background.js`, `extension/popup.js` 全部退出码 `0`。

---

## 3. 本机解包真机实测与 480p 限高下载硬证明（`verify_v060_release.py`）`[已验证]`

1. `PE_SUBSYSTEM rustcatch.exe=2`（Windows GUI 无黑窗），`doctor --verify-components` 返回 `resolved_verified`。
2. `ui prompt-download "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0" --max-height 720`：成功前置弹出 `DownloadInfo`（`quality_mode=720`、`quality_label=720p`）。
3. GUI 内存与退出：`WorkingSet_MB=114.31`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。
4. **实时清晰度探测与 5 分钟缓存实测**：
   - 首调 `rustcatch-cli.exe media formats "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0"`：耗时 `2906 ms`（`cached=false`），返回 **5 档真实格式**：`['1080p · 30fps · h264 · ~371.3 MB', '720p · 30fps · h264 · ~153.1 MB', '480p · 30fps · h264 · ~73.7 MB', '360p · 30fps · h264 · ~46.0 MB', '仅音频 · aac · ~23.9 MB']`。
   - 二次调用 `media formats`：耗时 **`19 ms`**（`cached=true`）。
5. **真实 480p 限高下载与 `ffprobe` 硬核验**：
   - 执行 `rustcatch-cli.exe task add "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0" --max-height 480 --out-dir ... --wait`：`state="Completed"`，落盘 `BV1cckXzrEo9.mp4` 大小 **69,122,407 B**；`ffprobe.exe` 实测流参数为 **`av1 852x480` + `aac`**（较默认 1080p 的 `198,141,164 B` 确已按选中分辨率下载，测试视频随后已清理）。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **真实 Chrome/Edge 加载 `v0.6.0` 解压包 `extension/` 后，在油管/B 站页面上点击 `↓ 用 RustCatch 下载 ▾` 下拉菜单的肉眼交互体验**：已通过 `node --check`、WebCrypto/NMH 桥接单测、`media.formats` 实机 5 档探测与 480p 下载硬核验；浏览器网页页面上的实际视觉点击待用户在升级重载 `v0.6.0` 扩展后确认。
