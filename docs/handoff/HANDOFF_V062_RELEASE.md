# RustCatch v0.6.2 Release 交接文档

```yaml
release: "v0.6.2"
status: "published_and_verified"
updated_at_utc: "2026-12-18T12:48:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "a72255d8635174c8edb57c89345dcc2c09e5b470"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.2"
release_workflow_run_id: 50296885046
main_ci_run_id: 50296878125
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v062-release"
```

---

## 1. 根因分析与本轮修复内容 `[已验证]`

针对用户反馈任意流媒体站（如 `https://missav.ws/dm86/en/dasd-476`）点击下载时误创建 `dasd-476.bin`、走原生 HTTP 引擎并在请求 `HTTP 403` 时以 `AuthRequired` 失败的问题：

1. **修复 MV3 跨站流嗅探权限缺失（`extension/manifest.json`）**：
   - 将 `"optional_host_permissions": ["http://*/*", "https://*/*"]` 提升为静态声明的 `"host_permissions"`，消除未逐站手动授权时 `chrome.webRequest.onResponseStarted` 对第三方 CDN `.m3u8`/`.mpd` 流收不到事件的问题。
2. **修复非硬编码站点回退网页 HTML 并升级 `.m3u8`/`.mpd` 择优与分片过滤（`extension/background.js`, `extension/video.js`）**：
   - 新增 `webRequest.onBeforeSendHeaders` 记录请求真实 `Referer`（失败时退回 `details.initiator` 或当前标签页 URL）并在 `onResponseStarted`/`onErrorOccurred` 回收缓存。
   - 在 `isMediaResourceUrl` 剔除 `.ts` / `.m4s` / `.vtt` / `.srt` / `.key` 与 `video/mp2t` 分片，`contains(".m3u8")` / `contains(".mpd")` 同时检查路径与查询串。
   - 新增 `pickBestSniffedMedia`（按 `navEpoch` 隔离后优选 `hls master/playlist` > `dash` > `mp4` > `webm`）与 `filenameFromTitle`（基于网页标题生成 `.mp4` 文件名），使 `rustcatch.probe_formats` / `rustcatch.download_video` 优先命中已嗅探到的真实视频流与对应 `Referer`；未播放尚无流时即时提示先播放 1 秒，避免对普通 HTML 误跑 `yt-dlp`。
3. **打通端到端 `Referer` 与带查询串流地址路由（Rust 核心 / Native Host / CLI / 文档）**：
   - `crates/tools/src/proc.rs`：`YtdlpCommandOptions` 新增 `referer`，抽离公共 `push_ytdlp_common_options` 对有效 HTTP/HTTPS `Referer` 注入 `--referer` 并拦截前导 `-` 等非法参数。
   - `crates/app/src/model.rs`、`runner.rs`、`ui.rs`、`ipc_dispatch.rs`：`TaskRecord`、`StartRequest`、格式探测缓存键与原生 HTTP `TransferConfig.extra_headers`（`Referer` 请求头）全链路透传；`select_download_engine` 支持路径或查询串含 `.m3u8`/`.mpd` 路由至 `ytdlp`。
   - `crates/nmhost/src/lib.rs`：向 `task.add`、`ui.prompt_download` 与 `media.formats` 透传 `referer`（缺省时取与目标不同的 `source.page_url`）。
   - `crates/cli/src/lib.rs` & [agent.md](../../agent.md)：为 `task add`、`media formats`、`ui prompt-download` 补全 `--referer <url>` 并同步文档；修复 `crates/engine/tests/http_transfer_e2e.rs` 中预取消连接在 Windows 回环下向重置后的 `bytes_served` 计数泄漏的问题（`MockHttpServer::reset_bytes_served` + `epoch` 隔离）。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.2` Release（Workflow Run `50296885046`, `success`）**：
  - 发布页面：[`v0.6.2`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.2)
  - 资产名称：`rustcatch-win64-portable.zip`
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.2/rustcatch-win64-portable.zip)
  - 文件字节数：**213,972,433 B**（`204.06 MB`）
  - SHA-256：`273f8a262f3328ec6b6458b1c90baa87b9321ff9cf5e4abae6bad11b50d39df2`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `a72255d`，Run `50296878125`）— 4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155140731652`, 5s): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155140832779`, 7m17s): `success` — **137 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155140832747`, 6m37s): `success` — **137 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155140832700`, 5m53s): `success` — **137 passed across 40 binaries, max_failed=0, warns=0**
- 本机预检实测：
  - `cargo test --workspace`（MinGW-w64 工具链）：**137 passed / 40 binaries / 0 failed**
  - `node --check extension/{background,video,popup}.js`：`JS_SYNTAX_OK`
  - `python tests/run_offline_verification.py`：**25/25 PASSED**

---

## 3. 本机解包实测与 Referer 拦截/放行 E2E（`verify_v062_release.py`）`[已验证]`

1. **PE 与扩展包校验**：
   - `PE_SUBSYSTEM=2`、`RSRC_SIZE=124160`、`RSRC_TYPES=[3, 14]`
   - `EXTENSION_MANIFEST=OK (host_permissions http/https + 16/32/48/128 icons)`
2. **Referer 门控本地 HTTP 服务器真实端到端测试**：
   - **不带 `--referer`**：`rustcatch-cli ... task add <url> --filename no_ref.bin --wait` 精确复现 `HTTP 403`（`rc=10`, `state=Failed`, `error_code=AuthRequired`）。
   - **携带 `--referer https://missav.ws/dm86/en/dasd-476`**：`rustcatch-cli ... task add <url> --filename with_ref.bin --referer ... --wait` 返回 `state=Completed`，落盘 `131,072 B`，SHA-256（`965da370a0a93761efa732b1bc252c02be96d9c54e21cfaab48dd22b8400b41d`）与服务端原始载荷完全一致。
3. **GUI 常驻与优雅退出**：`WorkingSet_MB=112.52`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **真实 Chrome/Edge 加载 `v0.6.2` 扩展访问在线 `missav.ws` 页面**：受沙箱无用户实时浏览器环境限制，需用户在覆盖解压 `v0.6.2` 后于扩展管理页刷新/重载 `extension/` 文件夹，并在播放视频约 1 秒后点击 `↓ 用 RustCatch 下载 ▾` 进行真机实测。
