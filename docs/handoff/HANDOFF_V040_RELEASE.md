# RustCatch v0.4.0 Release 交接文档

```yaml
release: "v0.4.0"
status: "published_and_verified"
updated_at_utc: "2026-12-17T11:44:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "23035ad"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.4.0"
release_workflow_run_id: 50043502710
main_ci_run_id: 50043494301
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v040-release"
```

---

## 1. 合并与 Release 产物清单 `[已验证]`

- **快进合并**：`rustcatch/p5-full-parity`（`23035ad`）已快进合并至 `main`（`f385393..23035ad`），覆盖 `P5-T03`（远程 ZIP/ZIP64 Range 预览与完成后动作）、`P5-T02`（静态 HTML 站点抓取四步向导与非破坏周期同步）、`P5-T01`（FTP/FTPS 引擎与 HTTP Basic/SHA-256 Digest 认证）、`P5-T04`（macOS/Linux 自启/NMH 适配层与能力矩阵）。
- **Release 构建（Workflow Run `50043502710`, Job `154271447852`, 5m43s `success`）**：
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.4.0/rustcatch-win64-portable.zip)
  - 文件字节数：**213,584,329 B**（`203.69 MB`）
  - SHA-256：`8fe802aadc6c29a20636bd1978a9f370e304d72e780efb68de0100ff1c299d8c`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。

---

## 2. `main` 分支三平台 CI 复核（Run `50043494301`）`[已验证]`

- **4/4 Jobs 全部 `success`**：
  - `Contract Schema & Offline Protocol Suite` (`154271419695`): `success`（25/25 离线套件全过，33 个 `docs/agent-spec/` 校验未改）
  - `Rust Build & Test (ubuntu-latest)` (`154271524697`): `success` — **120 passed across 39 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (macos-latest)` (`154271524735`, `aarch64-apple-darwin`): `success` — **120 passed across 39 binaries, 0 failed, 0 warnings**（一并补齐了此前 `macos-latest` 队列挂起的 P5-T01/P5-T04 macOS 原生编译与单测全绿验证）
  - `Rust Build & Test (windows-latest)` (`154271524717`): `success` — **120 passed across 39 binaries, 0 failed, 0 warnings**

---

## 3. 本机解包便携包真机冒烟实测（`verify_v040_release.py`）`[已验证]`

1. 打包完整性检查（11 项全存在）：`rustcatch.exe`、`rustcatch-cli.exe`、`rustcatch-nmhost.exe`、`rustcatch-mcp.exe`、`agent.md`、`COMPONENT_LOCK.json`、`extension/background.js`、`components/{yt-dlp,deno,ffmpeg/{ffmpeg,ffprobe}}.exe`。
2. `rustcatch-cli.exe doctor --verify-components --json`：`component_lock_status=resolved_verified`、`component_verify_error=null`、`platform.os=windows`、`platform.tray_supported=true`。
3. `rustcatch-cli.exe register-host --browser firefox --extension-id rustcatch@example.org --manifest-out ...`：输出合规 `allowed_extensions` 清单。
4. `rustcatch-cli.exe task add sftp://alice@127.0.0.1/file.bin`：退出码 `2`（`InvalidRequest`）；`media inspect ftp://mirror.example.org/test.iso` 返回 `routed_engine="native_ftp"`。
5. `rustcatch.exe --start-minimized` 空闲 1.8s 内存 **`WorkingSet_MB=114.62`**，`daemon stop` 返回 **`CLEAN_EXIT_CODE=0`**、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]` / `needs_env`

- 详见 [docs/PROJECT_COMPLETION_REVIEW.md](../PROJECT_COMPLETION_REVIEW.md) 与 [docs/PLATFORM_MATRIX.md](../PLATFORM_MATRIX.md)：AD 域控 SSPI（NTLM/Kerberos/Negotiate）、公网正式 CA 的 FTPS、macOS/Linux 物理桌面 GUI/托盘、已签名商店浏览器扩展点击联调与已授权实机 YouTube 流均保留 `needs_env` / `[未验证]`，未伪造验收结论。
