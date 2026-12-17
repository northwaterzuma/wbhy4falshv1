# RustCatch v0.3.0 正式合并与 Release 发布交接文档

```yaml
release: "v0.3.0"
status: "published_and_verified"
updated_at_utc: "2026-12-17T06:42:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
merge_commit: "c0c28a85628eff979ad203d239cac75f80953773"
tag: "v0.3.0"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.3.0"
main_ci_run_id: 49991878448
release_workflow_run_id: 49993120779
asset_name: "rustcatch-win64-portable.zip"
asset_size_bytes: 213032891
asset_sha256: "f752b268856a47b3327c494367ff649ee4ed4059b017c721ce77ee47c37ba5e7"
local_unpacked_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/release-v0.3.0/unpacked"
```

---

## 1. 交付范围（`v0.2.0` -> `v0.3.0` 快进合并 `c0c28a8`）

| 阶段 | 核心能力交付 |
|---|---|
| **v0.3 Phase A** | 原生 Win32 `Shell_NotifyIconW` 系统托盘常驻、关闭最小化到托盘、`--start-minimized`、隐藏态 `rustcatch-reactor` IPC/托盘零冻结唤醒、`HKCU` 免提权开机自启、`ui show`/`ui hide` CLI |
| **v0.3 Phase B** | `rustcatch-nmhost.exe` 真实转发 `handoff.commit` / `task.add` 至唯一 Core IPC、Chrome/Edge `register-host --install/--uninstall` 注册表安装器、MV3 扩展（`rustcatch-hello-v1` WebCrypto HMAC + `webRequest` 媒体嗅探 + 两阶段接管 + XSS 安全 Popup/悬浮按钮） |
| **v0.3 Phase C** | 5 大类可编辑扩展名分类规则持久化、`engine`/`runner` 全链路 `system`/`direct`/`manual` 代理路由与一键测通（UI 非阻塞按钮 + `rustcatch-cli network test` + 代理凭据剥离/掩码 + 零静默直连回退） |
| **媒体供应链门禁** | Release 包继续自动拉取固定版本官方 `yt-dlp 2026.12.12` + `deno v2.9.9` + `ffmpeg n9.1` 并强制校验上游 SHA-256、生成 `COMPONENT_LOCK.json` 与打包后 `doctor --verify-components` 冒烟校验 |

---

## 2. CI 与发布产物体检证据 `[已验证]`

### 2.1 `main` 分支 CI（Run `49991878448`）
- **4/4 Jobs `success`**：
  - `Contract Schema & Offline Protocol Suite` (`154097237356`): `success`（`docs/agent-spec/` 33 校验和 + 25/25 离线套件全过）
  - `Rust Build & Test (windows-latest)` (`154097296618`): **101 passed across 35 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (macos-latest)` (`154097296659`): **101 passed across 35 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (ubuntu-latest)` (`154097296731`): **101 passed across 35 binaries, 0 failed, 0 warnings**

### 2.2 `v0.3.0` Release 构建与本机解包实测（Run `49993120779`, Job `154101293681`）
- **正式发布页**：<https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.3.0>（`isPrerelease: false`）
- **下载校验**：`rustcatch-win64-portable.zip` 实测 `213,032,891 B`（203.16 MiB），SHA-256 与 GitHub Asset Digest 完全一致（`f752b268856a47b3327c494367ff649ee4ed4059b017c721ce77ee47c37ba5e7`）。
- **组件与程序完整性**：11 项核心文件齐全（`rustcatch.exe`, `rustcatch-cli.exe`, `rustcatch-nmhost.exe`, `rustcatch-mcp.exe`, `agent.md`, `COMPONENT_LOCK.json`, `extension/background.js`, `components/yt-dlp/yt-dlp.exe`, `components/deno/deno.exe`, `components/ffmpeg/ffmpeg.exe`, `components/ffmpeg/ffprobe.exe`）；`COMPONENT_LOCK.json` 显示 `component_set_id = "ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1"`, `status = "resolved_verified"`。
- **解包真机冒烟实测**（`verify_v030_release.py` 全过）：
  1. `rustcatch-cli.exe --json doctor --verify-components` -> `component_lock_status: "resolved_verified"`, `component_verify_error: null`。
  2. `config set/get category_rules.compressed "zip,rar,7z,iso"` -> 返回含 `"iso"` 的规范数组。
  3. `network test --mode direct --url http://127.0.0.1:<port>/probe` -> 退出码 `0`，`ok: true`, `status_code: 204`, `latency_ms: 1`。
  4. 无头 `daemon stop` -> `{"stopping":true}`。
  5. `rustcatch.exe --start-minimized` 1.8s 存活实测 -> **`WorkingSet_MB = 112.16`**, `tray_active = true`, `hidden_to_tray = true`。
  6. GUI `daemon stop` -> **`CLEAN_EXIT_CODE = 0`, `ENDPOINT_CLEANED_UP = True`**。

---

## 3. 边界说明与下一里程碑（P5 推进计划）

- `[未验证]`：交互式 Chrome/Edge 加载扩展点选抓取、人工键鼠操作 Win32 托盘右键与真实外部代理测通、以及真实网络环境下的在线 YouTube/B 站视频下载验收，仍需用户在本机交互确认。
- **下一步（按用户指定顺序切入 `rustcatch/p5-full-parity` 分支）**：
  1. **P5-T03**：远程 ZIP/ZIP64 Range 预览与挑文件下载 + 下载完成后动作（打开/打开目录/退出/通知等）
  2. **P5-T02**：站点抓取（Site Grabber 四步向导与引擎）与周期同步
  3. **P5-T01**：FTP/FTPS 协议接入与高级认证策略
  4. **P5-T04**：macOS / Linux 桌面能力适配与全量评审
