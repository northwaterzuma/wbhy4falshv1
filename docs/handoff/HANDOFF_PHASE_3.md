# Phase 3 交接文档：单核本机 IPC、全操作 CLI、独立 `agent.md` 与 Windows 实测闭环

```yaml
phase: "Phase 3"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T01:41:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.2-chief-upgrade"
phase3_main_commit: "52cd3e1a8c948df82416176114f98c442cffe7c3"
phase3_hotfix_commit: "c3d5b4d40a5006a468c230e4aca51556a23ef1fe"
ci_run_main_id: 49948854412
ci_run_hotfix_id: 49951046307
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49951046307"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/phase-3-fixed"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/store.rs` | `PersistedState` 扩展 `global_rate_limit_bps`、`default_max_connections`、`network_mode`、`proxy_url`、`default_download_dir` | 持久化 CLI/UI 全局设置并在守护进程重启后生效 |
| `crates/app/src/control_ipc.rs` (新建) | 实现 `ControlIpcServer`、`ControlIpcClient`、`control.endpoint.json`（256 位随机鉴权 Token + 256 KiB 帧上限校验） | 为 CLI 与 GUI/无头核心服务建立单机环回受鉴权控制信道 |
| `crates/app/src/ipc_dispatch.rs` (新建) | 实现 `handle_ipc_request`（覆盖 `task.*`、`media.inspect`、`batch.*`、`queue.*`、`config.*`、`limit.*`、`network.*`、`ui.*`、`logs.*`、`doctor`、`daemon.*`）与 `run_headless_daemon` | 所有业务与界面操作统一走同一内核，保证 CLI 与 GUI 1:1 等价 |
| `crates/app/src/{ui,app,main,lib}.rs` | `rustcatch.exe` 支持 `--headless`、`--data-dir`、`--log-dir`；GUI 每帧 `drain_ipc_requests()` 并挂载唤醒回调 | 打通无界面守护模式与有界面实时联动 |
| `Cargo.toml`, `crates/cli/Cargo.toml`, `crates/cli/src/{lib,main}.rs` | 基于 `clap 4.5` 重写全操作命令行树、`task wait`/`open`/`reveal`、`--json`、标准退出码 `0/2/3/4/5/10`、`--no-autostart`、自动拉起无头守护进程；热修补充 `quote_windows_arg()` 与 Windows `CreateProcessW(..., bInheritHandles = FALSE, CREATE_NO_WINDOW \| CREATE_NEW_PROCESS_GROUP)` | 让外部脚本与 AI Agent 可通过 CLI 驱动全部能力，并消除管道调用方阻塞 |
| `agent.md` (新建), `.github/workflows/{ci,release}.yml` | 编写面向 AI Agent 的独立操作说明书（退出码、全局参数、命令速查表、标准工作流与故障排查），并在 CI/Release 产物中一同打包 | 任何接入该软件的 AI 只需阅读 `agent.md` 即可指挥 RustCatch 工作 |
| `crates/cli/tests/cli_and_agent_doc.rs` (新建) | 4 项集成与单元测试：`agent.md` 漂移检测（校验所有 CLI 子命令均已文档化）、无 daemon `--no-autostart` 返回退出码 `3`、完整 CLI 端到端链路（含密钥脱敏与越权删除拦截）、Windows MSVC 参数转义测试 | 从编译测试阶段阻断 CLI 与 `agent.md` 脱节及协议退化 |

> 约束校验：`docs/agent-spec/` 下受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 本轮实测暴露的真机缺陷与热修闭环 `[已验证]`

- **发现经过**：在 `52cd3e1` 通过 CI 后，本地下载 Windows Release `.exe` 并通过 Python `subprocess.run(..., capture_output=True)` 执行 `run_phase3_exe_e2e.py` 进行真实进程联动实测时，发现虽然 PowerShell 终端直接交互 `rustcatch-cli.exe doctor` 可秒返，但在带 stdout/stderr 管道捕获的调用方（AI Agent、Python `subprocess.run`、Node `execFile`）下，首次触发自动拉起 `rustcatch.exe --headless` 后调用方会无限期阻塞。
- **定位根因**：Rust 标准库 `std::process::Command::spawn()` 在 Windows 上即使配置 `.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())`，仍以 `bInheritHandles = TRUE` 调用 `CreateProcessW`，导致拉起的无头守护进程继承调用方管道写端句柄，CLI 退出后管道写端仍未关闭，引起调用方永久等待 EOF。
- **修复与验证**：提交 `c3d5b4d`，在 `crates/cli/src/lib.rs` 中对 `#[cfg(windows)]` 改用直调 `kernel32::CreateProcessW`（`bInheritHandles = 0` + `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP` + MSVC 转义 `quote_windows_arg`）。重跑 CI 全部通过后下载 `phase-3-fixed` Windows `.exe` 复测 `run_phase3_exe_e2e.py`，8 项断言一次全通、零挂起。

---

## 3. 前后实测证据对比

### 3.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | Phase 2 基线 | Phase 3 实测 (`c3d5b4d`, Run `49951046307`) | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings，2.84s）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出 |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（33 SHA-256 + 25/25 离线套件） | Job `153962779678` |
| CI `Rust Build & Test (macos-latest)` | 83 passed; 0 failed | **87 passed; 0 failed**（31 binaries） | Job `153962831648` |
| CI `Rust Build & Test (ubuntu-latest)` | 83 passed; 0 failed | **87 passed; 0 failed**（31 binaries） | Job `153962831652` |
| CI `Rust Build & Test (windows-latest)` | 83 passed; 0 failed | **87 passed; 0 failed**（31 binaries） | Job `153962831665` |

### 3.2 Windows Release 二进制实测（CI Run `49951046307` 产物） `[已验证]`

| 产物文件 | Phase 2 (Bytes / MB) | Phase 3 实测 (Bytes / MB) | 说明 |
|---|---:|---:|---|
| `rustcatch.exe` | 10,516,480 B (10.029 MB) | 11,147,776 B (**10.631 MB**) | 新增本地控制 IPC 与 `--headless` 守护分发 |
| `rustcatch-cli.exe` | Stub | 1,278,464 B (**1.219 MB**) | 完整 `clap` CLI + Windows `CreateProcessW` 脱离拉起 |
| `rustcatch-nmhost.exe` | 1,052,672 B (1.004 MB) | 1,052,672 B (**1.004 MB**) | 无变化 |
| `rustcatch-mcp.exe` | 719,872 B (0.687 MB) | 720,896 B (**0.688 MB**) | — |
| `rustcatch-labserver.exe` | 125,440 B (0.120 MB) | 125,440 B (**0.120 MB**) | — |
| `agent.md` | 不存在 | **已包含在产物根目录 (`True`)** | 随 Release/CI 产物分发 |

### 3.3 Windows 真机 `.exe` 全链路端到端实测（`run_phase3_exe_e2e.py`） `[已验证]`

通过 Python `subprocess.run(..., capture_output=True)` 驱动 `rustcatch-cli.exe`（自动拉起隔离的 `rustcatch.exe --headless` 并对接本地 HTTP Range 服务端）：

| 步骤 | 命令与断言 | 退出码 | 耗时 | 实测结果 |
|---|---|---:|---:|---|
| 1 | `rustcatch-cli.exe --json doctor`（首次自动拉起无头守护进程） | `0` | `431.74 ms` | `pid=17816`，`secrets_redacted=true`，未触发管道挂起 |
| 2 | `task add "http://127.0.0.1:.../demo.bin?sig=TOPSECRET_P3&id=5" --wait` | `0` | `189.38 ms` | `state="Completed"`, `phase="Commit"`, `bytes_received="65536"` |
| 3 | 校验落盘文件 `demo.bin` SHA-256 | — | — | 与服务端 65536 B 原文完全一致 (`True`, `59595f1c3c6cb2db`) |
| 4 | `task list` | `0` | `20.67 ms` | `total=1`，`source_display` 已脱敏为 `?sig=REDACTED&id=5` |
| 5 | `logs tail task-1` | `0` | `41.27 ms` | `contains_TOPSECRET_P3=False`、`contains_REDACTED=True`、`contains_http_response=True` |
| 6 | `daemon stop` | `0` | `22.27 ms` | 返回 `{"stopping":true}` |
| 7 | 验证 `control.endpoint.json` 自动删除 | — | — | `endpoint_cleaned_up=True` |
| 8 | 停止后执行 `--no-autostart task list` | `3` | `9.59 ms` | 精确返回 `ServiceUnreachable`（退出码 `3`） |

---

## 4. 状态判定与已知边界

- `[已验证]`：全量 CLI 命令与 `agent.md` 同步覆盖、IPC 鉴权与守护进程启停、`CreateProcessW(bInheritHandles=FALSE)` 消除管道阻塞、CLI 触发原生 HTTP 下载并写入脱敏 `site-dialogue`、三平台 87 项单测/集成测试与 25 项离线契约测试全过。
- `[未验证]`：Phase 4 计划实施的 `egui` 自绘视觉排版、虚拟滚动 5,000 任务帧率、事件驱动重绘、`Options` 界面编辑持久化及真实 GPU 窗口 GUI 交互闭环尚待 Phase 4 实现并验证。

---

## 5. 下一阶段入口

- **下一阶段**：Phase 4 — `egui` 自绘排版与高精度浅色 IDM 界面（`fonts.rs` 等宽数字与系统 CJK 回退、`theme.rs` Design Tokens、`table_view.rs` `Painter`+`Galley` 虚拟滚动表格与 UI-04 速度曲线画布、Worker 事件驱动重绘、可编辑 `Options` 对话框、隐藏 `SiteGrabber` 占位入口、5,000 任务性能与持久化回归测试）。
