# Phase 2 交接文档：原生 HTTP 多段 Range 引擎接线 + 双引擎并行路由 + 结构化进度

```yaml
phase: "Phase 2"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T01:06:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.2-chief-upgrade"
phase2_commit: "8081022fa6c8d13402486958b3cc335a27f150bd"
ci_run_id: 49946383856
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49946383856"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/phase-2"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `crates/engine/Cargo.toml` | 为 `mdm-engine` 引入 `reqwest 0.12` (`native-tls`, `stream`, `socks`, `json`) | 在不引入 `ring`/`aws-lc` C 编译风险的前提下启用原生 HTTP/HTTPS 传输 |
| `crates/engine/src/planner.rs` | 新增 `with_min_block()`, `from_synced_intervals()`, `next_unassigned_segment()`, `release_worker()`, `segment_bounds()`, `total_committed_bytes()`, `has_committed_nonzero_segments()` | 支持断点已同步区间无损恢复与多线程动态分段窃取 |
| `crates/engine/src/transfer.rs` (新建) & `lib.rs` | 实现 `execute_http_download`（HEAD/GET 探测、手动重定向+跨域剥离凭据、206/200/416 严格校验、多线程 `.part` 并发写入、`SharedRateLimiter` 令牌桶限速、2 MiB 检查点、`CollisionPolicy::Rename` 改名防覆盖、64 KiB 流式 SHA-256 校验、完整 HTTP 对话回调） | 把 `mdm-engine` 从纯算法库变成真跑在生产链路上的高并发下载引擎 |
| `crates/tools/src/proc.rs`, `video.rs` | `build_ytdlp_command` 增加 `--progress-template download:RCPROG|...`；`video.rs` 新增 `parse_ytdlp_progress_line()` | 删除正则猜字节，实现确定性结构化进度与速率解析 |
| `crates/app/src/runner.rs` | 新增 `DownloadEngineMode` & `select_download_engine()`、共享 Tokio Runtime、`WorkerHandle::set_global_rate_limit()`、删除 `parse_downloaded_bytes()`、对接 `execute_http_download` 并将每条 HTTP 请求/重定向/响应/拒绝事件写入 `SiteDialogueHandle` | 实现“直链走原生多段引擎，视频页走受控 `yt-dlp`”双引擎并行路由 |
| `crates/app/src/{model,task_coordinator,ui}.rs` | `TaskRecord` 增加 `#[serde(default)] speed_bps`；`apply_worker_progress_meta()` 与 `mark_task_completed_with_artifact()` 记录速率、总大小与 `owned_artifact_paths`；`prepare_add_url` 直链生成 `SourceSpec::DirectHttp`；状态栏展示聚合实时速度 | 界面与状态机完整反映多段传输速率与成品路径 |
| `crates/engine/tests/http_transfer_e2e.rs` (新建) | 5 项本地 TCP HTTP/1.1 端到端测试（多线程提速对比、暂停断点续传零重下、ETag 变更拒绝脏拼接、不支持 Range 降级单流、同名文件重命名保护） | 验证原生 HTTP 引擎核心契约与 H2 假设 |
| `crates/app/tests/phase2_routing.rs` (新建) | 4 项路由与日志测试（双引擎分流规则、原生 HTTP 落盘+零明文泄密 `site-dialogue`、多任务并发、结构化进度解析） | 验证路由、并发池与脱敏日志闭环 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 前后实测证据对比（H2 闭环验证）

### 2.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | Phase 1 基线 | Phase 2 实测 | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings，3.22s）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出 |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（33 SHA-256 + 25/25 离线套件） | Job `153947059626` |
| CI `Rust Build & Test (windows-latest)` | 74 passed; 0 failed | **83 passed; 0 failed**（0 warnings） | Job `153947296669` |
| CI `Rust Build & Test (ubuntu-latest)` | 74 passed; 0 failed | **83 passed; 0 failed**（0 warnings） | Job `153947296619` |
| CI `Rust Build & Test (macos-latest)` | 74 passed; 0 failed | **83 passed; 0 failed**（0 warnings） | Job `153947296722` |

### 2.2 新增 9 项端到端与路由测试全部在三平台实测通过 `[已验证]`
1. `test_native_http_multi_segment_download_matches_sha256_and_beats_single_stream`：512 KiB 限速服务端实测 4 连接多段耗时显著低于单连接，且 SHA-256 完全一致，记录 `http_request` 与 `206` `http_response` 对话。
2. `test_native_http_pause_and_resume_preserves_bytes_without_redownload`：取消后 `.part` 与 `.rcstate` 落盘，恢复时 `resumed_from_bytes >= 64 KiB` 且服务端补充发送字节严格小于未同步余量（证明无重复下载）。
3. `test_native_http_refuses_splice_when_etag_changes`：ETag 从 `"etag-v1"` 变为 `"etag-v2"` 后返回 `ErrorCode::ResourceChanged` 并写入 `range_reject` 对话事件。
4. `test_native_http_single_stream_fallback_when_range_unsupported`：忽略 Range 的服务端自动降级单流且 SHA-256 一致。
5. `test_native_http_collision_policy_rename_never_overwrites_existing_file`：同名用户文件保留原样，新下载落盘为 `sample (1).bin`。
6. `test_dual_engine_routing_rules`：验证 YouTube/m3u8 走 `ytdlp`，普通直链走 `native_http`。
7. `test_runner_routes_direct_http_to_native_engine_and_logs_redacted_dialogue`：直链带 `?sig=SECRET_P2&token=TOK_P2&id=99`，扫描整个 `logs/` 目录敏感词出现次数为 **0**，且保留 `id=99` 与 `http_request`/`http_response`。
8. `test_runner_executes_multiple_native_downloads_concurrently`：2 个并发任务同时完成且 SHA-256 一致。
9. `test_ytdlp_structured_progress_parser`：验证 `RCPROG|...` 在完整数值与 `NA`/`None` 下的精确解析。

### 2.3 Windows Release 二进制实测对比 `[已验证]`

| 二进制文件 | Phase 1 (MB) | Phase 2 (Bytes / MB) | 变化 |
|---|---:|---:|---|
| `rustcatch.exe` | 8.085 MB | 10,516,480 B (**10.029 MB**) | +1.944 MB（引入 `reqwest` + `schannel` HTTP/TLS 传输栈） |
| `rustcatch-nmhost.exe` | 1.004 MB | 1,052,672 B (**1.004 MB**) | 0 |
| `rustcatch-mcp.exe` | 0.687 MB | 719,872 B (**0.687 MB**) | 0 |
| `rustcatch-cli.exe` | 0.454 MB | 475,648 B (**0.454 MB**) | 0（Phase 3 改造） |
| `rustcatch-labserver.exe` | 0.120 MB | 125,440 B (**0.120 MB**) | 0 |

- 运行时启动采样（`RUSTCATCH_DATA_DIR` & `RUSTCATCH_LOG_DIR`，1500ms）：`gui_1500ms_alive=True`，`WorkingSet64 = 112.46 MB`（较 Phase 1 的 `110.45 MB` 增加 ~2 MB），`logs/retention.json` 与 `logs/daemon/daemon-2026-12-17.jsonl` 正常生成。

---

## 3. 结论边界标注

- **`[已验证]`**：原生 HTTP 多段引擎、断点续传、ETag 保护、单流降级、防覆盖、双引擎自动路由与网站对话全脱敏日志已在 Windows/Ubuntu/macOS 三平台通过本地 TCP HTTP/1.1 端到端实测（83/83，0 warnings）。
- **`[未验证]`**：带强反爬/登录态 Cookie 的外网真实 HTTPS 大文件；`rustcatch-cli` 跨进程控制正在运行的 GUI（待 Phase 3 IPC）；GUI 高帧率与多列表格自绘（待 Phase 4）。

---

## 4. 下一阶段（Phase 3）入口条件与任务清单

**入口条件**：Phase 2 交接文档经评审确认后启动 Phase 3。

**Phase 3 首要任务**：
1. **单核本机 IPC 控制面**：在 `crates/app` / `crates/ipc` 建立 Windows Named Pipe / Unix Domain Socket JSON-RPC 服务，让 GUI、CLI、NMHost、MCP 共用唯一 `TaskCoordinator` 与状态持久化。
2. **全操作 CLI 参数化**：使用 `clap` 彻底重写 `crates/cli`，删除全部假打印 Stub，实现 `task` / `media` / `batch` / `queue` / `config` / `limit` / `network` / `ui` / `logs` / `doctor` / `register-host` 全操作 1:1 映射、`--json` 输出与标准退出码（`0/2/3/4/5/10`），支持无 GUI 时自动拉起 `--headless` 服务。
3. **独立 `agent.md` 与 CI 防漂移护栏**：在仓库根及发布包目录落盘 `agent.md`，并编写单元测试遍历 `clap::Command` 树断言每个子命令和核心参数均有文档登记。
