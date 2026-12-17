# P5-T01 交接文档：FTP/FTPS 协议引擎与 HTTP Basic / Digest 认证

```yaml
phase: "P5-T01"
status: "completed_and_verified_win_linux"
updated_at_utc: "2026-12-17T11:16:30Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/p5-full-parity"
commits:
  - "a54881d" # real FTP/FTPS engine with REST resume and HTTP Basic/Digest auth
  - "c13dda8" # emit immediate initial FTP progress and stabilize REST resume test
ci_run_id: 50037752847
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/50037752847"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/p5-t01"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `Cargo.toml`, `crates/engine/Cargo.toml` | 新增工作区依赖 `native-tls = "0.2"`、`tokio-native-tls = "0.3"`、`base64 = "0.22"` | 启用 FTPS TLS 控制/数据通道升级与 HTTP Basic Base64 编码 |
| `crates/engine/src/ftp.rs` | 保留原策略校验 `evaluate_ftp_resume`，新增完整 `execute_ftp_download()`：支持 `ftp://`、隐式 TLS `ftps://[:990]` 与显式 `AUTH TLS + PBSZ 0 + PROT P`（拒绝降级明文）、`FEAT` 协商、`TYPE I`、`SIZE`/`MDTM` + `REST` 断点续传（`MDTM`/`SIZE` 变更自动从 0 重置 `.part`）、`EPSV`/`PASV` 被动传输、`PASS REDACTED` 脱敏、`SharedRateLimiter` 限速与 SHA-256 原子落盘 | 打通真实 FTP/FTPS 协议下载与可验证断点续传 |
| `crates/engine/src/auth.rs` | 新增 `extract_url_credentials()`、`parse_www_authenticate_headers()`、`build_basic_auth_header()` 与 RFC 7616 `SHA-256` / `SHA-256-sess` `build_digest_auth_header()` | 支持 HTTP Basic 与 SHA-256 Digest 认证挑战解析与凭据构造 |
| `crates/engine/src/transfer.rs` | 在 `send_with_redirects()` 中剥离请求 URL 明文 `userinfo`、清除重定向携带动态认证头、处理 `401 Unauthorized` 质询（Basic/SHA-256 Digest；跨站重定向严格拒绝转发；仅 SSPI 协议清晰返回 `AuthRequired`）并在日志中以 `[REDACTED]` 脱敏敏感请求头 | 完成企业认证边界防护、防跨站凭据泄露与日志零泄密 |
| `crates/app/src/{runner,ipc_dispatch,ui}.rs`, `crates/cli/src/lib.rs`, `agent.md` | 新增 `DownloadEngineMode::NativeFtp` 与 `handle_native_ftp_request()`；UI/IPC 放行 `ftp`/`ftps`、显式拒绝 `sftp://`（CLI 退出码 `2` / `InvalidRequest`）；CLI `task add --engine` 新增 `ftp` 并同步 [agent.md](../../agent.md) | 贯通 CLI/UI/Daemon 对 FTP/FTPS 与 SFTP 拒绝契约 |
| `crates/app/tests/p5_t01_ftp_and_auth.rs` (新建) | 新增 8 项集成测试：FTP 全量下载与密码脱敏、同 `MDTM`/`SIZE` `REST` 续传与 `MDTM` 变更重置 `.part`、FTPS 显式 TLS 拒降明文、`sftp://` 拒绝、`http` Basic / RFC 7616 SHA-256 Digest、跨站重定向剥离凭据、纯 `Negotiate` 返回 `AuthRequired` | 固化协议行为与安全不变量回归测试 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. CI 与真实 `.exe` 实测结果 `[已验证]`

### 2.1 CI 构建测试（Run `50037752847`, `c13dda8`）
- `Contract Schema & Offline Protocol Suite` (`154251672485`): `success`（25/25 离线套件全过）
- `Rust Build & Test (ubuntu-latest)` (`154251763878`): `success` — **115 passed across 38 binaries, 0 failed, 0 warnings**
- `Rust Build & Test (windows-latest)` (`154251763933`): `success` — **115 passed across 38 binaries, 0 failed, 0 warnings**
- `Rust Build & Test (macos-latest)` (`154251763944`): **归档时刻仍处于 GitHub Actions `queued` 排队状态**（`[未验证]`，待后续阶段一并复核 macOS 编译结果）

### 2.2 真实 Windows Release `.exe` E2E（`run_p5_t01_exe_e2e.py` 4/4 全过）
- **产物尺寸**：`rustcatch.exe` **13,245,952 B**、`rustcatch-cli.exe` **1,478,656 B**、`rustcatch-nmhost.exe` **1,188,352 B**、`rustcatch-mcp.exe` **734,720 B**、`rustcatch-labserver.exe` **125,440 B**。
- **实测输出**：
  1. 真实 `rustcatch-cli.exe task add ftp://alice:e2eSecret99@127.0.0.1:<port>/pub/ftp_e2e.bin --wait`：`Completed`（`task-1`，`sha256=b4d9196e334d...`），`logs tail task-1` 含 `PASS REDACTED` 且无 `e2eSecret99`（`zero_secret_leak=True`）。
  2. 真实 `rustcatch-cli.exe task add http://alice:digestE2e@127.0.0.1:<port>/digest.bin --wait`：`Completed`（`task-2`，`sha256=b795782e7ce3...`），`logs tail task-2` 无 `digestE2e`（`zero_secret_leak=True`）。
  3. `task add sftp://alice@127.0.0.1/secret.bin` 严格返回退出码 `2`（`InvalidRequest` + `SFTP`）；`media inspect ftp://mirror.example.org/test.iso` 返回 `routed_engine="native_ftp"`。
  4. `rustcatch.exe --start-minimized` 空闲内存 **`WorkingSet_MB=112.45`**，`daemon stop` 返回 **`CLEAN_EXIT_CODE=0`**、`ENDPOINT_CLEANED_UP=True`。

---

## 3. 状态判定与下一阶段

- `[已验证]`：FTP 下载与 `PASS REDACTED` 日志脱敏、同 `MDTM`/`SIZE` 下 `REST` 续传与 `MDTM` 变更重置 `.part`、显式 `AUTH TLS` 拒绝明文降级、`sftp://` 显式拒绝（退出码 `2`）、HTTP Basic 与 RFC 7616 `SHA-256` Digest、跨站重定向剥离凭据、纯 `Negotiate` 拒绝、Windows 与 Ubuntu 115 项测试及 Windows `.exe` E2E（内存 `112.45 MB`）。
- `[未验证]`：1) `macos-latest` CI 任务 `154251763944`（归档时仍在队列排队）；2) 真实公网 FTPS（正式 CA 证书与 `AUTH TLS`/`990`）；3) 企业 Active Directory 域控下 NTLM/Kerberos/Negotiate SSPI 实测（缺 AD 域环境，保留 `needs_env`）。
- **下一阶段**：推进最后一个 P5 任务 **P5-T04**（macOS / Linux 桌面能力适配层 + 全项目完工评审）。
