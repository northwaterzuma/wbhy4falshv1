# v0.3 Phase B 交接文档：浏览器扩展与 Native Messaging Core 桥接联调

```yaml
phase: "v0.3 Phase B"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T05:52:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.3-roadmap"
commits:
  - "66ec0afcfbacf7cfbf20f48801863cf2dad7388e" # nmhost Core IPC forwarding + register-host Chrome/Edge installer + MV3 sniffer extension
  - "43a0528285330b3ee5dc734b92195c87a7f10fdb" # Query task.show in bridge integration test
  - "b88b9fbf573a75f54c9d4d160813a880b4d0b305" # Align MV3 extension hello HMAC canonical format with rustcatch-hello-v1
ci_run_ids:
  rust_and_js_final: 49985878294
  windows_artifact_source: 49984053742
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49985878294"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/v03-phase-b"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/nmhost/src/lib.rs` | 新增 `load_allowed_origins_from_manifest()`；为 `NativeHostSession` 增加 `set_core_forward_dirs()` 与 `forward_task_to_core()`，在 `handoff.commit`（`ResponseStatus::Queued`）与 `task.add`（`Accepted`/`Ok`/`Queued`）成功后向唯一 Core IPC `ControlIpcClient::send_request("task.add", ...)` 真实转发，并在响应附带 `forwarded_to_core` 与 `core_task_id` | 打破浏览器扩展握手后任务仅停留于 `nmhost` 内存的问题，使 Chrome/Edge 接管与嗅探任务真正进入 Core 下载队列与持久化账本 |
| `crates/nmhost/src/main.rs` | 接入真实 `SystemTime::now()` 时间戳；从 `<data_dir>/com.rustcatch.bridge.json`、`<exe_dir>/com.rustcatch.bridge.json` 与 `RUSTCATCH_ALLOWED_ORIGINS` 合并白名单并通过 `set_core_forward_dirs` 对接 Core IPC | 消除原硬编码纪元时间与只允许固定扩展 ID 的阻塞，适配真机任意加载的 MV3 扩展 ID |
| `crates/app/src/autostart.rs` | 新增 `CHROME_NMH_SUBKEY`、`EDGE_NMH_SUBKEY`、`set_native_host_registry_at()` 与 `query_native_host_registry_at()` | 免管理员权限读写 Chrome/Edge Native Messaging Host `HKCU` 注册表项 |
| `crates/cli/src/lib.rs`, `agent.md` | 升级 `register-host` 支持 `--exe`、`--extension-id`、`--manifest-out`、`--browser <all\|chrome\|edge>`、`--install`、`--uninstall`，同步更新 [agent.md](../../agent.md) | 一条命令完成宿主清单落盘与 Chrome/Edge 双浏览器注册/卸载 |
| `extension/background.js` | 实现 MV3 `NativeBridgeClient` 4 阶段 WebCrypto HMAC-SHA256 握手（`rustcatch-hello-v{ver}:{challenge_id}:{nonce}:{origin}:{instance_id}`）、`webRequest` 媒体嗅探（`.m3u8`/`.mpd`/`.mp4`/`.webm` 及 MIME，过滤 `googlevideo` 分片）、`downloads.onCreated` 自动拦截两阶段移交及右键菜单；修复 HMAC 签名拼接格式以与 Rust `crates/ipc/src/validation.rs` 严格对齐 | 打通浏览器下载接管与媒体资源嗅探上行链路 |
| `extension/popup.html`, `extension/popup.js`, `extension/video.js` | 构建无内联脚本与零 `innerHTML` 的 XSS 安全 Popup 媒体候选面板与 `<video>` 悬浮下载按钮（含 `Escape` 安全清理） | 提供可加载的 MV3 扩展嗅探交互界面 |
| `crates/nmhost/tests/v03_phase_b_bridge.rs` (新建) | 新增 2 项集成测试：`nmhost_forwards_committed_handoff_and_task_add_to_real_core_ipc`（真实监听 `ControlIpcServer` 核验转发入队 `task.show`）与 `manifest_allowed_origins_loader_and_windows_nmh_registry_roundtrip` | 固定 `nmhost -> Core IPC` 与 Windows 注册表写入的自动回归护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 真机 `.exe` 联调发现并修复的关键对齐缺陷 `[已验证]`

1. **MV3 扩展 4 阶段 `hello` 握手 HMAC 规范串格式不一致**：
   - 在初次对 CI 下载产物执行双 `.exe` Native Messaging 实测（`run_v03b_nmhost_e2e.py`）时，`hello.prove` 阶段返回 `AuthRejected: Invalid HMAC auth_proof`。
   - 根因：Rust 端 `crates/ipc/src/validation.rs` 规范签名为 `rustcatch-hello-v{version}:{challenge_id}:{nonce}:{native_origin}:{instance_id}`（冒号分隔且含前缀），而 `extension/background.js:50` 与早期测试脚本使用了 `{version}|{challenge_id}|...` 竖线分隔。
   - 修复（`b88b9fb`）：将 `extension/background.js:50` 修正为 `` `rustcatch-hello-v${protocolVersion}:${challengeId}:${nonce}:${callerOrigin}:${instanceId}` ``，经 Node WebCrypto `crypto.subtle` 与 Python `hmac.new` 对拍确认字节级完全一致（SHA-256 HMAC `845dd922d55942af348c4f0c8be128c11ea3904f9553246be219836fda180a77`）。

---

## 3. 前后实测证据对比

### 3.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | v0.3 Phase A 基线 | v0.3 Phase B 终版实测 (`b88b9fb`, Run `49985878294`) | 证据来源 |
|---|---:|---:|---|
| 本机 `node --check extension/*.js` & WebCrypto HMAC 对拍 | — | **PASS**（Node `crypto.subtle` == Python `hmac` 字节级一致） | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | CI Job `154077709005` |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（6s） | Job `154077709005` |
| CI `Rust Build & Test (windows-latest)` | 95 passed; 0 failed | **97 passed; 0 failed**（34 binaries，0 warnings） | Job `154077760565` |
| CI `Rust Build & Test (macos-latest)` | 95 passed; 0 failed | **97 passed; 0 failed**（34 binaries，0 warnings） | Job `154077760598` |
| CI `Rust Build & Test (ubuntu-latest)` | 95 passed; 0 failed | **97 passed; 0 failed**（34 binaries，0 warnings） | Job `154077760604` |

### 3.2 Windows Release `.exe` 真机 Native Messaging -> Core IPC 下载闭环实测 `[已验证]`

- **产物尺寸**（Run `49984053742` 产物，与 `b88b9fb` Rust 源码零差异）：
  - `rustcatch.exe` **11,501,056 B**（10.968 MB）
  - `rustcatch-cli.exe` **1,323,520 B**（1.262 MB）
  - `rustcatch-nmhost.exe` **1,172,992 B**（1.119 MB）
  - `rustcatch-mcp.exe` **721,408 B**
  - `rustcatch-labserver.exe` **125,440 B**
- **`run_v03b_nmhost_e2e.py` 真实双 `.exe` 7/7 实测输出**：
  1. `register-host --manifest-out` -> `ok=true`，写出规范 `com.rustcatch.bridge.json`。
  2. `doctor` 自动拉起无头核心服务 -> `PID=19444`。
  3. `rustcatch-nmhost.exe` 通过 4 字节小端长度前缀 stdio 完成 4 阶段 `hello` 鉴权 -> `inst-1` 认证通过。
  4. 经 `rustcatch-nmhost.exe` 发送 `handoff.prepare` + `handoff.commit` -> **`forwarded_to_core=True, core_task_id=task-1, ms=44.0`**。
  5. Core 原生 HTTP 引擎从本机测试服务器下载 `nmh_real.bin` -> **`sha256_match: True`**（前缀 `c2a19b29e9a73406`）。
  6. `logs tail` 核验网站对话日志 -> **`has_secret=False, has_redacted=True, has_http=True`**（URL 凭据已强制脱敏）。
  7. `daemon stop` -> **`{"stopping":true}`** 优雅退出并清理控制端点。

---

## 4. 状态判定与下一阶段

- `[已验证]`：MV3 扩展 JS 语法与 XSS 安全 DOM 结构、WebCrypto 与 Rust `rustcatch-hello-v1` HMAC 字节级一致、`rustcatch-nmhost.exe` stdio 4 阶段握手与 `manifest` 动态白名单、经 `nmhost` 真实转发至 `rustcatch.exe` Core IPC 并完成下载与 SHA-256 校验、Chrome/Edge `HKCU` 注册表隔离测试键读写、`register-host --install/--uninstall` CLI 契约、三平台 97 项 Rust 测试。
- `[未验证]`：真实桌面 Chrome/Edge 浏览器加载 `extension/` 目录、实际网页点击视频或触发 `chrome.downloads` 自动接管与 Popup 弹窗交互（无头 CI 与 CLI 沙箱无交互式浏览器 UI）。
- **下一阶段**：**v0.3 Phase C** — 在 `Options` 补齐可编辑扩展名分类规则、`runner` 真实代理路由与 CLI/GUI 一键测通代理连通性。
