# RustCatch v0.6.4 Release 交接文档

```yaml
release: "v0.6.4"
status: "published_and_verified"
updated_at_utc: "2026-12-18T13:18:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "c53b304f2bf6e1faa541c275fad796b2f8b1d593"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.4"
release_workflow_run_id: 50302230792
main_ci_run_id: 50302216753
official_extension_id: "dhijcoaeibjnahlopghmegilfdcebbef"
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v064-release"
```

---

## 1. 根因分析与本轮修复内容 `[已验证]`

1. **为什么 32 位扩展 ID 会从 `idnddebhppooopmdaaldhambbhfolpla` 变化、且此前要用户手动粘贴 ID？**
   - 未打包 Chrome/Edge 扩展的 ID 由加载目录的**绝对路径**哈希计算。每次下载新版本并解压到不同路径（例如从旧目录换到新版目录）时，浏览器都会重新生成一个新的 32 位 ID，导致原 Native Messaging 清单授权失效。
   - **修复方案**：在 [extension/manifest.json](../../extension/manifest.json) 注入固定 RSA-2048 SubjectPublicKeyInfo 公钥 `"key"`，将全平台扩展 ID 永久锁定为 **`dhijcoaeibjnahlopghmegilfdcebbef`**；在 `autostart.rs`（`OFFICIAL_CHROME_EXTENSION_ID`、`derive_chrome_extension_id_from_base64_spki`）、`nmhost/src/main.rs`、`cli/src/lib.rs`、`ui.rs`（`ensure_official_browser_bridge_registered`、`build_browser_bridge_manifest`）及 `main.rs` 全链路接入该固定 ID，软件每次启动均自动将同目录 `rustcatch-nmhost.exe` 写入清单与 `HKCU` 注册表（无需用户手动复制粘贴 ID；仅浏览器首次加载 `extension/` 文件夹因 Chrome/Edge 安全边界不能由外部进程静默注入）。
2. **新增独立 `设置(S)` 菜单与融合配置入口（`crates/app/src/app.rs`）**：
   - 顶栏在 `查看(V)` 与 `帮助(H)` 之间新增 **`设置(S)`** 菜单，集中收录 `下载目录与常规选项...`、`浏览器集成 (Chrome / Edge)...`、`网络与代理设置...`、`文件分类规则...`。
   - `选项 (Options)` 窗口在“默认保存目录”旁新增 `打开目录` 按钮，并在底部接入“浏览器集成”状态行、`重新自动注册` 与 `浏览器集成向导...` 跳转。
   - `浏览器集成` 弹窗默认展示永久扩展 ID、自动注册状态与 `打开 extension/ 目录` / `重新自动注册`，将自定义扩展 ID 折叠到“高级”栏。
3. **微博视频画面浮动条无法弹出/被遮挡修复（`extension/video.js`）**：
   - 补充扫描 `.wbpv-poster` 与微博站点专用视频容器（`[class*="VideoBox"]`、`[class*="FeedVideo"]`、`[class*="video_box"]`、`[class*="card-video"]`、`[class*="media-video"]`、`[class*="video-player"]`，并剔除全屏外框与无媒体子元素节点）；将有效容器最小尺寸从 `180x100` 下调为 `120x90` 以兼容竖屏小窗视频。
   - 新增节流 `pointermove`/`mouseover` + `play` 事件悬停追踪（`hoveredTarget`），鼠标移到任意卡片即立刻切换并锁定该卡片（且悬停浮动条本身不丢失目标）。
   - 针对微博 `60px` 顶部吸顶导航栏，当卡片顶边落入 `rect.top < 64 && rect.bottom > 116` 时将浮动条下移避让至 `top >= 64px`。

---

## 2. Release 产物与三平台 CI 全绿验证 `[已验证]`

- **`v0.6.4` Release（Workflow Run `50302230792`, `success`）**：
  - 发布页面：[`v0.6.4`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.4)
  - 资产名称：`rustcatch-win64-portable.zip`
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.6.4/rustcatch-win64-portable.zip)
  - 文件字节数：**213,972,919 B**（`204.06 MB`）
  - SHA-256：`1b04bae6a20714284461512c291cc295ce69e8eccd4fd0cf206bf704b61c6b04`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `c53b304`，Run `50302216753`）— 4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`155158830970`): `success`（`25/25` 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155158896014`): `success` — **140 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155158895684`): `success` — **140 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155158895652`): `success` — **140 passed across 40 binaries, max_failed=0, warns=0**
- 本机预检实测：
  - `node --check extension/{background,video,popup}.js`：`JS_SYNTAX_OK`
  - `python tests/run_offline_verification.py`：**25/25 PASSED**
  - `cargo test --workspace`（MinGW-w64）：**140 passed / 40 binaries / 0 failed**

---

## 3. 本机解包实测与 E2E 验证（`verify_v064_release.py`）`[已验证]`

1. **PE / 清单 / 公钥推导与 CLI 默认 ID 校验**：
   - `PE_SUBSYSTEM=2`、`RSRC_SIZE=124160`、`RSRC_TYPES=[3, 14]`
   - `EXTENSION_V064_OK (fixed_id=dhijcoaeibjnahlopghmegilfdcebbef, host_permissions=OK, weibo_hover_navbar=OK)`
   - `CLI_REGISTER_HOST_DEFAULT_ID=OK (dhijcoaeibjnahlopghmegilfdcebbef)`
2. **`Referer` 门控 HTTP 服务器 E2E**：
   - 无 `--referer`：`rc=10`, `state=Failed`, `error_code=AuthRequired`
   - 携带 `--referer`：`state=Completed`, `bytes=131072`, `sha256=965da370a0a93761efa732b1bc252c02be96d9c54e21cfaab48dd22b8400b41d`
3. **GUI 运行与退出**：`WorkingSet_MB=115.78`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]`

- **Chrome/Edge 真实载入 `v0.6.4\extension` 并浏览实时微博页面确认浮动条出现与 ID 锁定**：受沙箱无用户实时浏览器环境限制，待用户下载 `v0.6.4` 解压后启动 `rustcatch.exe` 并在浏览器扩展页加载一次 `extension/` 文件夹实测确认。
