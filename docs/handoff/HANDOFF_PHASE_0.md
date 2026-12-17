# Phase 0 交接文档：仓库建立、零告警基线与 CI 实测

```yaml
phase: "Phase 0"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T00:39:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.2-chief-upgrade"
base_commit: "cd02a9d"
phase0_commit: "9b506d3c874a2b9ce7ed6408bd563c73c2e38556"
ci_run_id: 49941786320
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49941786320"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/phase-0"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 备注 |
|---|---|---|
| `crates/app/src/lib.rs` (L14) | 删除未使用的 `pub use app::*;` | 消除 `unused_imports` 告警 |
| `crates/mcp/src/lib.rs` (L12) | `default_stdio_Read_add_control` 重命名为 `default_stdio_read_add_control` | 消除 `non_snake_case` 告警 |
| `crates/mcp/src/main.rs` (L6) | 同步更新调用点 `default_stdio_read_add_control()` | 与 `lib.rs` 保持一致 |
| `docs/DEVELOPMENT_PLAN_V02.md` | 新建 v0.2 首席工程师通盘开发文档 | 锁定三件事标准、三大架构专项、H0–H4 可证伪假设与 D1–D6 决策 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 前后实测证据对比

### 2.1 编译与测试矩阵 `[已验证]`

| 检查项 | Phase 0 前基线 | Phase 0 后实测 | 证据来源 |
|---|---|---|---|
| 本机 `cargo check --workspace --all-targets` | PASS，**2 warnings** | PASS，**0 warnings**（37.01s） | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出（协议模拟，非 Rust 代码） |
| 本机 `cargo test -p mdm-ipc` | FAIL (`dlltool.exe` 缺失, exit=101) | FAIL (`dlltool.exe` 缺失, exit=101) | 本机缺 MinGW/MSVC 链接器，按决策交由 CI |
| CI `Contract Schema & Offline Protocol Suite` | — | **success**（33 条 SHA-256 全部 OK + 25/25 离线套件通过） | Job `153931443748` |
| CI `Rust Build & Test (windows-latest)` | — | **success**（**67 passed; 0 failed**，0 warnings） | Job `153931511399` |
| CI `Rust Build & Test (ubuntu-latest)` | — | **success**（**67 passed; 0 failed**，0 warnings） | Job `153931511476` |
| CI `Rust Build & Test (macos-latest)` | — | **success**（**67 passed; 0 failed**，0 warnings） | Job `153931511387` |

### 2.2 CI 产出的 Windows Release 二进制实测基线 `[已验证]`

从 Run `49941786320` 下载产物 `rustcatch-x86_64-pc-windows-msvc`（压缩包 7,232,655 bytes）在本机实测：

| 二进制文件名 | 精确体积 (Bytes) | 体积 (MB) |
|---|---:|---:|
| `rustcatch.exe` | 7,848,960 | 7.485 |
| `rustcatch-nmhost.exe` | 1,041,920 | 0.994 |
| `rustcatch-mcp.exe` | 707,584 | 0.675 |
| `rustcatch-cli.exe` | 475,648 | 0.454 |
| `rustcatch-labserver.exe` | 125,440 | 0.120 |

#### `rustcatch-cli.exe` 基线耗时与输出采样（每项连续执行 5 次）

| 命令 | 退出码 | min | median | max | 实测输出（确认当前为假 Stub） |
|---|---:|---:|---:|---:|---|
| 无参数 | `2` | — | — | — | `Usage: rustcatch-cli <add|list|show|pause|resume|cancel|retry|wait|doctor|register-host>` |
| `doctor` | `0` | 6.74 ms | 7.19 ms | 81.02 ms | `{"component_lock_status":"unresolved_do_not_execute","native_host":"com.rustcatch.bridge","project":"RustCatch","protocol_version":1,"secrets_redacted":true}` |
| `list` | `0` | 6.02 ms | 6.35 ms | 7.83 ms | `{"command":"list","status":"ok"}` |
| `add https://example.com/test.zip --idempotency-key phase0-baseline` | `0` | 5.89 ms | 6.41 ms | 8.47 ms | `{"idempotency_key":"phase0-baseline","note":"Asynchronous submission accepted; use 'wait <task_id>' to block until completion.","status":"accepted","url":"https://example.com/test.zip"}` |
| `register-host` | `0` | 6.96 ms | 7.56 ms | 8.35 ms | 输出合法 `com.rustcatch.bridge` Native Messaging JSON |

#### `rustcatch.exe` 进程启动采样
- 启动后 1200ms 存活检查：`gui_1200ms_alive=True`（无闪退崩溃），此时进程 `WorkingSet64 = 110.48 MB`（随后已清理结束进程）。
- **基线修正提示**：110.48 MB 包含了 OpenGL/eframe 渲染上下文与 2.1MB 内嵌字体的工作集，后续 Phase 4 优化界面时须以此 `110.48 MB` 作为实测参照，不拍脑袋宣称 `<50 MB`（如需更低内存需独立评估软件/轻量渲染后端）。

---

## 3. 结论边界标注

- **`[已验证]`**：源码与 `cd02a9d` 一致（标准化 LF 后 0 差异）；全仓编译 0 warnings；CI 三平台均 `67 passed; 0 failed`；Windows Release 二进制可在本机直接运行，CLI 当前确认为假 Stub，GUI 进程启动 1.2s 内无崩溃且工作集为 110.48 MB。
- **`[未验证]`**：GUI 窗口在真机桌面下的菜单/字体/DPI 视觉表现及鼠标键盘交互；`rustcatch.exe` 实际连接外网下载 YouTube/直链；扩展真实安装联调。
- **`[推测]`**：`rustcatch.exe` 的 110.48 MB 工作集主要由 GPU/WGL 驱动与字体纹理缓存贡献，待 Phase 4 按需采集对比证实。

---

## 4. 风险与阻塞记录

1. **本机无 C 链接器**：本机 `x86_64-pc-windows-gnu` 缺 `dlltool.exe`，所有链接、`cargo test` 与 `.exe` 产出自 Phase 0 起均稳定以 GitHub Actions CI (`windows-latest` MSVC) 产出会诊回传，耗时约 7–9 分钟/轮。
2. **CLI 与核心断层**：当前 `rustcatch-cli.exe` 尚未接入真实状态与 IPC，留待 Phase 3 彻底替换。

---

## 5. 下一阶段（Phase 1）入口条件与任务清单

**入口条件**：Phase 0 交接文档经评审确认后启动 Phase 1。

**Phase 1 首要任务**：
1. **原子持久化存储**（纯 Rust 原子 JSON + WAL，零 C 依赖）：落盘 `tasks`、`handoffs`、`queues`、`config`、`add_url_history`；删除 `model.rs:128` 写死的时间戳；启动时自动调用崩溃协调逻辑。
2. **Windows Job Object 真取消 + 并发 worker 池**：重构 `runner.rs` 消除单线程串行阻塞，`ControlOp::Pause/Cancel` 必须在 `≤ 500ms` 内终止整棵 `yt-dlp + ffmpeg + deno` 子进程树。
3. **组件校验元数据缓存**：替换 `components.rs:75` 每次任务启动都同步全量读取 ~200MB 工具算 SHA-256 的逻辑，改为首次校验 + O(1) 元数据核对。
4. **独立网站对话日志目录**：实现 `<data_root>/logs/site-dialogue/YYYY-MM-DD/<task_id>__<attempt_id>__<host>.jsonl`、`logs/index.jsonl`、强制 `LogRedactor` 脱敏管道与 14 天 / 200 MiB 自动滚动清理。
