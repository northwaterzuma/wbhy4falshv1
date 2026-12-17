# v0.3 Phase A 交接文档：Windows 系统托盘常驻、关闭最小化到托盘与开机自启

```yaml
phase: "v0.3 Phase A"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T05:20:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.3-roadmap"
commits:
  - "b96eb76099885a600f36eb290da704026933f8f3" # Win32 tray + HKCU autostart + --start-minimized + ui show/hide
  - "121656d880fe531b6784a3e0e99e26f00c3273c3" # Background reactor + Win32 HWND wake for hidden-to-tray IPC
  - "3eb42157c8237e969882672d244bbd4655f3b16a" # Clean exit code 0 when stopping while hidden
ci_run_id: 49981348077
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49981348077"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/v03-phase-a-final"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/autostart.rs` (新建) | 实现 `format_autostart_command()`、Win32 `advapi32` 注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\RustCatch` 读写（`set_registry_autostart_at` / `query_registry_autostart_at` / `apply_windows_autostart`）与 `RUSTCATCH_DISABLE_AUTOSTART_REG=1` 开关 | 零额外 crate 实现免管理员权限开机自启并附带 `--start-minimized` |
| `crates/app/src/tray.rs` (新建) | 基于 Win32 `Shell_NotifyIconW`（`NotifyIconDataW` = 976 B）+ 隐藏消息泵窗口实现原生系统托盘图标、左键/双击恢复、右键菜单（显示窗口/开始队列/暂停队列/退出）、`TaskbarCreated` 重建及 `find_current_thread_window_by_title` / `native_show_and_focus_window` / `native_hide_window` / `native_post_close_window` | 保持零浏览器内核与零 GTK 依赖，在 Windows 原生桌面常驻运行 |
| `crates/app/src/{store,ui,ipc_dispatch,app,lib}.rs` | `PersistedState` 新增 `launch_at_startup`；新增 `ui.show` / `ui.hide` 与 `config launch_at_startup`；`Options` 增加开机自启勾选框；`close_requested` 在 `close_to_tray` 开启且托盘活跃时隐藏到托盘；`文件(F)` 菜单新增真退出 `退出 RustCatch` | 打通界面、持久化、托盘与 CLI 控制闭环 |
| `crates/app/src/main.rs` | 支持 `--start-minimized`；引入 `SharedDesktopApp(Arc<Mutex<RustCatchDesktopApp>>)` 与零轮询 `rustcatch-reactor` 后台线程 | 确保即使主窗口隐藏（`SW_HIDE`）暂停了 `eframe::update`，IPC 请求、托盘点击与下载事件仍毫秒级响应并可干净退出 |
| `crates/cli/src/lib.rs`, `agent.md` | 新增 `rustcatch-cli ui show` / `ui hide` 子命令并同步更新 [agent.md](../../agent.md) | 保持全操作 CLI 1:1 控制与 AI 文档零漂移 |
| `crates/app/tests/v03_phase_a_tray_autostart.rs` (新建) & `phase4_ui_perf.rs` | 新增 4 项测试：带空格自启命令行转义、隔离注册表测试键实测往返、`NotifyIconDataW` 976 字节校验及托盘线程安全启停、`ui.hide/ui.show` 与 `launch_at_startup` 持久化 | 建立跨平台及 Win32 注册表/托盘自动回归护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 真机 `.exe` 实测捕获的两个深层缺陷与闭环 `[已验证]`

1. **窗口隐藏态下 `eframe` 暂停渲染导致 IPC 与托盘点击冻结**：
   - 在初次实现（`b96eb76`）中，仅靠 `ctx.request_repaint()` 在 `eframe::App::update()` 中排空 `ipc_rx` 与 `tray_rx`。真机运行 `rustcatch.exe --start-minimized` 后调用 `ui hide` 将窗口置于 `Visible(false)`，随后步骤 5（`ui status`）与步骤 6（`daemon stop`）全部发生 `os error 10060` 读超时，进程被迫强杀（`FORCED_STOP=True`）。
   - 修复（`121656d`）：引入 `SharedDesktopApp` + 事件驱动 `rustcatch-reactor` 后台线程与 Win32 `HWND` 显隐直控，即使 `SW_HIDE` 期间也由 Reactor 毫秒级排空 IPC/托盘/Worker 事件并通过 `ShowWindow` 唤醒主窗口。
2. **隐藏态收到 `daemon stop` 时 `winit` 事件循环滞留进程未退出**：
   - 在 `121656d` 复测中，隐藏后 `ui status` / `ui show` / `ui hide` / `daemon stop` 响应已全部秒返，但进程未在 600ms 内自行终止（`FORCED_STOP=True`）。
   - 修复（`3eb4215`）：`should_quit` 路径在互斥锁内先取消全部子进程树、原子持久化状态、关闭托盘图标、删除 `control.endpoint.json` 并释放锁后投递 `WM_CLOSE` + `ViewportCommand::Close`，等待 `250ms` 给可见窗口自然退出，若仍因 `SW_HIDE` 阻塞在事件循环则调用 `std::process::exit(0)`，彻底实现零强杀 `CLEAN_EXIT_CODE=0`。

---

## 3. 前后实测证据对比

### 3.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | v0.2.0 基线 | v0.3 Phase A 实测 (`3eb4215`, Run `49981348077`) | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings，0.57s）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出 |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（5s） | Job `154062925817` |
| CI `Rust Build & Test (windows-latest)` | 91 passed; 0 failed | **95 passed; 0 failed**（33 binaries，0 warnings） | Job `154062968860` |
| CI `Rust Build & Test (macos-latest)` | 91 passed; 0 failed | **95 passed; 0 failed**（33 binaries，0 warnings） | Job `154062968867` |
| CI `Rust Build & Test (ubuntu-latest)` | 91 passed; 0 failed | **95 passed; 0 failed**（33 binaries，0 warnings） | Job `154062968869` |

### 3.2 Windows Release `.exe` 真机托盘与隐藏态闭环实测 `[已验证]`

- **产物尺寸**：`rustcatch.exe` **11,504,640 B**（10.972 MB）、`rustcatch-cli.exe` **1,280,512 B**（1.221 MB）、`rustcatch-nmhost.exe` **1,053,184 B**、`rustcatch-mcp.exe` **721,920 B**、`rustcatch-labserver.exe` **125,440 B**。
- **最小化启动与 8 步显隐/退服闭环**：
  - `rustcatch.exe --start-minimized`：`MINIMIZED_GUI_ALIVE=True PID=8632 WorkingSet_MB=112.75`
  - `1. ui status (initial)` -> `hidden_to_tray=true`, `tray_active=true`
  - `2. ui show` -> `3. ui status` -> `hidden_to_tray=false`
  - `4. ui hide` -> **`5. ui status (after hide)`** -> `hidden_to_tray=true`（零超时）
  - **`6. ui show (from hidden)`** -> `7. ui hide` -> **`8. daemon stop (while hidden)`** -> `{"stopping":true}`
  - 进程退出码：**`CLEAN_EXIT_CODE=0`**（无 `FORCED_STOP`），**`ENDPOINT_CLEANED_UP=True`**。
- **CLI + 无头守护 + HTTP 下载 + 脱敏日志回归 (`run_v03a_exe_e2e.py`)**：**8/8 全过**（`doctor` `79.65 ms`，`task add --wait` `210.43 ms`，`sha256_match=True`，`logs tail` 零泄密 `TOPSECRET_P3`，`daemon stop` `43.48 ms`，停服 `--no-autostart` 返回退出码 `3`）。

---

## 4. 状态判定与下一阶段

- `[已验证]`：Win32 托盘图标创建与销毁、`HKCU` 隔离测试键注册表读写、`--start-minimized` 启动、隐藏态下多次 `ui show`/`ui hide`/`ui status`/`daemon stop` 联动、三平台 95 项测试与 25 项离线契约测试。
- `[未验证]`：人工桌面环境下用鼠标真实右击 Win32 托盘弹出菜单并点击“显示/开始队列/暂停队列/退出”、Windows 系统实际注销/重启后由 `HKCU\...\Run` 触发开机启动。
- **下一阶段**：**v0.3 Phase B** — 浏览器扩展 + `rustcatch-nmhost.exe` 真实 Chrome/Edge 嗅探联调与安装注册闭环。
