# RustCatch v0.6.5 Release 交接文档

```yaml
release: "v0.6.5"
status: "published_and_verified"
updated_at_utc: "2026-12-19T14:00:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "0d1644a2d8908a9d37ce2e31f87e84cf5eba27b1"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.5"
release_workflow_run_id: 50494766856
main_ci_run_id: 50494762038
official_extension_id: "dhijcoaeibjnahlopghmegilfdcebbef"
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v065-release"
```

---

## 1. 根因分析与本轮修复内容 `[已验证]`

针对用户反馈的两类问题：

1. **`missav.ws` 悬浮按钮误报「请先在 RustCatch 注册插件」与扩展弹窗被 `240p_h264` 小分片刷屏**：
   - **根因**：
     - `SourceSpec::Hls`/`Dash` 在 [protocol.rs](../../crates/ipc/src/protocol.rs) 要求 `candidate_id` 必填，而 [background.js](../../extension/background.js) `sendDirectTaskToCore` 对 `hls`/`dash` 仍发送了 `direct_http` 字段（缺少 `candidate_id`），导致 `nmhost` 反序列化拒收；随后 [video.js](../../extension/video.js) 把所有未带 `userHint` 的失败都硬编码显示成“请先在 RustCatch 注册插件”。
     - 标题含 `...` 或过长日文/中文时，`filenameFromTitle` 未拦截 `..` 与 UTF-8 字节上限（240 B）。
     - 扩展嗅探未过滤 `240p_h264` 广告/预览分片及 `<512 KiB` 小视频，也未按优先级排序或保护 `.m3u8`/`.mpd` 主列表不被淘汰。
   - **修复**：
     - `protocol.rs` 为 `SourceSpec::Hls`/`Dash`/`CapturedFile` 的 `candidate_id` 增加 `#[serde(default)]`。
     - `background.js` 为 `hls`/`dash` 发出精确 `{ kind, url, page_url, candidate_id: rid }`；`filenameFromTitle` 将 `\.{2,}` 替换为 `_` 并限制 ≤60 字符且 ≤120 UTF-8 字节；新增 `getContentLength`/`isAdOrChunkVideo` 过滤 `144p/180p/240p_h264_*`、分片命名与 `<512 KiB` 碎片视频，满额淘汰时保护 `hls`/`dash` 主列表；`get_tab_state` 按评分降序返回。
     - `popup.js` 显示文件体积并在 `send_candidate` 透传 `referer`；`video.js` 仅在真正未注册/断开连接错误时显示“请先在 RustCatch 注册插件”，其余错误直出 `失败: <原因>`。

2. **B 站 `yt-dlp` 下载报 `[SSL: UNEXPECTED_EOF_WHILE_READING]` 失败（`task-3`）**：
   - **根因**：`yt-dlp` 默认 Python SSL 栈在代理/CDN TLS 握手或分块传输中被服务端提前断开，重试 10 次后仍以 `UNEXPECTED_EOF_WHILE_READING` 退出；此前 `proc.rs` 与 `runner.rs` 未启用 `--legacy-server-connect` / `--http-chunk-size 10M`，也未自动切换随包内置的 `curl_cffi` Chrome TLS 指纹（`--impersonate chrome`）回退。
   - **修复**：
     - `crates/tools/src/proc.rs`：`YtdlpCommandOptions` 新增 `impersonate_chrome`、`legacy_ssl`、`http_chunk_size`（校验仅限 ASCII 字母数字且无前导 `-`）。
     - `crates/app/src/runner.rs`：`handle_ytdlp_request` 与 `probe_media_formats_with_locked_ytdlp` 默认启用 `--legacy-server-connect`（下载另加 `--http-chunk-size 10M`）；遇到 `unexpected_eof_while_reading`、`eof occurred in violation of protocol`、`_ssl.c`、`http error 403` 或 `cloudflare` 时自动以 `--impersonate chrome` 单并发（`fragment_concurrency=1`）重试一次，保持原代理/Cookies/`Referer` 不降级直连。
     - `crates/tools/src/ytdlp_errors.rs`：将 `UNEXPECTED_EOF_WHILE_READING` 的 `Network` 错误附上中文 TLS 诊断与代理切换提示。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.5` Release（Workflow Run `50494766856`, `success`）**：
  - 发布页面：[`v0.6.5`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.5)
  - 资产名称：`rustcatch-win64-portable.zip`
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.5/rustcatch-win64-portable.zip)
  - 文件字节数：**213,980,649 B**（`204.07 MB`）
  - SHA-256：`5c0c0ee57935673aa6c27a01a0368cde8f1f508168492683b7e27ac8fd8bd016`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `0d1644a`，Run `50494762038`）— 4/4 Jobs 全部 `success`**（注：`windows-latest` 首跑因既有 `http_transfer_e2e` 共享机耗时断言 `multi_ms < single_ms` 偶发抖动失败，重跑一次后全绿）：
  - `Contract Schema & Offline Protocol Suite` (`155807109691`, 5s): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155807108603`, 6m11s): `success` — **143 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155807110189`, 6m29s): `success` — **143 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155807142520`, 5m48s): `success` — **143 passed across 40 binaries, max_failed=0, warns=0**
- 本机预检实测：
  - `node --check extension/{background,video,popup}.js`：`JS_SYNTAX_OK`
  - `python tests/run_offline_verification.py`：**25/25 PASSED**
  - `cargo test --workspace`（MinGW-w64）：**143 passed / 40 binaries / 0 failed**

---

## 3. 本机解包实测与 E2E 验证（`verify_v065_release.py`）`[已验证]`

1. **PE / 扩展 / `yt-dlp` Chrome TLS 参数校验**：
   - `PE_SUBSYSTEM=2`、`RSRC_SIZE=124160`、`RSRC_TYPES=[3, 14]`
   - `EXTENSION_V065_OK (fixed_id=dhijcoaeibjnahlopghmegilfdcebbef, hls_candidate_id=OK, chunk_filter=OK, error_display=OK)`
   - `YTDLP_IMPERSONATE_OK version=2026.12.12`
2. **`Referer` 门控 HTTP 服务器 E2E**：
   - 无 `--referer`：`rc=10`, `state=Failed`, `error_code=AuthRequired`
   - 携带 `--referer https://missav.ws/en/ftkd-030`：`state=Completed`, `bytes=131072`, `sha256=965da370a0a93761efa732b1bc252c02be96d9c54e21cfaab48dd22b8400b41d`
3. **GUI 常驻与优雅退出**：`WorkingSet_MB=113.04`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **真实 Chrome/Edge 加载 `v0.6.5\extension` 实测 `missav.ws/en/ftkd-030` 与用户代理环境下的 B 站 SSL EOF 视频**：受沙箱无用户实时浏览器与代理链路限制，需用户升级覆盖后刷新扩展与标签页实测确认。
