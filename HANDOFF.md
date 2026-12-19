# RustCatch 开发交接

```yaml
project: RustCatch
spec_version: "1.0"
updated_at_utc: "2026-11-16T13:33:20Z"
task_id: P3-T02 / P4-T02 (verified component release)
status: component_release_built_online_download_needs_user_acceptance
repo_path: https://github.com/northwaterzuma/rustcatch (branch rustcatch/dev-v1; local clone C:/Users/admin/WorkBuddy/2026-11-16-01-42-58/rustcatch)
branch: rustcatch/dev-v1
commit: 96f48dcaf637a553af270c27bfb2626a3ca38e19
upstream_base: 605a0c74e50361afe77bf1721d7172636bd5c57e
worktree_status: clean at commit
changed_files:
  - crates/ipc/src/validation.rs
  - crates/engine/src/planner.rs
  - crates/engine/src/zip_preview.rs
  - crates/tools/src/streams.rs
  - crates/app/src/grabber.rs
  - crates/engine/tests/product_logic.rs
  - crates/tools/tests/media_logic.rs
  - crates/app/tests/scheduler_logic.rs
  - Cargo.lock
requirements: [REQ-02, REQ-03, REQ-06, REQ-07, REQ-08, REQ-11]
tests_run:
  - "GitHub Actions run 43856090950 / commit 56d638b: ALL 4 jobs SUCCESS (latest verified, includes CJK font fix)"
  - "GitHub Actions run 43848343635 / commit fc120a7: ALL 4 jobs SUCCESS"
  - "cargo test --workspace on windows-latest (msvc), ubuntu-latest, macos-latest: 54 passed, 0 failed on each"
  - "cargo build --release --workspace on all 3 targets: SUCCESS"
  - "cargo +stable check --workspace --all-targets local: PASS"
  - "Python offline contract suite: PASS (schema/protocol simulation only, NOT Rust product tests)"
tests_not_run:
  - "cargo test --workspace locally: BLOCKED — no C linker (dlltool CreateProcess fails in sandbox); runs on GitHub CI windows/msvc + ubuntu + macos instead"
  - "TEST-01A/B/C: needs_env (Windows 10/11 GUI VM + IDM baseline)"
  - "TEST-04C/05C: needs_env (real Edge/Chrome browser VM)"
  - "TEST-06A/B/C/D + 07A: needs_env (authorized YouTube samples)"
  - "TEST-11B/13A/B/14A/18A/19A: needs_env (installer VM, controlled FTP/TLS/AD servers, macOS/Linux VMs)"
evidence_paths:
  - evidence/CI-fc120a7/RESULTS.md
  - evidence/CI-3066a4e/RESULTS.md
  - evidence/CI-40167f3/RESULTS.md
  - evidence/RELEASE-v0.1.3-components/RESULTS.md
  - .github/workflows/ci.yml
  - evidence/P0/ ... evidence/P5-T04/ (prior-session artifacts, unverified claims)
  - crates/engine/tests/product_logic.rs
  - crates/tools/tests/media_logic.rs
  - crates/app/tests/scheduler_logic.rs
decisions:
  - "Prior session's 7 commits (P0-P5) are preserved, not overwritten. Remote history unrelated to upstream MDM; from-scratch rewrite (5213 LOC Rust, 43 files)."
  - "Prior HANDOFF claimed '26 tests passed'; corrected: those were Python protocol simulations. Only 4 Rust tests existed, one of which was broken."
  - "All compilation runs on GitHub Actions as required. Local machine has Rust 1.98/1.95 (windows-gnu) but no working C linker."
  - "Found and fixed real source corruption from prior file writes: literal CR/LF in byte literals, unescaped quotes, Rust-2024 reserved keyword 'gen'."
  - "Found and fixed a real CI test bug: DecimalU64 test passed bare JSON integer to a string-only deserializer."
  - "Added 31 genuine Rust tests (35 total) calling actual product functions for HTTP Range, planner fencing, checkpoint crash recovery, yt-dlp error classification, format selection, scheduler dedup."
blockers:
  - "Local cargo test cannot link (no gcc/dlltool); GitHub CI is authoritative."
  - "No Windows GUI VM / browser VM / authorized YouTube sample / code-signing credential → corresponding acceptance gates remain needs_env."
next_action: "v0.1.3-components release contains resolved_verified components and passed 60 Rust tests on three platforms. Next: user accepts Windows GUI run with https://youtu.be/l7sCL3geF0U; only then mark online YouTube download as verified; continue remaining P5 needs_env items."
```

## 最近完成（真实）

1. **读文档**：START_HERE.md、AGENTS.md、RUST_DOWNLOAD_MANAGER_SPEC.md（1291 行）、TASKS.md、SOURCE_LOCK.json、ACCEPTANCE.md 已读。
2. **工作区检查**：本地工作区原为空；GitHub 仓库 `northwaterzuma/rustcatch` 已有 7 个 P0–P5 提交，全部保留。上游基线 `605a0c7` 已单独克隆并保留为 `upstream/v0.5.2` ref。
3. **复现构建并修复真实编译失败**：GitHub CI 原始运行 (43842660189) 三平台全部编译失败，根因是 prior 会话写文件时丢失转义字符：
   - `crates/ipc/src/validation.rs`: 字节字面量含裸 CR/LF、测试字符串双引号
   - `crates/engine/src/planner.rs`: `gen` 在 Rust 2024 是保留关键字
   - `crates/engine/src/zip_preview.rs`: 反斜杠字符字面量未转义
   - `crates/tools/src/streams.rs` / `crates/app/src/grabber.rs`: `\"` 被吞导致字符串字面量破碎
   修复后 `cargo +stable check --workspace --all-targets` 本地通过。
4. **修复真实测试失败**：CI 运行 43844382676 显示 Windows/macOS/Ubuntu 均因 `test_decimal_u64_bounds` 失败（测试把裸整数传给只接受字符串的 DecimalU64 反序列化器）。已修正测试为带引号 JSON 字符串。
5. **新增真实 Rust 测试**：从 4 个增至 35 个，全部调用真实产品函数，而非 Python 重实现。

## 证据边界与未运行项

- Python `tests/run_offline_verification.py` 是协议/种子文件的模拟校验，不调用 Rust 产品代码；不能作为产品功能通过的证据。
- 本地无法链接（沙箱无 gcc；Rust 自带 dlltool 在此环境 CreateProcess 失败）；真实编译与测试全部交由 GitHub Actions。
- 所有 needs_env 门槛（GUI 真机、浏览器、授权在线 YouTube、FTP/TLS/AD 受控域、安装签名）按规格保留，不得写成通过。

## 接手者立即执行

1. 核对 `git status` 与上方 commit；查看 GitHub Actions run 43848343635（commit fc120a7）的三个 Rust 矩阵 job 结论，证据见 `evidence/CI-fc120a7/RESULTS.md`。
2. 若失败，读真实日志修根因；若通过，把 job ID 与通过时间写入证据目录并更新 TASKS.md。
3. 继续 P5 时坚持同一标准：真实产品函数 + 真实测试 + 真实证据，缺环境标 needs_env。


## 构建门槛：已通过（2026-11-16）

GitHub Actions run 43845781548（commit 40167f3）全部 4 个 job success：
- windows-latest (msvc) / ubuntu-latest / macos-latest 三个目标均完成 cargo check、cargo test、cargo build --release
- Rust 测试 **35 passed / 0 failed** 每个平台（ipc 4 + engine product_logic 20 + tools media_logic 8 + app scheduler_logic 3）
- 证据：`evidence/CI-40167f3/RESULTS.md`，含 job ID 与历史失败根因

这验证了"能编译、能测试、能出 release 二进制"，**不等于**产品功能验收通过。GUI 真机、浏览器接管、授权在线 YouTube、安装签名、FTPS/AD 受控域、跨平台桌面行为均保持 needs_env。


## P2 桥接实现 + 测试（2026-11-16）

- 发现并修复真实功能缺口：`NativeHostSession::handle_raw_frame` 原先只分发 capture.publish/context.put；已补全 `handoff.prepare/commit/status/abort`、`task.add/get/control` 到唯一 TaskCoordinator，使用最小权限 CallerScope（扩展无 DeleteFiles 权限），并把 profile_id 绑定到认证会话防跨 profile 冒用。
- 新增 10 个端到端 Rust 测试（crates/nmhost/tests/handoff_protocol.rs），GitHub CI 三平台全部通过。
- 真实测试总数 45 passed / 0 failed（见 evidence/CI-3066a4e/RESULTS.md）。
- 这仍非浏览器真机验收；TEST-04C/05C 保持 needs_env。

## 最新构建门槛（覆盖上方历史数字）

GitHub Actions run 43856090950（commit 56d638b）全部 4 个 job success，三平台 cargo check / test /
build --release 均完成。证据：GitHub Actions run 页面。上一个稳定基线为 run 43848343635（fc120a7），
单平台 54 passed / 0 failed，见 `evidence/CI-fc120a7/RESULTS.md`。上方出现的 35 / 45 为历史通过数。

## 中文乱码修复 + v0.1.0 重新发布（2026-11-16）

- 根因：egui 0.29 默认字体（ProggyClean/Hack）不含 CJK 字形，菜单/状态栏中文渲染成豆腐块/乱码。
- 修复：新增 `crates/app/src/fonts.rs`，用 `include_bytes!` 内嵌 Noto Sans SC（OFL-1.1）GB2312 常用字子集
  （`assets/fonts/NotoSansSC-subset.ttf`，2.1MB，静态 wght=400），注册为 Proportional/Monospace 首选字体，
  在 `main.rs` 的 eframe 启动回调里调用 `install_chinese_font`。许可证见 `assets/fonts/OFL.txt`，
  归属已写入 `THIRD_PARTY_NOTICES` 第 6 节。
- 发布：删除 v0.1.0 旧 zip 资产 → 将 tag 从 e0a3b37 强推到 56d638b → 重跑 release 工作流
  （run 43857210839 success，重复的 dispatch run 43857233125 已取消）。
- 新包：`rustcatch-win64-portable-unsigned-test.zip`，4.5MB，SHA-256 `684d3ce7…e11ff0`，
  含 4 个 exe + 扩展包。已下载解包验证 `rustcatch.exe` 中确实内嵌字体字节（偏移 2547696）。
- 仍需真机目视确认菜单中文显示正常（本机为离线 Windows 无 C linker，无法本地启动 GUI）。


## 仓库迁移与最终验证（2026-11-16）

- 按用户指令新建公开仓库 `northwaterzuma/wbhy4falshv1`：https://github.com/northwaterzuma/wbhy4falshv1
- 完整项目（含全部历史、文档、源码、证据、CI/Release 工作流）已推送到该仓库的 `main` 与 `rustcatch/dev-v1` 两个分支，均指向 `da2a7e0ed1c71f9ea0a4f0371a55723d146f45cf`。
- 新仓库 CI run 43859735381：4/4 jobs success（契约套件 + Windows/MSVC、Ubuntu、macOS 三平台 cargo check/test/build --release）。
- 源码侧最新测试实测：`cargo test --workspace` 三平台均 **54 passed / 0 failed**（rustcatch 仓库 run 43858104281，job 133267612430）。
- 保留原 `northwaterzuma/rustcatch` 仓库不删除；wbhy4falshv1 为本次要求的交付仓库。
- needs_env 门槛不变：GUI 真机、真实浏览器接管、授权在线 YouTube、安装签名、受控 FTPS/AD、macOS/Linux 桌面行为仍未验证，不得写成通过。

## GUI 菜单/添加地址无响应修复（2026-11-16）

用户反馈：顶部菜单点击无反应；地址栏填入 `https://youtu.be/l7sCL3geF0U` 后点击“添加地址 (Add URL)”无反应。

根因：

- `crates/app/src/app.rs` 原第 8 行的 `任务(T) 文件(F) 下载(D) 查看(V) 帮助(H)` 是静态 `ui.label`，不是 egui 菜单按钮；“选项 / 计划任务 / 开始队列 / 停止队列 / 站点抓取”同样只是静态 label。
- “添加地址”按钮原先只把 `status_message` 改成一行小字，没有打开 UI-02/UI-03 窗口，也没有调用 `TaskCoordinator::add_task`；用户操作没有可见结果。

修复（提交 `8b70ee9` + `490af44`）：

- `crates/app/src/app.rs`：把顶部占位文字改为五个真实 `ui.menu_button`，每个菜单项通过 `AppAction` 分发；把工具栏静态 label 改为带禁用状态真实按钮；任务表支持单击/Ctrl/Shift 多选、右键菜单和状态更新。
- `crates/app/src/ui.rs`：新增 `AppAction`、`UiDialog` 与 UI 状态字段；地址栏已有 URL 时，点击“添加地址”会直接调用 `prepare_add_url` 打开“下载信息”窗口；确认后调用唯一状态写入者 `TaskCoordinator::add_task`，YouTube 地址通过 `extract_youtube_identity` 绑定 `platform_media_id` 与 `MediaIntent`。
- “恢复 / 停止 / 开始队列 / 停止队列 / 移除记录”通过 `TaskCoordinator::control_task` 改任务状态，不再只改提示文字。
- 地址栏限制 280px 并加入提示文字，避免按钮在 1024 宽度下被挤出视野。
- 新增 `crates/app/tests/ui_actions.rs`：4 项真实 Rust 测试，覆盖 YouTube URL 解析、任务创建、空 URL 拒绝、菜单动作分发和“地址已有内容时一键进入下载信息窗”。

验证：

- 本地 `cargo +stable check --workspace --all-targets` 通过。
- 本机 `cargo test` 仍因缺少 `dlltool.exe` 无法链接测试二进制；真实测试放 GitHub Actions。
- `wbhy4falshv1/main` CI run **43864085628**：4/4 jobs success；Windows job **58 passed / 0 failed**，其中新增 UI 测试 **4 passed / 0 failed**。证据：`evidence/CI-43864085628/RESULTS.md`。
- 该结果证明编译、格式、Clippy、58 项自动化测试和契约套件通过；**不等于** GUI 真机点击验收通过。用户截图所指具体窗口仍需在新版二进制上真机确认，GUI 真机继续记为 `needs_env`。
- 文档提交 `d12ad26` 的 CI run 43865245516 同样 4/4 jobs success。
- 为便于直接验证修复版本，基于 `d12ad26` 新建预发布标签 `v0.1.1-ui-fix`；Release 工作流 run 43866171544 success。
- 新 Windows 便携包：`rustcatch-win64-portable-unsigned-test.zip`，SHA-256 `831df8497d4efaaf4d40c7e2246a38601be347c953ffd88185b624f9dbb5fd74`，地址：https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.1.1-ui-fix

## 下载执行链路与诊断日志（2026-11-16）

用户第二轮截图：任务已被创建并显示 `Running | 0 B`，但没有真实下载，也看不到信息/日志。

根因（已确认）：

- `TaskCoordinator::control_task(Resume/Retry)` 只把任务改成 `Running`，全工程没有任何 `Command::spawn` / `tokio::process` 调用；`apply_worker_event` 只有消费端，没有生产端。
- `crates/tools/src/proc.rs::build_ytdlp_command`、`components.rs::verify_ready_for_execution`、`ytdlp_errors.rs::classify_ytdlp_stderr` 都是纯函数，只被测试调用，生产代码没有接线。
- `COMPONENT_LOCK.json` 仍是 `unresolved_do_not_execute`，`component_set_id=null`、所有组件 `sha256=null`；按规格禁止执行未核验工具。

本轮修复：

- 新增 `crates/app/src/runner.rs`：后台线程接收 `StartRequest`，先执行组件闸门；若组件已核验，则调用 `build_ytdlp_command` 生成受控 argv，用 `Command` 启动 yt-dlp，独立消费 stdout/stderr，解析进度字节和错误分类，再发 `WorkerEvent`。
- `crates/app/src/model.rs` 增加 `worker_source_url`，保留原始 URL 供 worker 使用；快照和日志仍只显示脱敏 URL。
- `crates/app/src/task_coordinator.rs` 增加 `mark_task_failed`，worker 失败时按 `attempt_id` 写入 `Failed`、错误码和原因，避免旧 attempt 污染状态。
- `crates/app/src/ui.rs` / `app.rs`：新增任务日志窗口、工具栏“日志”、查看菜单“任务日志”、右键“日志”；下载信息窗显示实时状态、attempt、已接收字节、错误码和原因；状态栏显示最近一条日志；有运行任务时定时请求重绘以刷新进度。
- 当前组件锁未解析，因此新包的真实行为是：任务列表会显示 `Failed / ToolUnavailable`，日志明确写出 `COMPONENT_LOCK status is unresolved_do_not_execute` 和缺少已验证 yt-dlp/EJS/Deno/FFmpeg。**这仍是诊断包，不是可下载包**。
- 若要真正下载，下一步必须在 GitHub Actions 发布流程里解析并核验官方组件、写入 `COMPONENT_LOCK.json` 并随包分发，或由用户显式配置“用户提供的工具路径”；不能伪造 SHA-256 或直接调用系统 PATH 里的 yt-dlp。
- 本地 `cargo +stable check --workspace --all-targets` 通过。
- `wbhy4falshv1/main` CI run **43870407465**：4/4 jobs success；Windows job **60 passed / 0 failed**（新增 runner 测试 1 项、UI 测试 5 项）。证据：`evidence/CI-43870407465/RESULTS.md`。
- 诊断版预发布标签 `v0.1.2-diagnostics`（指向 `14412c9`）；Release workflow run **43871553149** success。Windows 便携包 SHA-256 `2ac4f7ec81ee742b937461c99e3318531d87ceb46a3f4c91bc4bafabaaec864e`，地址：https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.1.2-diagnostics

## 组件随包分发与正式发布（2026-11-16T13:33Z）

用户日志确认 `v0.1.2-diagnostics` 的唯一阻塞是 `COMPONENT_LOCK status is unresolved_do_not_execute`。本轮按“不伪造哈希、不调用系统 PATH”的规格约束，在 GitHub Actions 发布流程中解析并核验真实组件，而不是改仓库基线锁文件。

本轮改动：

- `.github/workflows/release.yml`：从 yt-dlp、Deno、BtbN FFmpeg 官方 release 下载资产；yt-dlp 用官方 `SHA2-256SUMS` 比对；所有组件用 `Get-FileHash -Algorithm SHA256` 计算包内真实哈希；生成 `resolved-COMPONENT_LOCK.json`；组件复制到 `dist/rustcatch-win64/components/`；用 resolved 锁替换包内 `COMPONENT_LOCK.json`。
- `crates/app/src/runner.rs`：运行时优先读取 exe 同目录 `COMPONENT_LOCK.json`；输出模板去掉扩展名，避免 yt-dlp 自动补扩展变成双重扩展。
- `crates/tools/src/proc.rs`：受控 argv 加入 `--js-runtimes deno:<locked deno path>`；`--proxy` 仅在本地 relay URL 非空时加入。
- `crates/tools/tests/streams_and_proc.rs`：断言 Deno 运行时参数确实进入受控 argv。

验证证据：

- `wbhy4falshv1/main` CI run **43873418303**：4/4 jobs success；Windows、Ubuntu、macOS 三平台均 **60 passed / 0 failed**。
- Release dry-run run **43875366720**：`workflow_dispatch` 在 `main` 上成功完成组件解析、哈希核验、打包和 artifact 上传；未发布 Release。
- 正式标签 `v0.1.3-components` 指向 `96f48dc`；Release workflow run **43876092254**：所有步骤 success，包括 `Publish to GitHub Release`。
- 发布资产 `rustcatch-win64-portable-unsigned-test.zip`：大小 203,283,038 bytes；GitHub digest 与本地复算 SHA-256 均为 `a5b5e29e2534fdf168b666a3ef2d6f72f7ed2354e2a82fe528dd911af983f6fa`。
- 包内 `COMPONENT_LOCK.json` 实测 `status = resolved_verified`，组件集 `ytdlp-2026.10.26-deno-v2.9.8-ffmpeg-n9.0`；包内 yt-dlp、Deno、FFmpeg、ffprobe 实测 SHA-256 与锁文件逐项一致。
- 完整证据：`evidence/RELEASE-v0.1.3-components/RESULTS.md`。
- Release 地址：https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.1.3-components

行为边界：

- `ToolUnavailable / unresolved_do_not_execute` 的发布包输入问题已经解决。
- 仍需用户在 Windows 真机解压运行、输入 `https://youtu.be/l7sCL3geF0U` 并观察日志，才能确认在线 YouTube 下载真正完成；在此之前 TEST-06 系列仍为 needs_env，不能写成通过。

## 下载可用性修复（2026-11-16T14:10Z）

用户用 `v0.1.3-components` 真机下载成功，但报告三个问题。用用户指定目录 `C:\00github rust\rustcatch-win64-portable-unsigned-test` 的真实文件 + 包内 ffprobe 验证根因：

- "没声音"：用户打开的是 `youtube_l7sCL3geF0U.f399.mp4`（yt-dlp 纯视频分片，只有 av1 视频）；真正的 `youtube_l7sCL3geF0U.webm` 含 av1 视频 + opus 音频，1920x1080 / 493.6 秒，是有声音的合并成品。分片残留是因为 `--keep-video` 没有在 Rust 验证后清理。
- "下载到程序根目录"：`output_template` 空目录时返回裸文件名，worker cwd 即 exe 目录。
- "已完成/未完成看不到东西"：中心列表从未按 `selected_category` 过滤，分类只改高亮。

本轮修复（`49fb35c`）：

- `runner.rs::finalize_output`：成功后用包内 ffprobe 校验成品音轨，删除 `<stem>.f<digits>.*` 分片，日志输出成品绝对路径、音轨有无、清理数量。
- `runner.rs::resolve_output_dir` + `ui.rs::default_download_directory`：默认下载到 exe 同目录 `Downloads/`，UI-03 预填该路径，用户可改。
- `ui.rs::task_matches_category` + `app.rs`：按状态/类型/队列过滤任务列表，侧栏显示各分类实时计数，空分类给出提示。
- 新增 5 项真实 Rust 测试（3 runner + 2 ui）。

验证与发布：

- 主 CI run **43881259247**：4/4 jobs success；Windows、Ubuntu、macOS 各 **65 passed / 0 failed**。
- 标签 `v0.1.4-ui-understandability` 指向 `49fb35c`；Release workflow run **43882920447** success，资产已挂 Release。发布资产 SHA-256 `1925e68c33ca961fe7d80400be3ef92c459bd028293ab5791861e92d4d7102cf`，地址：https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.1.4-ui-understandability
- 证据：`evidence/RELEASE-v0.1.4-ui-understandability/RESULTS.md`。

边界：v0.1.4 的 GUI 最终效果仍需用户下载新包真机确认；分片删除只删除本次任务输出目录下匹配 `<stem>.f<digits>.*` 的文件，不碰其他文件。

## 微博短链访客校验跳转修复（2026-11-16T14:43Z）

用户输入 `http://t.cn/AXTh2EWk` 报 `Unsupported URL` 并被误分类为 `NetworkError`。用打包 yt-dlp 实测：短链经 `video.weibo.com/show?fid=...` 跳到 `passport.weibo.com/visitor/visitor?...&url=<编码真实地址>`，yt-dlp 把网关页当目标用 generic 提取器失败；直接喂还原后的 `https://weibo.com/tv/show/1034:5364596685602859` 则 `[WeiboVideo]` 成功解析出带音频的 mp4。

本轮修复（`d4de8b4`）：

- `tools::video::extract_weibo_visitor_target`：纯函数解析 `Following redirect to <url>`，从 visitor 网关 `url=` 参数还原真实地址，并校验目标 host 必须是 weibo.com 或其子域（防恶意域跳转）。
- `runner::handle_request`：抽出 `run_once` 保留 stdout 行；首次失败后扫描重定向行，还原出不同地址则用同一受控 argv 构造器重试一次，日志写明还原过程。
- 新增 2 项 Rust 单测（真实日志行还原 + 非目标/恶意目标忽略）。

验证与发布：

- 主 CI run **43886518075**：4/4 jobs success；Windows、Ubuntu、macOS 各 **67 passed / 0 failed**。
- 标签 `v0.1.5-weibo-redirect` 指向 `d4de8b4`；Release workflow run **43888160976** success，资产 SHA-256 `865385b99b368ca80cfc03f941955a2d9612afa105f28404c6329e6706bd32ca`，地址：https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.1.5-weibo-redirect
- 证据：`evidence/RELEASE-v0.1.5-weibo-redirect/RESULTS.md`。

边界：本次只解决"访客校验网关跳转"这一已确认失败模式；其它微博反爬/登录墙场景不在范围，v0.1.5 真机端到端下载仍需用户确认。

## v0.2 Phase 0：仓库建立、零告警基线与 CI 实测（2026-12-17）

- 工作目录：`c:\g2027work\rustcatch`，分支：`rustcatch/v0.2-chief-upgrade`（基于 `cd02a9d`，已验证与附件源码内容 0 差异）。
- 本轮改动：清理 `crates/app/src/lib.rs`、`crates/mcp/src/{lib,main}.rs` 共 2 处编译告警，落盘通盘规划 [docs/DEVELOPMENT_PLAN_V02.md](docs/DEVELOPMENT_PLAN_V02.md)。
- CI 实测（Run `49941786320`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **67 passed / 0 failed**，0 warnings。
- 本地实测 CI Windows 产物：`rustcatch.exe` 7.485 MB（1.2s 启动存活，WorkingSet 110.48 MB）；`rustcatch-cli.exe` 0.454 MB（实测 `doctor/list/add/register-host` 中位耗时 6.35–7.56 ms，确认仍为假 Stub）。
- 完整 Phase 0 交接文档：[docs/handoff/HANDOFF_PHASE_0.md](docs/handoff/HANDOFF_PHASE_0.md)。
- 下一动作：交回规划评审后启动 Phase 1（原子持久化 + Job Object 进程树真取消 + 组件缓存 + 独立网站对话日志目录）。

## v0.2 Phase 1：数据安全与稳定底座（2026-12-17）

- 提交：`103b003b515681eec0989c8b9f0af375817d8482`（分支 `rustcatch/v0.2-chief-upgrade`）。
- 本轮改动：新建 `site_log.rs`（独立网站对话日志目录 + `LogRedactor` 强制脱敏 + 14 天/200 MiB 自动清理）、`store.rs`（纯 Rust 原子 JSON+WAL 持久化 + 崩溃状态协调）、`process_tree.rs`（Windows Job Object / Unix PGID 进程树真取消）、`components.rs`（64 KiB 流式 SHA-256 + 元数据缓存），并重构 `runner.rs` 为有界并发池且全链路接线 `ui.rs`/`app.rs`/`main.rs`。
- CI 实测（Run `49944362732`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **74 passed / 0 failed**（较 Phase 0 新增 7 项回归测试全过），0 warnings。
- 本地实测 CI Windows 产物：`rustcatch.exe` 8.085 MB，带 `RUSTCATCH_DATA_DIR`/`RUSTCATCH_LOG_DIR` 启动 1500ms 存活（WorkingSet 110.45 MB），自动创建 `logs/retention.json` 与 `logs/daemon/daemon-2026-12-17.jsonl`。
- 完整 Phase 1 交接文档：[docs/handoff/HANDOFF_PHASE_1.md](docs/handoff/HANDOFF_PHASE_1.md)。
- 下一动作：交回规划评审后启动 Phase 2（原生 HTTP 多段 Range 下载引擎接线与双引擎路由）。

## v0.2 Phase 2：原生 HTTP 多段引擎接线与双引擎路由（2026-12-17）

- 提交：`8081022fa6c8d13402486958b3cc335a27f150bd`（分支 `rustcatch/v0.2-chief-upgrade`）。
- 本轮改动：为 `mdm-engine` 引入 `reqwest 0.12` (`native-tls`)；新增 `crates/engine/src/transfer.rs` 实现原生多段 HTTP Range 下载、手动重定向跨域剥离凭据、206/200/416 校验、动态尾切分、断点续传、全局限速、`Rename` 防覆盖与 HTTP 对话日志回调；为 `yt-dlp` 增加 `--progress-template` 结构化进度解析；在 `runner.rs` 实现 `native_http`/`ytdlp` 自动路由与双引擎接入。
- CI 实测（Run `49946383856`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **83 passed / 0 failed**（较 Phase 1 新增 9 项端到端与路由测试全过），0 warnings。
- 本地实测 CI Windows 产物：`rustcatch.exe` 10.029 MB（1500ms 存活，WorkingSet 112.46 MB），自动创建 `logs/retention.json` 与 `logs/daemon/daemon-2026-12-17.jsonl`。
- 完整 Phase 2 交接文档：[docs/handoff/HANDOFF_PHASE_2.md](docs/handoff/HANDOFF_PHASE_2.md)。
- 下一动作：交回规划评审后启动 Phase 3（单核本机 IPC + 全操作 CLI + 独立 `agent.md`）。

## v0.2 Phase 3：单核本机 IPC、全操作 CLI、独立 `agent.md` 与 Windows 实测闭环（2026-12-17）

- 提交：`52cd3e1a8c948df82416176114f98c442cffe7c3`（Phase 3 主实现）与 `c3d5b4d40a5006a468c230e4aca51556a23ef1fe`（Windows `CreateProcessW` 句柄继承修复，分支 `rustcatch/v0.2-chief-upgrade`）。
- 本轮改动：新增 `control_ipc.rs`（256 位令牌本地环回 IPC）与 `ipc_dispatch.rs`（`--headless` 守护进程 + GUI 请求排空）；基于 `clap 4.5` 完成 1:1 全操作 CLI（`task`/`media`/`batch`/`queue`/`config`/`limit`/`network`/`ui`/`logs`/`doctor`/`daemon` + 标准退出码 `0/2/3/4/5/10`）；创建独立 [agent.md](agent.md) 并接入 CI 打包与单测防漂移校验；定位并修复 CLI 自动拉起守护进程时在 Windows 管道捕获下阻塞的句柄继承缺陷。
- CI 实测（Run `49951046307`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **87 passed / 0 failed**（31 个测试二进制，0 warnings）。
- 本地实测 CI Windows 产物：`rustcatch.exe` 10.631 MB、`rustcatch-cli.exe` 1.219 MB、`agent.md` 已随包产出；`run_phase3_exe_e2e.py` 8 项实测全过（`doctor` 自动拉起 431.74 ms，`task add --wait` 189.38 ms 且 SHA-256 一致，`logs tail` 零泄密 `TOPSECRET_P3`，`daemon stop` 清理 endpoint，停服 `--no-autostart` 返回退出码 3）。
- 完整 Phase 3 交接文档：[docs/handoff/HANDOFF_PHASE_3.md](docs/handoff/HANDOFF_PHASE_3.md)。
- 下一动作：按既定计划启动 Phase 4（`egui` 自绘排版、高性能虚拟滚动表格、IDM 浅色 Design Tokens、可编辑选项页与事件驱动重绘）。

## v0.2 Phase 4：egui 自绘排版、虚拟滚动表格、事件驱动重绘与内存优化（2026-12-17）

- 提交：`769ff1f4303e650dc1938fadb98d2259fedab4eb`（Phase 4 主实现）与 `6f1d71943983086ce65a60227daa5c2a8e942b43`（按需加载系统 CJK 字体将空闲内存从 169.14 MB 压回 111.78 MB，分支 `rustcatch/v0.2-chief-upgrade`）。
- 本轮改动：改造 `fonts.rs`（保留原生等宽数字第 0 位防抖动 + `RUSTCATCH_SYSTEM_CJK_FONT=1` 按需回退）；新增 `theme.rs`（IDM 浅色 Design Tokens 与物理像素对齐 `snap_px`）；新增 `table_view.rs`（`egui::Painter`+`Galley`+`ScrollArea::show_rows` 虚拟滚动表格、单遍 O(N) 分类计数、UI-04 速度折线画布、空状态引导）；在 `runner.rs`/`ui.rs`/`app.rs`/`main.rs` 接入 Worker 事件驱动重绘、搜索框、快捷键、双击打开、可编辑持久化的 `Options` 表单并按 D6 隐藏 `SiteGrabber` 占位入口；新增 `crates/app/tests/phase4_ui_perf.rs`（4 项测试）。
- CI 实测（Run `49955265275`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **91 passed / 0 failed**（32 个测试二进制，0 warnings）。
- 本地实测 CI Windows 产物（`phase-4-lean`）：`rustcatch.exe` 10.806 MB、`rustcatch-cli.exe` 1.218 MB；GUI 启动 1.5s 存活、`WorkingSet64` 从优化前 `169.14 MB` 回落至 **`111.78 MB`**、IPC `doctor`/`daemon stop` 零强杀退出 (`CLEAN_EXIT_CODE=0`)；复跑 `run_phase4_exe_e2e.py` 8 项全过（`doctor` `80.68 ms`，`task add --wait` `66.83 ms`）。
- 完整 Phase 4 交接文档：[docs/handoff/HANDOFF_PHASE_4.md](docs/handoff/HANDOFF_PHASE_4.md)。
- 下一动作：交回规划模型进行双视角终审并向用户呈现最终四项汇报。

## v0.2.0 正式合并与 Release 发布（2026-12-17）

- 分支与标签：`rustcatch/v0.2-chief-upgrade` 已快进合并至 `main`（`b01e207f8671284416a8e18801001b054d4c6d7f`），已发布正式版标签 [`v0.2.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.2.0)。
- 本轮封板改动：增加 `Options` 勾选框 + `config get/set use_system_cjk_font` + 运行时字体热切换（默认关，`~112 MB`）；加固 `.github/workflows/release.yml` 为固定版本媒体组件（`yt-dlp 2026.12.12`、`deno v2.9.9`、`ffmpeg n9.1`）强制官方 SHA-256 校验与打包后 `doctor --verify-components` 冒烟门禁。
- CI 与 Release 实测：`main` Run `49976554438` 4/4 `success`（Win/Ubuntu/macOS 均 91/91 通过、0 warnings）；Release Run `49977591265` 成功生成 212.8 MB 便携包，本机解压实测 `doctor --verify-components` 返回 `resolved_verified`、`use_system_cjk_font` 往返正常、GUI 1.5s 存活内存 `112.02 MB` 且 `CLEAN_EXIT_CODE=0`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V020_RELEASE.md](docs/handoff/HANDOFF_V020_RELEASE.md)。
- 下一动作：按既定 v0.3 优先级推进：Phase A（Windows 系统托盘常驻与开机自启）-> Phase B（浏览器扩展 + `nmhost` 真实嗅探联调）-> Phase C（`Options` 扩展名分类规则与代理一键测通）。

## v0.3 Phase A：Windows 系统托盘常驻、关闭到托盘与开机自启（2026-12-17）

- 提交：`b96eb76`（托盘+自启+`--start-minimized`+CLI `ui show/hide`）、`121656d`（后台 Reactor + HWND 直控唤醒）、`3eb4215`（隐藏态优雅退出码 `0`），分支 `rustcatch/v0.3-roadmap`。
- 本轮改动：新增零外部依赖 `autostart.rs`（`HKCU\...\Run\RustCatch`）与 `tray.rs`（Win32 `Shell_NotifyIconW` 托盘图标、右键菜单、`TaskbarCreated` 重建及线程窗口显隐控制）；在 `main.rs` 引入 `SharedDesktopApp` + 零轮询 `rustcatch-reactor` 线程，解决主窗口 `SW_HIDE` 后 `eframe::update` 暂停造成的 IPC 与托盘点击冻结；扩展 `PersistedState`/`Options`/`agent.md`/CLI（`ui show`/`ui hide`/`config launch_at_startup`）并新增 4 项测试。
- CI 实测（Run `49981348077`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **95 passed / 0 failed**（33 个测试二进制，0 warnings）。
- Windows `.exe` 真机实测：`rustcatch.exe --start-minimized` 启动存活（`112.75 MB`，`tray_active=true`），完成 8 步 `ui show` / `ui hide` / 隐藏态 `ui status` / 隐藏态 `daemon stop` 全部秒返并 **`CLEAN_EXIT_CODE=0`**（`ENDPOINT_CLEANED_UP=True`），`run_v03a_exe_e2e.py` 8/8 零回归。
- 完整 v0.3 Phase A 交接文档：[docs/handoff/HANDOFF_V03_PHASE_A.md](docs/handoff/HANDOFF_V03_PHASE_A.md)。
- 下一动作：交回规划并启动 **v0.3 Phase B**（浏览器扩展 + `rustcatch-nmhost.exe` 真实 Chrome/Edge 嗅探联调）。

## v0.3 Phase B：浏览器扩展与 Native Messaging Core 桥接联调（2026-12-17）

- 提交：`66ec0af`（`nmhost -> Core IPC` 转发 + Chrome/Edge `register-host --install/--uninstall` + MV3 嗅探扩展）、`43a0528`（桥接集成测试改用 `task.show`）、`b88b9fb`（对齐 MV3 `hello` WebCrypto HMAC 至 `rustcatch-hello-v1:...` 冒号格式），分支 `rustcatch/v0.3-roadmap`。
- 本轮改动：为 `NativeHostSession` 增加 `set_core_forward_dirs()` 与 `handoff.commit`/`task.add` 向 Core IPC `ControlIpcClient` 的真实任务转发及 `com.rustcatch.bridge.json` 动态白名单加载；在 `autostart.rs` 与 CLI `register-host` 补齐 Chrome/Edge `HKCU` 注册表安装/卸载；完善 `extension/{background,popup,video}.js` 4 阶段 WebCrypto 握手、`webRequest` 嗅探与两阶段下载接管；新增 `crates/nmhost/tests/v03_phase_b_bridge.rs`（2 项测试）。
- CI 实测（Run `49985878294`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **97 passed / 0 failed**（34 个测试二进制，0 warnings）。
- Windows `.exe` 真机联调：`run_v03b_nmhost_e2e.py` 7/7 全过——`register-host --manifest-out` 成功、`rustcatch-nmhost.exe` 完成 4 阶段 stdio 握手、`handoff.commit` 实测 `forwarded_to_core=True`（`core_task_id=task-1`，44.0 ms）并由原生 HTTP 引擎落盘下载且 `sha256_match=True`、`logs tail` 零凭据泄漏；`node --check` 与 WebCrypto/Python HMAC 对拍字节级一致（真实浏览器交互界面点击加载仍标 `[未验证]`）。
- 完整 v0.3 Phase B 交接文档：[docs/handoff/HANDOFF_V03_PHASE_B.md](docs/handoff/HANDOFF_V03_PHASE_B.md)。
- 下一动作：按既定计划启动 **v0.3 Phase C**（可编辑扩展名分类规则 + `runner` 代理路由与一键连通性测试）。

## v0.3 Phase C：Options 扩展名分类规则、真实代理路由与一键测通（2026-12-17）

- 提交：`9f49c4c`（可编辑分类规则 + `engine`/`runner` 代理接线 + `Options` 规则/测通界面 + `network test` CLI/IPC）、`b66e8ca`（日志脱敏断言与 `LogRedactor` 对齐）、`45cde3d`（修复 `network test --timeout-ms` 与全局 IPC 超时同名冲突），分支 `rustcatch/v0.3-roadmap`。
- 本轮改动：在 `transfer.rs` 严格区分 `system`/`direct`（`.no_proxy()`）/`manual`（显式 `Proxy::all`，失败绝不静默直连）并新增脱敏 `test_network_connectivity()`；在 `runner.rs` 接线 `StartRequest` 代理参数到原生 HTTP 与 `yt-dlp` 并提供非阻塞测通任务；在 `model.rs`/`store.rs` 持久化 5 大类可编辑扩展名规则；在 `Options` 界面增加“测试代理连通性”与 5 类扩展名编辑框；同步 CLI `network test`、`config category_rules.*` 与 [agent.md](agent.md)，并新增 4 项测试。
- CI 实测（Run `49989513346`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **101 passed / 0 failed**（35 个测试二进制，0 warnings）。
- Windows `.exe` 真机实测：`run_v03c_exe_e2e.py` 7/7 全过——自定义 `iso` 规则自动归类 `压缩包 (Compressed)`、`network test --mode direct` 实测 204 (`1 ms`)、死代理 `--mode manual` 严格返回退出码 `10` 且响应掩码为 `http://***:***@...`、CLI 与日志零泄漏 `SecretPass123`；`rustcatch.exe --start-minimized` 空闲内存 **`112.46 MB`**、`CLEAN_EXIT_CODE=0`。
- 完整 v0.3 Phase C 交接文档：[docs/handoff/HANDOFF_V03_PHASE_C.md](docs/handoff/HANDOFF_V03_PHASE_C.md)。
- 下一动作：v0.3 A/B/C 三阶段均已交付验收，待用户决定是否合并 `rustcatch/v0.3-roadmap` 至 `main` 并发布 `v0.3.0`。

## v0.3.0 正式合并与 Release 发布（2026-12-17）

- 分支与标签：`rustcatch/v0.3-roadmap` 已快进合并至 `main`（`c0c28a85628eff979ad203d239cac75f80953773`），并已发布正式版 [`v0.3.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.3.0)。
- CI 与 Release 实测：`main` Run `49991878448` 4/4 `success`（Win/macOS/Ubuntu 均 **101 passed / 0 failed**，0 warnings）；Release Run `49993120779` 成功发布 `rustcatch-win64-portable.zip`（`213,032,891 B`，SHA-256 `f752b268...37ba5e7`）。
- 本机解包实测：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`），`doctor --verify-components` 校验通过，`category_rules.compressed` 与 `network test --mode direct` 正常，`rustcatch.exe --start-minimized` 空闲内存 **`112.16 MB`**、`CLEAN_EXIT_CODE=0`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V030_RELEASE.md](docs/handoff/HANDOFF_V030_RELEASE.md)。
- 下一动作：新建分支 `rustcatch/p5-full-parity` 按既定优先级推进 **P5-T03 → P5-T02 → P5-T01 → P5-T04**。

## P5-T03：远程 ZIP/ZIP64 Range 预览、单文件提取与完成后动作（2026-12-17）

- 提交：`0a4464d`（远程 ZIP/ZIP64 预览提取 + 完成后动作 UI/CLI/IPC + 测试）、`971cb0c`（`HEAD Accept-Ranges: none` 前置熔断），分支 `rustcatch/p5-full-parity`。
- 本轮改动：在 `zip_preview.rs` 补全 ZIP64 EOCD/Locator、HEAD/200 防整包下载熔断及单文件 Range 提取（`flate2` Deflate + `crc32fast` CRC-32 + 原子重命名）；在 `scheduler.rs`/`store.rs`/`ui.rs`/`app.rs` 接入完成后动作持久化和顶栏可取消 `>=30s` 关机倒计时；新增 `zip preview/extract`、`completion get/set/cancel-shutdown` 与 4 项端到端测试。
- CI 实测（Run `49995496605`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **105 passed / 0 failed**（36 个测试二进制，0 warnings）。
- Windows `.exe` 真机实测：`run_p5_t03_exe_e2e.py` 6/6 全过——`532,889 B` 归档仅拉 `65,557 B` 预览目录，提取 `docs/readme.txt` 后服务端累计仅发送 `131,478 B` 且 `sha256_match=True`；`rustcatch.exe --start-minimized` 内存 **`115.36 MB`**、`ui open-dialog zip` 正常、`CLEAN_EXIT_CODE=0`。
- 完整 P5-T03 交接文档：[docs/handoff/HANDOFF_P5_T03.md](docs/handoff/HANDOFF_P5_T03.md)。
- 下一动作：交回规划并启动 **P5-T02**（站点抓取 Site Grabber 四步向导与引擎 + 周期同步）。

## P5-T02：静态 HTML 站点抓取四步向导与周期同步（2026-12-17）

- 提交：`2ec0c6f`（`site_grabber.rs` BFS 静态爬站引擎 + `sync_runner.rs` 周期同步执行器 + 四步向导/同步 UI + CLI/IPC/持久化 + 端到端测试），分支 `rustcatch/p5-full-parity`。
- 本轮改动：实现阻断 `169.254.*`/`file://` 的静态 HTML 站点抓取器（支持深度/页数/总字节/扩展名限流及离线相对路径改写）；实现 `HEAD` 强校验比对、暂存防损、`.prev.bak` / `.conflict.bak` 冲突保全及 404 不删本地的周期同步引擎；替换 `SiteGrabber` 占位为四步向导，扩展 `QueueScheduler`、CLI `grabber`/`sync` 与 [agent.md](agent.md) 并新增 2 项集成测试。
- CI 实测（Run `50032790050`）：4/4 jobs `success`，Windows/Ubuntu/macOS 三平台均 **107 passed / 0 failed**（37 个测试二进制，0 warnings）。
- Windows `.exe` 真机实测：`run_p5_t02_exe_e2e.py` 5/5 全过——`grabber run --depth 1` 抓 2 页存 3 文件并重写离线相对路径；`sync` 5 阶段（初下 -> 未变跳过 -> `.prev.bak` 更新 -> `.conflict.bak` 保全本地 -> 404 保全本地）全过；`rustcatch.exe --start-minimized` 空闲内存 **`112.29 MB`**、`ui open-dialog grabber` 正常、`CLEAN_EXIT_CODE=0`。
- 完整 P5-T02 交接文档：[docs/handoff/HANDOFF_P5_T02.md](docs/handoff/HANDOFF_P5_T02.md)。
- 下一动作：交回规划并启动 **P5-T01**（FTP/FTPS 协议接入与高级认证）。

## P5-T01：FTP/FTPS 协议引擎与 HTTP Basic / SHA-256 Digest 认证（2026-12-17）

- 提交：`a54881d`（FTP/FTPS 真实传输引擎 + Basic/SHA-256 Digest + CLI/UI/IPC 接入与 8 项集成测试）、`c13dda8`（FTP 首块立即上报进度并加稳 REST 续传用例），分支 `rustcatch/p5-full-parity`。
- 本轮改动：在 `ftp.rs` 实现被动 `EPSV`/`PASV`、隐式 `:990` 与显式 `AUTH TLS + PBSZ 0 + PROT P`（拒降明文）、`FEAT`/`SIZE`/`MDTM` + `REST` 续传（`MDTM` 变更重置 `.part`）、`PASS REDACTED` 脱敏与限速落盘；在 `auth.rs`/`transfer.rs` 实现 HTTP Basic 与 RFC 7616 `SHA-256` Digest、跨站重定向剥离凭据与纯 SSPI 拒绝；在 CLI/UI/IPC 接入 `NativeFtp`、`--engine ftp`、显式拒绝 `sftp://`（退出码 `2`）并更新 [agent.md](agent.md)。
- CI 实测（Run `50037752847`）：`Contract Suite`、`Rust Build & Test (ubuntu-latest)` 与 `Rust Build & Test (windows-latest)` 均 `success`——Win/Ubuntu 均为 **115 passed / 0 failed**（38 个测试二进制，0 warnings）；`macos-latest` (`154251763944`) 归档时仍在排队（`[未验证]`）。
- Windows `.exe` 真机实测：`run_p5_t01_exe_e2e.py` 4/4 全过——FTP `task-1`（`PASS REDACTED`、零明文泄密）与 HTTP SHA-256 Digest `task-2` 均 `Completed` 且 SHA-256 一致；`sftp://` 返回退出码 `2`；`rustcatch.exe --start-minimized` 空闲内存 **`112.45 MB`**、`CLEAN_EXIT_CODE=0`。
- 完整 P5-T01 交接文档：[docs/handoff/HANDOFF_P5_T01.md](docs/handoff/HANDOFF_P5_T01.md)。
- 下一动作：推进 **P5-T04**（macOS / Linux 桌面能力适配层、NMH/自启注册及全量项目完工评审）。

## P5-T04：macOS / Linux 桌面能力适配层与全项目完工评审（2026-12-17）

- 提交：`34bc446`（macOS LaunchAgent / Linux XDG 自启 + Chrome/Edge/Chromium/Firefox 跨平台 NMH 注册 + `doctor.platform` + `PLATFORM_MATRIX.md` + `PROJECT_COMPLETION_REVIEW.md` + 5 项新测试），分支 `rustcatch/p5-full-parity`。
- 本轮改动：在 `autostart.rs` 补全 macOS `LaunchAgent` plist、Linux XDG `.desktop` 与全平台四浏览器 NMH 路径解析及 `detect_platform_capabilities()`（非 Windows 如实声明 `tray_supported=false`）；在 `cli/src/lib.rs`/`ipc_dispatch.rs`/`ui.rs` 接通跨平台 `register-host`（含 Firefox `allowed_extensions`）与 `doctor.platform`；新建 [docs/PLATFORM_MATRIX.md](docs/PLATFORM_MATRIX.md)、[docs/PROJECT_COMPLETION_REVIEW.md](docs/PROJECT_COMPLETION_REVIEW.md) 与 `p5_t04_cross_platform.rs`。
- CI 实测（Run `50040630306`）：`Contract Suite`、`Rust Build & Test (ubuntu-latest)` 与 `Rust Build & Test (windows-latest)` 均 `success`——Win/Ubuntu 均为 **120 passed / 0 failed**（39 个测试二进制，0 warnings）；`macos-latest` (`154261644763`) 归档时仍在队列排队（`[未验证]`）。
- Windows `.exe` 真机实测：`run_p5_t04_exe_e2e.py` 3/3 全过——`register-host --browser firefox --manifest-out` 正常、`doctor.platform` 诊断准确、`rustcatch.exe --start-minimized` 空闲内存 **`112.15 MB`**、`CLEAN_EXIT_CODE=0`。
- 完整 P5-T04 交接文档：[docs/handoff/HANDOFF_P5_T04.md](docs/handoff/HANDOFF_P5_T04.md)。
- 下一动作：由规划模型复核 `P5-T01..T04` 全量交付状态并向用户汇报，确认是否将 `rustcatch/p5-full-parity` 合并至 `main` 发布。

## v0.4.0 正式合并与 Release 发布（2026-12-17）

- 分支与标签：`rustcatch/p5-full-parity` 已快进合并至 `main`（`23035ad`），并已发布正式版标签 [`v0.4.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.4.0)。
- CI 与 Release 实测：`main` Run `50043494301` 4/4 `success`——**Ubuntu (`154271524697`)、macOS arm64 (`154271524735`)、Windows (`154271524717`) 三平台均 120 passed across 39 binaries, 0 failed, 0 warnings**；Release Run `50043502710` 成功生成 `rustcatch-win64-portable.zip`（**213,584,329 B** / `203.69 MB`，SHA-256 `8fe802aadc6c29a20636bd1978a9f370e304d72e780efb68de0100ff1c299d8c`）。
- 本机解包实测（`verify_v040_release.py`）：`COMPONENT_LOCK.json` 为 `resolved_verified`（`ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`），`doctor --verify-components` 返回 `os=windows` / `tray_supported=true`，`register-host --browser firefox` 与 `sftp://` 拒绝/`ftp` 路由正常，`rustcatch.exe --start-minimized` 空闲内存 **`114.62 MB`**、`CLEAN_EXIT_CODE=0`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V040_RELEASE.md](docs/handoff/HANDOFF_V040_RELEASE.md)。

## v0.4.1 热修复发布：YouTube 403 分类、代理透传与 Cookies 支持（2026-12-17）

- 提交与标签：`bec1833` 已发布正式版 [`v0.4.1`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.4.1)（Release Run `50048588717` `success`，`rustcatch-win64-portable.zip` 大小 `213,587,845 B`，SHA-256 `ad72bf3703035f8c8df688ac7c4ae2ea6dbc85a8c099f2ae58d96fedfef01b11`）；CI Run `50048579741` 中契约套件与 Ubuntu/Windows 均 `success`（`macos-latest` 当时取消）。
- 实测：修正 `IpBlocked` 错误分类、`yt-dlp` `--proxy ""` (`direct`) / `system` 环境变量代理透传与可选 `ytdlp_cookies_file`；真机验证 `https://www.youtube.com/shorts/zEYbS2DuGQ4?feature=share` 成功落盘 `youtube_zEYbS2DuGQ4.webm`（`6,180,044 B`）。

## v0.5.0 发布：IDM 风格视频浮动下载条、自动弹窗、剪贴板监听与浏览器集成向导（2026-12-18）

- 提交与标签：`d0d2c33` 已发布正式版 [`v0.5.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.0)（Release Run `50273851738` `success`，`rustcatch-win64-portable.zip` 大小 **213,651,042 B** / `203.75 MB`，SHA-256 `915dd5f74508e2344006b008a5052dc5f19dbdb1043b4f0fca0cd4830e66bf72`）。
- 本轮改动：重构 `extension/video.js` 视口 `<video>` 浮动下载条（`↓ 用 RustCatch 下载`）；新增 `ui.prompt_download` IPC / `ui prompt-download` CLI、Win32 前置唤醒（`SetWindowPos` Topmost 脉冲）与可配置“跳过下载框直接后台开始”；新增 `clipboard.rs` 剪贴板可下载 URL 监听（默认开启）；`nmhost` 支持 Core 未运行时自动拉起 `rustcatch.exe`；新增工具栏 `浏览器集成` 按钮与 `UiDialog::BrowserIntegration` 三步配对向导。
- CI 与本机解包实测：`main` Run `50273844333` 4/4 `success`（Contract Suite 25/25；Windows/Ubuntu/macOS 三平台均 **127 passed across 40 binaries, max_failed=0, warns=0**）；本机解包执行 `verify_v050_release.py` 全过（`COMPONENT_LOCK=resolved_verified`、`ui prompt-download` 弹出 `DownloadInfo` 且 `hidden_to_tray=False`、`ui open-dialog browser` 正常、GUI `WorkingSet_MB=120.68`、`CLEAN_EXIT_CODE=0`）。
- 完整发布交接文档：[docs/handoff/HANDOFF_V050_RELEASE.md](docs/handoff/HANDOFF_V050_RELEASE.md)。

## v0.5.1 – v0.5.2 修复与发布：去黑窗、B站 UTF-8 下载、微博/B站浮动条及退出清理（2026-12-18）

- 提交与标签：
  - [`v0.5.1`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.1)（`ad60637`，Release Run `50276600067` `success`，`213,656,150 B`，SHA-256 `0c4af839...29a02`；CI `50276590998` Win/Ubuntu 均 **129/40 passed, 0 warns**）。
  - [`v0.5.2`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.2)（`5505b11`，**推荐最新正式版**，Release Run `50279470825` `success`，`rustcatch-win64-portable.zip` 大小 **213,653,301 B** / `203.76 MB`，SHA-256 `af0aad1a3195c84f3f7915a4da8bd1c178f897d35c25e34b28f4a3c95835e277`）。
- 根因与改动：在 `main.rs` 启用 Release `windows_subsystem = "windows"` 并在 `runner.rs`/`ui.rs` 注入 `CREATE_NO_WINDOW` 消除控制台与 `tsf_oime.cpp` 日志窗口；新增 `looks_like_concatenated_url` 拼串拦截、提交后自动清空地址栏与 `×` 按钮，补全媒体页 `.mp4`/`视频 (Video)` 识别；在 `proc.rs`/`runner.rs` 为 `yt-dlp` 强制注入 `PYTHONUTF8=1`/`PYTHONIOENCODING=utf-8:replace` 并改用字节安全 `read_lossy_lines` 修复中文 Windows 下 B 站 `Errno 22 Invalid argument`；在 `extension/video.js`/`background.js` 穿透开放 Shadow DOM、支持 `<bwp-video>` 与微博 `opacity: 0` 海报容器及微博/B站规范视频页路由；在 `app.rs` 可见态退出分支置空 `ipc_server` 修复端点残留竞态。
- CI 与本机解包实测：`main` Run `50279464504` 中 Contract Suite（`25/25`）、`windows-latest`（`155081858429`）与 `ubuntu-latest`（`155081858390`）均 `success` 且 **129 passed across 40 binaries, max_failed=0, warns=0**（`macos-latest` 归档时仍排队）；`verify_v052_release.py` 实测 `PE_SUBSYSTEM rustcatch.exe=2`、`WorkingSet_MB=114.16`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`，并实机完成 `https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0` 下载（`BV1cckXzrEo9.mp4`，`198,141,164 B`，`ffprobe` 验证 `av1 1920x1080 + aac`）。
- 完整发布交接文档：[docs/handoff/HANDOFF_V052_RELEASE.md](docs/handoff/HANDOFF_V052_RELEASE.md)。

## v0.5.3 发布：修复 Windows 含空格路径「打开所在文件夹」跳回文档目录、多音轨碎片与扩展名遗漏（2026-12-18）

- 提交与标签：`a4a2e71`（含 `c6c721a` Native Host 剥离 `\\?\` 前缀）已发布正式版 [`v0.5.3`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.3)（Release Run `50285739870` `success`，`rustcatch-win64-portable.zip` 大小 **213,662,775 B** / `203.76 MB`，SHA-256 `207ba448a8b1aef87e5e8958a5794c097367883cf55c7bb3e6e72f9dddbe970e`）。
- 根因与改动：在 `autostart.rs` 新增 `normalize_windows_shell_path` 与 `format_windows_explorer_select_arg`，`ui.rs::spawn_os_open_path` 与 `cli::open_or_reveal_artifact` 改用 Windows `raw_arg` 传入 `/select,"<path>"` 解决路径含空格时 `explorer.exe` 回退打开「文档」目录的缺陷；`runner.rs::output_template` 补全 `.%(ext)s` 避免微博等单流视频落盘无后缀文件，`is_fragment` 支持 `f251-7`/`f251-drc` 多音轨碎片清理，`finalize_output` 保留无后缀大文件兜底查找。
- CI 与本机解包实测：`main` Run `50285732162` 中 Contract Suite（`25/25`）、`windows-latest`（`155103135024`）与 `ubuntu-latest`（`155103135155`）均 `success` 且 **131 passed across 40 binaries, max_failed=0, warns=0**（`macos-latest` 归档检查时 `in_progress`）；`verify_v053_release.py` 实测 `PE_SUBSYSTEM rustcatch.exe=2`、`register-host` 清单无 `\\?\`、`doctor --verify-components` 正常、`ui prompt-download` 正常、GUI `WorkingSet_MB=115.24`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V053_RELEASE.md](docs/handoff/HANDOFF_V053_RELEASE.md)。

## v0.6.0 发布：网页浮动条 & 下载信息窗 IDM 风格视频分辨率选择（2026-12-18）

- 提交与标签：`6f8651e` 已发布正式版 [`v0.6.0`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.0)（Release Run `50288629348`, Job `155112840140`, 5m7s `success`，`rustcatch-win64-portable.zip` 大小 **213,719,502 B** / `203.82 MB`，SHA-256 `c81784bdb98ba4582aea9e93ed6d40e6013880122a11a0aef2d1cf489ac12fb0`）。
- 本轮改动：在 `proc.rs`/`runner.rs` 新增受控 `yt-dlp --dump-single-json` 清晰度探测（5 分钟 TTL 缓存）、`parse_ytdlp_formats_json` 按分辨率/高帧率分组与 `format_expr` 对 `max_height`/`selected_format_ids`/`AudioOnly` 的真实路由；在 `ui.rs`/`app.rs` 为 `DownloadInfo` 增加非阻塞后台探测与 `画质 / 分辨率` 下拉框；在 `ipc_dispatch.rs`/`cli/src/lib.rs`/`agent.md` 接入非阻塞 `media.formats` 与 `--max-height`/`--format-id`/`--audio-only`；在 `nmhost` 与 `extension/{background,video}.js` 将浮动条升级为 `↓ 用 RustCatch 下载 ▾` IDM 式分辨率下拉菜单（秒开预设并原地升级为站点真实清晰度）。
- CI 与本机解包实测：`main` Run `50288621789` 4/4 `success`——契约套件（`25/25`）与 **Windows (`155112928085`)、Ubuntu (`155112928064`)、macOS arm64 (`155112928189`) 三平台均 134 passed across 40 binaries, max_failed=0, warns=0**；`verify_v060_release.py` 实测 `PE_SUBSYSTEM=2`、`ui prompt-download --max-height 720` 正常、`WorkingSet_MB=114.31`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`、`media formats` 首次 `2906 ms` 返 5 档格式/二次 `19 ms` 命中缓存，`task add --max-height 480 --wait` 实测落盘 `69,122,407 B` 并经 `ffprobe` 校验确为 **`av1 852x480 + aac`**。
- 完整发布交接文档：[docs/handoff/HANDOFF_V060_RELEASE.md](docs/handoff/HANDOFF_V060_RELEASE.md)。

## v0.6.1 发布：全端定制应用图标、托盘图标与浏览器扩展图标集成（2026-12-18）

- 提交与标签：`912610b` 已发布正式版 [`v0.6.1`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.1)（Release Run `50290595685`, Job `155119492241`, 4m31s `success`，`rustcatch-win64-portable.zip` 大小 **213,960,926 B** / `204.05 MB`，SHA-256 `b132cba18fbd5bc48e1b75166714b4017fe6f9f70d9f4a45a5ced12bc55b225e`）。
- 本轮改动：从 `video_downloader_icons_v3 (1).zip` 提取 `app.ico`/`app.icns`/`icon-256.png`/`icon-64.png` 至 `assets/icons/` 与 16/32/48/128px PNG 至 `extension/icons/`；新增零依赖 `crates/app/build.rs` 在 `windows + msvc` 调用 Windows SDK `rc.exe` 嵌入 `1 ICON app.ico` 到 `rustcatch.exe`；`main.rs` 使用 `eframe::icon_data::from_png_bytes` 设置窗口图标；`tray.rs` 优先 `LoadIconW(h_instance, 1)` 加载自定义托盘图标；`extension/manifest.json` 接入 `icons` 与 `action.default_icon`；在 `v05_idm_floating_and_clipboard.rs` 新增图标与清单校验测试。
- CI 与本机解包实测：`main` Run `50290590746` **4/4 `success`**——契约套件（`25/25`）与 **Windows (`155119575869`)、Ubuntu (`155119575813`)、macOS arm64 (`155119575872`) 三平台均 135 passed across 40 binaries, max_failed=0, warns=0**；`verify_v061_release.py` 实测 `PE_SUBSYSTEM=2`、`RSRC_SIZE=124160`、`RSRC_TYPES=[3, 14]`（`RT_ICON` + `RT_GROUP_ICON` 已内嵌）、扩展图标完整、GUI `WorkingSet_MB=113.75`、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V061_RELEASE.md](docs/handoff/HANDOFF_V061_RELEASE.md)。

## v0.6.2 发布：MV3 跨站流嗅探权限、HLS/DASH 择优及端到端 Referer 透传（2026-12-18）

- 提交与标签：`a72255d` 已发布正式版 [`v0.6.2`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.2)（Release Run `50296885046` `success`，`rustcatch-win64-portable.zip` 大小 **213,972,433 B** / `204.06 MB`，SHA-256 `273f8a262f3328ec6b6458b1c90baa87b9321ff9cf5e4abae6bad11b50d39df2`）。
- 根因与改动：将 `extension/manifest.json` 的 `optional_host_permissions` 提升为 `host_permissions` 激活全站 `webRequest` 嗅探；在 `extension/background.js`/`video.js` 捕获请求真实 `Referer`、过滤 `.ts`/`.m4s`/`video/mp2t` 分片、实现 `pickBestSniffedMedia` 优选 `.m3u8`/`.mpd` 与标题命名；全链路在 `proc.rs`/`model.rs`/`runner.rs`/`ui.rs`/`ipc_dispatch.rs`/`nmhost`/`cli` 与 [agent.md](agent.md) 接入 `--referer` 与带查询串 `.m3u8`/`.mpd` 路由；修正 `http_transfer_e2e.rs` 中 `MockHttpServer` 重置计数 epoch 隔离竞态。
- CI 与本机解包实测：`main` Run `50296878125` **4/4 `success`**——契约套件（`25/25`）与 **Windows (`155140832779`)、Ubuntu (`155140832747`)、macOS arm64 (`155140832700`) 三平台均 137 passed across 40 binaries, max_failed=0, warns=0**；`verify_v062_release.py` 实测 `PE_SUBSYSTEM=2`、`RSRC_TYPES=[3, 14]`、`EXTENSION_MANIFEST=OK`、`WorkingSet_MB=112.52`、`CLEAN_EXIT_CODE=0`，且在本地 `Referer` 门控 HTTP 服务器实测中不带 `--referer` 复现 `AuthRequired` (`HTTP 403`)，携带 `--referer` 成功 `Completed` 并校验 SHA-256 一致（`131,072 B`）。
- 完整发布交接文档：[docs/handoff/HANDOFF_V062_RELEASE.md](docs/handoff/HANDOFF_V062_RELEASE.md)。

## v0.6.3 发布：微博信息流直链/详情页识别与访客门 AuthRequired 分类修复（2026-12-18）

- 提交与标签：`2205809` 已发布正式版 [`v0.6.3`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.3)（Release Run `50299296737` `success`，`rustcatch-win64-portable.zip` 大小 **213,973,112 B** / `204.06 MB`，SHA-256 `9ce540e5059f2752df0a237b34a038ce8f7c8c65b77a4158ba3c605e6e4b730c`）。
- 根因与改动：在 `extension/video.js` 从 `closest(...)` 移除内层 `.wbpv-video-wrap` 使之爬升到帖子卡片并补充 `<source[src]>`、微博帖子 `postPageUrl` 与 `userHint` 琥珀色提示；在 `extension/background.js` 优先当前 `<video>` 直链 `msg.srcUrl`，新增 `isFeedOrHomeLandingPage` 阻止将 `weibo.com/` 首页盲投给 `yt-dlp`；在 `crates/tools/src/ytdlp_errors.rs` 将 `passport.weibo.com/visitor` 归类为不可重试 `AuthRequired` 提示先播放或配置 cookies，在 `video.rs` 禁止重定向恢复回退到微博根路径。
- CI 与本机解包实测：`main` Run `50299289150` **4/4 `success`**——契约套件（`25/25`）与 **Windows (`155149044842`)、Ubuntu (`155149044946`)、macOS arm64 (`155149044857`) 三平台均 138 passed across 40 binaries, max_failed=0, warns=0**；`verify_v063_release.py` 实测 `PE_SUBSYSTEM=2`、`RSRC_TYPES=[3, 14]`、`EXTENSION_V063_FIXES=OK`、`WorkingSet_MB=114.09`、`CLEAN_EXIT_CODE=0` 及本地 `Referer` 403/200 E2E 全过。
- 完整发布交接文档：[docs/handoff/HANDOFF_V063_RELEASE.md](docs/handoff/HANDOFF_V063_RELEASE.md)。

## v0.6.4 发布：永久锁定扩展 ID + 启动自动注册桥接、`设置(S)` 菜单与微博悬浮条适配（2026-12-18）

- 提交与标签：`c53b304` 已发布正式版 [`v0.6.4`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.4)（Release Run `50302230792` `success`，`rustcatch-win64-portable.zip` 大小 **213,972,919 B** / `204.06 MB`，SHA-256 `1b04bae6a20714284461512c291cc295ce69e8eccd4fd0cf206bf704b61c6b04`）。
- 根因与改动：在 `extension/manifest.json` 嵌入 RSA-2048 公钥 `"key"` 将 32 位扩展 ID 永久锁定为 `dhijcoaeibjnahlopghmegilfdcebbef`；全链路在 `autostart.rs`、`nmhost`、`cli`、`ui.rs`、`main.rs` 接入该固定 ID 与启动自动写入清单及 `HKCU` 注册表（无需手动复制粘贴 ID）；在 `app.rs` 顶栏新增 **`设置(S)`** 菜单并在 `Options` 整合“默认保存目录 + 打开目录”与“浏览器集成状态 + 重新自动注册 + 向导入口”；在 `extension/video.js` 扩展微博视频容器选择器（`.wbpv-poster`、`[class*="VideoBox"]`/`[class*="FeedVideo"]` 等）、降低尺寸下限至 `120x90`、增加悬停追踪与微博顶部 `64px` 导航栏避让。
- CI 与本机解包实测：`main` Run `50302216753` **4/4 `success`**——契约套件（`25/25`）与 **Windows (`155158896014`)、Ubuntu (`155158895684`)、macOS arm64 (`155158895652`) 三平台均 140 passed across 40 binaries, max_failed=0, warns=0**；`verify_v064_release.py` 实测 `PE_SUBSYSTEM=2`、`RSRC_TYPES=[3, 14]`、从包内 `manifest.json` `"key"` 推导 ID 与默认 CLI 均精确等于 `dhijcoaeibjnahlopghmegilfdcebbef`、`WorkingSet_MB=115.78`、`CLEAN_EXIT_CODE=0`、`Referer` 403/200 E2E 全过。
- 完整发布交接文档：[docs/handoff/HANDOFF_V064_RELEASE.md](docs/handoff/HANDOFF_V064_RELEASE.md)。

## v0.6.5 发布：HLS SourceSpec 协议修复、`240p` 广告分片过滤与 `yt-dlp` Chrome TLS 回退（2026-12-19）

- 提交与标签：`0d1644a` 已发布正式版 [`v0.6.5`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.6.5)（Release Run `50494766856` `success`，`rustcatch-win64-portable.zip` 大小 **213,980,649 B** / `204.07 MB`，SHA-256 `5c0c0ee57935673aa6c27a01a0368cde8f1f508168492683b7e27ac8fd8bd016`）。
- 根因与改动：在 `protocol.rs` 为 `SourceSpec::Hls`/`Dash`/`CapturedFile` 的 `candidate_id` 增加 `#[serde(default)]` 并在 `extension/background.js` 发送精确 schema；加固 `filenameFromTitle`（防 `..` 与超 240B），过滤 `144/180/240p_h264_*` 广告分片与 `<512 KiB` 小视频并按优先级返回候选列表，`popup.js` 显示体积与透传 `referer`，`video.js` 不再把非桥接错误误报为“未注册插件”；在 `proc.rs`/`runner.rs` 接入 `--legacy-server-connect`、`--http-chunk-size 10M` 及遇 SSL EOF/403 自动切换 `--impersonate chrome` 单并发重试，在 `ytdlp_errors.rs` 补全 TLS EOF 中文诊断提示。
- CI 与本机解包实测：`main` Run `50494762038` **4/4 `success`**（`windows-latest` 首跑因既有 `http_transfer_e2e` 耗时断言抖动失败，重跑后全绿）——契约套件（`25/25`）与 **Windows (`155807108603`)、Ubuntu (`155807110189`)、macOS arm64 (`155807142520`) 三平台均 143 passed across 40 binaries, max_failed=0, warns=0**；`verify_v065_release.py` 实测 `PE_SUBSYSTEM=2`、`RSRC_TYPES=[3, 14]`、`EXTENSION_V065_OK`、`YTDLP_IMPERSONATE_OK version=2026.12.12`、`Referer` 403/200 E2E 全过、`WorkingSet_MB=113.04`、`CLEAN_EXIT_CODE=0`。
- 完整发布交接文档：[docs/handoff/HANDOFF_V065_RELEASE.md](docs/handoff/HANDOFF_V065_RELEASE.md)。






