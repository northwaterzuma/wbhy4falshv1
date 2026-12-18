# RustCatch v0.6.3 Release 交接文档

```yaml
release: "v0.6.3"
status: "published_and_verified"
updated_at_utc: "2026-12-18T13:04:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "2205809531efca87074cefe23513b8b78c4ba7f6"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.3"
release_workflow_run_id: 50299296737
main_ci_run_id: 50299289150
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v063-release"
```

---

## 1. 根因分析与本轮修复内容 `[已验证]`

针对用户反馈的 `task-4` 报错（`ERROR: Unsupported URL: https://passport.weibo.com/visitor/visitor?...url=https%3A%2F%2Fweibo.com%2F...`，`NetworkError: Media pipeline classified error as Network，抓取失败`）：

1. **修复微博信息流卡片直链与单条帖子链接提取（`extension/video.js`）**：
   - 从 `targetEl.closest(...)` 中移除内层 `.wbpv-video-wrap`，使 DOM 查找能向上爬到外层 `<article>` / `[role="article"]` / 信息流卡片提取详情链接；补充检查 `<video>` 内嵌套的 `<source[src]>`。
   - 同时保留 `/tv/show/`、`video.weibo.com` 作为 `videoPageUrl`，并补充提取微博单条博文详情页（`weibo.com/<uid>/<mid>` / `detail/<id>`）作为 `postPageUrl`。
   - 为下载按钮增加 `res.userHint` 琥珀色提示分支（`#b7791f`），不再将所有失败统一显示为“请先在 RustCatch 注册插件”。
2. **修复非规范页优先序与首页信息流拦截（`extension/background.js`）**：
   - 新增 `isDirectNonBlobHttpUrl` 与 `isFeedOrHomeLandingPage`（识别 `weibo.com/`、`/hot`、`/mygroups`、`/newlogin`、`youtube.com/`、`/feed/*`、`bilibili.com/` 等不可直接抽取单视频的首页）。
   - `rustcatch.probe_formats` 与 `rustcatch.download_video` 对非规范页优先使用当前视频卡片自身的非 `blob:` `msg.srcUrl`，其次才使用卡片视频页 `cardVideoUrl`、跨站嗅探流 `pickBestSniffedMedia`、单条博文页 `msg.postPageUrl`；若仍在首页且尚未捕获直链或流，直接返回 `userHint: "请先播放 1 秒再点下载"` 而不把首页 `https://weibo.com/` 盲目提交给 `yt-dlp`。
3. **微博访客门错误分类与重定向保护（`crates/tools/src/ytdlp_errors.rs`, `video.rs`）**：
   - `classify_ytdlp_stderr` 将 `passport.weibo.com/visitor` / `weibo.com/visitor` 明确识别为不可重试的 `YtDlpErrorCategory::AuthRequired`，给出可操作的中文排查提示（先播放 1 秒、进入 `/tv/show/...` 或配置 `cookies.txt`）。
   - `extract_weibo_visitor_target` 过滤 `url=https://weibo.com/` 等空路径根域名，防止对首页无意义重试；在 `media_logic.rs` 与 `streams_and_proc.rs` 补齐单测。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.3` Release（Workflow Run `50299296737`, `success`）**：
  - 发布页面：[`v0.6.3`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.3)
  - 资产名称：`rustcatch-win64-portable.zip`
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.3/rustcatch-win64-portable.zip)
  - 文件字节数：**213,973,112 B**（`204.06 MB`）
  - SHA-256：`9ce540e5059f2752df0a237b34a038ce8f7c8c65b77a4158ba3c605e6e4b730c`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `2205809`，Run `50299289150`）— 4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155148917424`, 6s): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155149044842`, 6m37s): `success` — **138 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155149044946`, 6m46s): `success` — **138 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155149044857`, 3m33s): `success` — **138 passed across 40 binaries, max_failed=0, warns=0**
- 本机预检实测：
  - `node --check extension/{background,video,popup}.js`：`JS_SYNTAX_OK`
  - `python tests/run_offline_verification.py`：**25/25 PASSED**
  - `cargo test --workspace`（MinGW-w64）：**138 passed / 40 binaries / 0 failed**

---

## 3. 本机解包实测与 E2E 验证（`verify_v063_release.py`）`[已验证]`

1. **PE / 扩展清单与修复逻辑校验**：
   - `PE_SUBSYSTEM=2`、`RSRC_SIZE=124160`、`RSRC_TYPES=[3, 14]`
   - `EXTENSION_V063_FIXES=OK (host_permissions + 4 icons + Weibo feed/srcUrl/userHint)`
2. **`Referer` 门控 HTTP 服务器 E2E**：
   - 无 `--referer`：`rc=10`, `state=Failed`, `error_code=AuthRequired`
   - 携带 `--referer`：`state=Completed`, `bytes=131072`, `sha256=965da370a0a93761efa732b1bc252c02be96d9c54e21cfaab48dd22b8400b41d`
3. **GUI 运行与退出**：`WorkingSet_MB=114.09`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **真实 Chrome/Edge 登录微博首页（`weibo.com`）与 `missav.ws` 实测**：受沙箱无用户在线浏览器环境限制，需用户在更新 `v0.6.3` 并在扩展管理页刷新加载 `extension/` 后实际验证。
