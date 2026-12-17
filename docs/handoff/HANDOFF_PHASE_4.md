# Phase 4 交接文档：`egui` 自绘排版、高性能虚拟滚动表格、事件驱动重绘与内存实测闭环

```yaml
phase: "Phase 4"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T02:08:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.2-chief-upgrade"
phase4_main_commit: "769ff1f4303e650dc1938fadb98d2259fedab4eb"
phase4_mem_opt_commit: "6f1d71943983086ce65a60227daa5c2a8e942b43"
ci_run_id: 49955265275
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49955265275"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/phase-4-lean"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/fonts.rs` | 抽出纯函数 `build_font_definitions(load_system_fallback)`；`Proportional` 首选内嵌 `NotoSansSC`，`Monospace` 保留 egui 原生等宽字体在第 0 位并将 `NotoSansSC` 后置；`install_chinese_font` 默认关闭系统大字体加载，支持环境变量 `RUSTCATCH_SYSTEM_CJK_FONT=1` 按需开启 | 解决速度/大小/百分比数字水平抖动，同时避免启动强制加载系统 19 MB `msyh.ttc` 导致内存暴涨 |
| `crates/app/src/theme.rs` (新建) | 定义 `IdmTheme` 浅色 Design Tokens、`apply_idm_light_theme()`、`snap_px()` 物理像素对齐，以及 `format_bytes`/`format_speed`/`format_eta`/`state_badge` 确定性格式化函数 | 保持零浏览器内核开销与 IDM 经典浅色高密专业视觉体系 |
| `crates/app/src/table_view.rs` (新建) | 基于 `egui::Painter` + `LayoutJob`/`Galley` + `ScrollArea::show_rows` 实现虚拟滚动多列表格（26px 排序/拖宽表头、24px 紧凑行高、文本截断 `…`、内联进度条、单选/Ctrl/Shift 多选、双击打开、右键菜单、空状态引导）、单遍 O(N) `compute_category_counts()` 与 UI-04 速度曲线 `paint_task_progress_canvas()` | 消灭每帧 O(N) 控件重建与 10 次全表扫描，把 5,000 任务帧开销压到 O(visible_rows) |
| `crates/app/src/runner.rs` | 新增 `WorkerEventSender` 与 `WorkerHandle::set_wake_callback()`，在每条下载进度/日志/终态事件发出时主动触发 `egui::Context::request_repaint()` | 将原先 500ms 盲轮询升级为事件驱动即时刷新（空闲 0 轮询，活跃 1000ms ETA 兜底） |
| `crates/app/src/{ui,app,main,lib}.rs` | 隐藏未实现的 `SiteGrabber` 占位入口（遵循 D6）；工具栏增设搜索框；支持 `Ctrl+N`/`Ctrl+A`/`Delete`/`Escape` 快捷键与双击打开文件/所在目录；将 `Options` 占位窗口替换为真实可编辑设置表单（默认保存目录、连接数 1..=16、全局限速 KB/s、网络模式、代理地址、关闭到托盘、`site-dialogue` 日志路径只读展示）并持久化 | 完善第一天到长期重度使用的桌面端核心交互与配置闭环 |
| `crates/app/tests/phase4_ui_perf.rs` (新建) | 新增 4 项测试：`font_definitions_keep_monospace_digits_and_cjk_fallback`、`theme_formatters_and_pixel_snap_are_deterministic`、`virtual_table_handles_5000_tasks_within_frame_budget`、`options_changes_persist_and_reload_cleanly` | 对字体排布、像素对齐、5,000 任务虚拟渲染帧时间及选项持久化建立自动回归护栏 |

> 约束校验：`docs/agent-spec/` 下受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. “先量、后改、再量”实测发现与闭环 `[已验证]`

- **内存回退优化前后对比**：
  - 在 `769ff1f` 版本中，为了给生僻字提供兜底，代码在 GUI 启动时自动探测并加载系统 `C:\Windows\Fonts\msyh.ttc`（约 19 MB 字体文件进入图集）。下载 Windows Release `.exe` 本地实测发现 `rustcatch.exe` 1.5s 空闲 `WorkingSet64` 从 Phase 2 的 `112.46 MB` 跳升到 **`169.14 MB`**（+56.68 MB）。
  - 按“先量、后改、再量”原则，于 `6f1d719` 将系统大字库改为仅当设置环境变量 `RUSTCATCH_SYSTEM_CJK_FONT=1` 时按需加载，默认沿用覆盖 GB2312 常用字的内嵌 `NotoSansSC-subset.ttf`。
  - 重新通过 CI Run `49955265275` 编译下载 `phase-4-lean` 复测，空闲 `WorkingSet64` 回落至 **`111.78 MB`**（较修改前下降 **57.36 MB**，且比 Phase 2 的 `112.46 MB` 更低）。

---

## 3. 前后实测证据对比

### 3.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | Phase 3 基线 | Phase 4 实测 (`6f1d719`, Run `49955265275`) | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings，2.27s）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | 本机命令输出 |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（12s） | Job `153976780994` |
| CI `Rust Build & Test (ubuntu-latest)` | 87 passed; 0 failed | **91 passed; 0 failed**（32 binaries，0 warnings） | Job `153976882757` |
| CI `Rust Build & Test (macos-latest)` | 87 passed; 0 failed | **91 passed; 0 failed**（32 binaries，0 warnings） | Job `153976882774` |
| CI `Rust Build & Test (windows-latest)` | 87 passed; 0 failed | **91 passed; 0 failed**（32 binaries，0 warnings） | Job `153976882794` |

### 3.2 Windows Release 产物与 GUI/CLI 真机实测 `[已验证]`

| 测量项 | Phase 2 / Phase 3 基线 | Phase 4 最终实测 (`phase-4-lean`) | 说明 |
|---|---:|---:|---|
| `rustcatch.exe` 体积 | 10.631 MB | 11,330,560 B (**10.806 MB**) | 自绘主题/表格/Sparkline/Options 增加约 +182 KB |
| `rustcatch-cli.exe` 体积 | 1.219 MB | 1,277,440 B (**1.218 MB**) | — |
| `rustcatch-nmhost.exe` 体积 | 1.004 MB | 1,053,696 B (**1.005 MB**) | — |
| `rustcatch-mcp.exe` 体积 | 0.688 MB | 721,920 B (**0.688 MB**) | — |
| `rustcatch-labserver.exe` 体积 | 0.120 MB | 125,440 B (**0.120 MB**) | — |
| `agent.md` 随包存在 | `True` | **`True`** | 与可执行文件同包分发 |
| GUI 1.5s 存活与内存 (`WorkingSet64`) | 112.46 MB (Phase 2) | **`111.78 MB`** (`GUI_ALIVE=True PID=26156`) | 先量后改从 169.14 MB 压回至 111.78 MB |
| GUI IPC 联动（`--no-autostart doctor` / `daemon stop`） | 未联测 | **exit `0` / `CLEAN_EXIT_CODE=0`** | `ViewportCommand::Close` 优雅关闭零强杀 |
| CLI+daemon+HTTP E2E (`run_phase4_exe_e2e.py` 8 项) | 8/8 通过 | **8/8 通过**（`doctor` `80.68 ms`，`task add --wait` `66.83 ms`，SHA-256 一致，`logs tail` 零泄密 `TOPSECRET_P3`） | 零回归 |

---

## 4. 状态判定与已知边界（双视角终审输入）

- `[已验证]`：5,000 任务虚拟滚动表格无窗口测试帧预算（`< 50ms` 均值在 Win/Ubuntu/macOS CI 全绿通过，CI 日志显示含构建+渲染全套耗时约 0.11s）；选项保存与重载持久化往返；`rustcatch.exe` 真实启动存活、IPC 响应、优雅退出及 `111.78 MB` 工作集内存；全量 CLI + `agent.md` + `site-dialogue` 脱敏日志 8 项端到端实测。
- `[未验证]`：真实显示器 DPI 缩放切换下的肉眼排版观感、鼠标拖拽列分隔线/点击表格行的真机人工目视操作、Windows 系统托盘图标实装（`close_to_tray` 布尔配置已持久化，真实系统托盘图标 `tray-icon` 尚未接入）、Browser Extension 与 `rustcatch-nmhost.exe` 在真实 Chrome/Edge 中的端到端拦截联调、真实 `yt-dlp`/`Deno`/`FFmpeg` 二进制写入 `COMPONENT_LOCK.json` 哈希后的实网视频下载。
- **竞品评审视角短板**：(1) 仍使用 `111.78 MB` 内存（主要来自 `eframe`/`wgpu`/OpenGL 上下文开销，高于 C++/Win32 原生 IDM 的 ~15 MB 常驻，但在 Rust 无浏览器内核方案下已显著低于 Electron/WebView2 的 250–400 MB）；(2) 内嵌中文字体为 GB2312 子集，遇到冷僻汉字需用户自行设置 `RUSTCATCH_SYSTEM_CJK_FONT=1`；(3) 系统托盘常驻与“站点抓取/分类规则定制”未完全补齐。
- **老用户视角短板**：(1) `COMPONENT_LOCK.json` 仍为未解析占位状态（`unresolved_do_not_execute`），导致首次点击视频网站下载时安全闸门会拦截并提示缺少 `yt-dlp`/`Deno`/`FFmpeg` 组件哈希；(2) `Options` 表单虽已打通核心 6 项配置，但尚未包含文件扩展名自动分类编辑与代理连接一键测试。
