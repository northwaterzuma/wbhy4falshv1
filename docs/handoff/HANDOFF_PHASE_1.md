# Phase 1 交接文档：数据安全与稳定底座（独立网站对话日志目录 + 原子持久化 + 组件缓存 + 进程树真取消）

```yaml
phase: "Phase 1"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T00:52:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.2-chief-upgrade"
phase1_commit: "103b003b515681eec0989c8b9f0af375817d8482"
ci_run_id: 49944362732
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49944362732"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/phase-1"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/site_log.rs` (新建) | `SiteLogConfig`, `LogRedactor`, `SiteLogStore`, `SiteDialogueHandle`, `run_retention_cleanup()` | 独立网站对话日志目录 (`logs/site-dialogue/YYYY-MM-DD/*.jsonl` + `index.jsonl` + `daemon/` + `retention.json`) 与零绕过强制脱敏 |
| `crates/app/src/store.rs` (新建) | `PersistedState`, `StateRepository`, `JsonWalStore`, `reconcile_recovered_state()` | 纯 Rust 原子 JSON+WAL 状态持久化、`.bak` 自动回退、高 `schema_version` 拒写、崩溃窗口态协调 |
| `crates/app/src/process_tree.rs` (新建) | `ManagedChild`（Windows `CreateJobObjectW`/`TerminateJobObject`；Unix `process_group(0)`/`kill(-pgid, SIGKILL)`） | `Pause`/`Cancel` 时 `<= 500ms` 终止整棵子进程树（含 `yt-dlp`/`ffmpeg`/`deno`） |
| `crates/tools/src/components.rs` | `hash_file_streaming()` (64 KiB) + `ComponentVerificationCache` + `verify_ready_for_execution_cached()` | 消除每次任务同步全量读盘 ~200MB 的瓶颈与内存尖峰 |
| `crates/app/src/runner.rs` | 多线程有界并发池 (`spawn_worker_with_config`)、`WorkerEvent::Cancelled`、`WorkerHandle::cancel()`、接入 `SiteLogStore` & `ManagedChild` | 解决单线程阻塞与“点停止停不掉”的死穴，并落盘网站对话事件 |
| `crates/app/src/task_coordinator.rs` | 新增 `export_persisted_fields()` & `restore_persisted_fields()` | 隔离敏感 `ContextRecord`，仅持久化安全任务/交接/墓碑状态 |
| `crates/app/src/model.rs`, `batch.rs` | 删除 `"2026-11-16T08:00:00Z"` 硬编码，改用 `chrono::Utc::now().to_rfc3339()` | 修复真实创建时间与导出时间 |
| `crates/app/src/ui.rs`, `app.rs`, `main.rs`, `lib.rs` | 新增 `new_persistent()` 与 `persist_state()`，取消联动 `worker.cancel()`，`push_log` 强制脱敏，日志窗展示网站对话日志目录路径 | 生产入口完整持久化与脱敏闭环；`Default` 保留纯内存以隔离单测 |
| `crates/app/tests/phase1_foundation.rs` (新建) | 6 项集成/回归测试（持久化崩溃恢复、高版本拒写、零明文泄密、日志滚动清理、`<500ms` 进程树强杀、并发池无死锁） | H1 可证伪假设回归护栏 |
| `crates/tools/tests/streams_and_proc.rs` | 新增 `test_component_verification_cache_avoids_redundant_hashing_and_detects_tamper` | 组件缓存命中与篡改拒绝回归护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 前后实测证据对比（H1 闭环验证）

### 2.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | Phase 0 基线 | Phase 1 实测 | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings，1.43s）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出 |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（33 SHA-256 + 25/25 离线套件） | Job `153940186383` |
| CI `Rust Build & Test (windows-latest)` | 67 passed; 0 failed | **74 passed; 0 failed**（0 warnings） | Job `153940247113` |
| CI `Rust Build & Test (ubuntu-latest)` | 67 passed; 0 failed | **74 passed; 0 failed**（0 warnings） | Job `153940247162` |
| CI `Rust Build & Test (macos-latest)` | 67 passed; 0 failed | **74 passed; 0 failed**（0 warnings） | Job `153940247268` |

### 2.2 新增 7 项回归测试在三平台实测均通过 `[已验证]`
1. `test_persistence_roundtrip_and_crash_reconciliation`：验证 `Running`/`Cancelling`/`Completed` 恢复与状态协调。
2. `test_persistence_refuses_overwrite_higher_schema_version`：验证 `schema_version = 999` 拒写且保护原文件。
3. `test_site_dialogue_log_and_zero_secret_leakage`：注入 `Cookie: session=SUPERSECRET`、`Authorization: Bearer SECRET_JWT`、`?sig=SIGN999&token=TOK888&id=42`，扫描全部日志文件敏感字出现次数严格为 **0**，保留 `id=42` 与 `REDACTED`。
4. `test_site_log_retention_cleanup_enforces_age_and_size_caps`：验证过期日期目录删除及超限旧文件淘汰与 `retention.json` 生成。
5. `test_process_tree_kill_completes_under_500ms`：Windows (`cmd -> ping`) 与 Unix (`sh -> sleep`) 实测 `kill_tree()` 均在 `< 500ms` 内终止整棵进程树。
6. `test_concurrent_worker_pool_and_cancel_do_not_deadlock`：并发提交通道 + 取消无死锁且正确落盘 `index.jsonl`。
7. `test_component_verification_cache_avoids_redundant_hashing_and_detects_tamper`：二次校验零重算 (`hash_computations == 1`)，篡改文件后立刻捕获 `ToolUnavailable`。

### 2.3 Windows Release 二进制实测对比 `[已验证]`

| 二进制文件 | Phase 0 (MB) | Phase 1 (Bytes / MB) | 变化 |
|---|---:|---:|---|
| `rustcatch.exe` | 7.485 MB | 8,477,696 B (**8.085 MB**) | +0.600 MB（含持久化/日志/进程树模块） |
| `rustcatch-nmhost.exe` | 0.994 MB | 1,053,184 B (**1.004 MB**) | +0.010 MB |
| `rustcatch-mcp.exe` | 0.675 MB | 719,872 B (**0.687 MB**) | +0.012 MB |
| `rustcatch-cli.exe` | 0.454 MB | 475,648 B (**0.454 MB**) | 0（CLI 改造在 Phase 3） |
| `rustcatch-labserver.exe` | 0.120 MB | 125,440 B (**0.120 MB**) | 0 |

#### `rustcatch.exe` 运行时目录创建实测（本机设置 `RUSTCATCH_DATA_DIR` & `RUSTCATCH_LOG_DIR` 运行 1500ms）
- 存活与工作集：`gui_1500ms_alive=True`，`WorkingSet64 = 110.45 MB`（与 Phase 0 基线 `110.48 MB` 持平，未引入额外内存退化）。
- 自动落盘生成的文件（真实读取内容验证）：
  - `logs/retention.json` (130 B)：`last_cleanup_utc = 2026-12-17T00:51:02Z`, `remaining_bytes = 0`
  - `logs/daemon/daemon-2026-12-17.jsonl` (127 B)：`{"ts_utc":...,"level":"info","category":"startup","message":"Initialized fresh state store"}`
  - `logs/site-dialogue/` 目录已自动就绪。

---

## 3. 结论边界标注

- **`[已验证]`**：Phase 1 所有基础设施已实现并通过 Windows/Ubuntu/macOS 三平台 CI 74/74 全绿（0 warnings），Windows Release 包在本机启动无崩溃且自动生成了 `logs/daemon/` 与 `retention.json`。
- **`[未验证]`**：真实外网大文件 HTTP 多段下载（需 Phase 2 接入 `reqwest` 原生引擎）、真实组件包下的 `yt-dlp` 真机取消实测、CLI 与 GUI 跨进程联动（需 Phase 3 IPC）。

---

## 4. 下一阶段（Phase 2）入口条件与任务清单

**入口条件**：Phase 1 交接文档经评审确认后启动 Phase 2。

**Phase 2 首要任务**：
1. 在 `crates/engine` 引入 `reqwest`（已在 workspace `Cargo.toml` 声明），实现原生 HTTP 多段 Range 下载器 `HttpTransferWorker`，串联既有 `http_validator`、`SegmentPlanner`、`TransferCheckpoint::save_durable`、`SharedRateLimiter`。
2. `runner` 按任务来源自动路由（`direct_http` → 原生多段 HTTP 引擎；媒体页/HLS/DASH → 受控 `yt-dlp` 管线），同时把所有原生 HTTP 请求/响应/Range 决策/重定向写入 `logs/site-dialogue/`。
3. 替换 `runner.rs` 易错的正则字节猜测 `parse_downloaded_bytes`，改用 `yt-dlp --progress-template` 结构化进度输出。
4. 新增本地 `labserver` 真实端到端测试（256 KiB/MiB 多段并行、断点续传、ETag 变更拒绝脏拼接），经三平台 CI 实测留证。
