# v0.3 Phase C 交接文档：Options 扩展名分类规则、真实代理路由与一键测通

```yaml
phase: "v0.3 Phase C"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T06:22:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/v0.3-roadmap"
commits:
  - "9f49c4c215d1159e3053c71f6becbc381634328d" # Editable category extension rules + engine proxy wiring + network test CLI/GUI/IPC
  - "b66e8ca0a9779238e87f1555f3e91aa86d0f48c3" # Align daemon log redaction assertion with LogRedactor userinfo stripping
  - "45cde3dcb9ffba7eeffc70dbaa64253321fd4cbb" # Ensure network test IPC timeout exceeds probe timeout
ci_run_id: 49989513346
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49989513346"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/v03-phase-c"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/engine/src/transfer.rs` | 为 `TransferConfig` 新增 `network_mode` 与 `effective_proxy_url()`；改造 `build_http_client()` 严格区隔 `direct`（`.no_proxy()`）、`manual`（显式 `reqwest::Proxy::all` 且绝不叠加 `.no_proxy()`、失败绝不静默直连）与 `system`；新增 `redact_proxy_url()`、`NetworkTestResult` 与异步 `test_network_connectivity()`（对错误信息也剥离/掩码代理密码） | 修复此前下载引擎未实际接入配置网络模式的缺口，并构建脱敏、零静默回退的真实 HTTP/代理探针 |
| `crates/app/src/model.rs`, `store.rs` | 新增 `EDITABLE_CATEGORIES`、`default_category_rules()`、`normalize_extension_list()`、`normalize_category_rules()`、`resolve_category_rule_alias()`、`infer_category_with_rules()`；`PersistedState` 新增 `category_rules` 持久化字段 | 让 5 大类文件扩展名规则支持跨 GUI/CLI/重启持久化动态匹配 |
| `crates/app/src/runner.rs` | 为 `StartRequest` 增加 `network_mode` / `proxy_url`，同步传给原生 HTTP 引擎与 `yt-dlp`（`manual` 模式传入 `--proxy`）；`WorkerHandle` 持有 `tokio_rt` 并提供 `run_network_test_blocking()` 与非阻塞 `spawn_network_test()`（完成即回调唤醒 GUI 重绘） | 打通 Worker 全链路真实代理路由与非阻塞连通性探测 |
| `crates/app/src/{ui,app}.rs` | `Options` 窗口新增“测通目标地址”+“测试代理连通性”按钮（测试中禁用、结果实时着色且绝不阻塞主线程）及可折叠 5 大类逗号分隔扩展名规则输入框与“恢复默认规则”按钮；`prepare_add_url` / `confirm_pending_download` 接入自定义分类规则推断 | 完成 IDM 风格桌面选项页交互与规则持久化 |
| `crates/app/src/ipc_dispatch.rs`, `crates/cli/src/lib.rs`, `agent.md` | 新增 IPC `network.test` 与 CLI `rustcatch-cli network test [--url] [--mode] [--proxy] [--timeout-ms]`；`config get/set` 新增 `category_rules`、`category_rules.<video\|music\|compressed\|programs\|documents>` 及 `default` 重置；`effective_network_test_ipc_timeout_ms()` 保证 CLI IPC 等待窗口大于探针超时；同步更新 [agent.md](../../agent.md) | 保证 AI/脚本 CLI 1:1 覆写配置与代理探针并使 `agent.md` 契约测试零漂移 |
| `crates/app/tests/v03_phase_c_rules_and_proxy.rs` (新建), `phase1_foundation.rs`, `phase2_routing.rs` | 新增 3 项集成测试（自定义扩展名分类与重启恢复、直连 204 成功与死代理 `manual` 模式失败不回退且零密码泄漏、Options 非阻塞代理测通流程）；同步 `StartRequest` 字段并在 `crates/cli/src/lib.rs` 新增超时边界单测 | 固化代理绝不静默直连、零凭据泄漏与分类规则回归护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. 真机 `.exe` 实测捕获的真实缺陷与修复 `[已验证]`

1. **`rustcatch-cli network test --timeout-ms 1500` 与全局 `--timeout-ms` 冲突导致 CLI 先于后端超时 (`os error 10060`)**：
   - 在初次实测 `rustcatch-cli.exe` 时，对死代理执行 `network test --mode manual --proxy http://user:SecretPass123@127.0.0.1:<dead_port> --timeout-ms 1500`，守护日志显示后端在第 `1514 ms` 正常结束并记录 `network_test` 失败，但 CLI 返回了退出码 `2` (`os error 10060`)。
   - 根因：`Cli::timeout_ms`（全局 IPC 超时，默认 `5000 ms`）与 `NetworkSubcmd::Test::timeout_ms`（HTTP 探针超时）同名 `--timeout-ms`，`--timeout-ms 1500` 同时将 IPC 等待窗口压成 `1500 ms`，先于 `1514 ms` 探针超时触发。
   - 修复（`45cde3d`）：在 `crates/cli/src/lib.rs` 新增 `effective_network_test_ipc_timeout_ms(cli_timeout_ms, probe_timeout_ms)`，强制 IPC 等待上限至少为 `probe_timeout_ms.clamp(100, 15_000) + 3000` 并补充单测。复测 `run_v03c_exe_e2e.py` 后，死代理正确返回退出码 `10` 与脱敏 JSON。

---

## 3. 前后实测证据对比

### 3.1 编译、离线套件与三平台 CI 测试 `[已验证]`

| 检查项 | v0.3 Phase B 基线 | v0.3 Phase C 终版实测 (`45cde3d`, Run `49989513346`) | 证据来源 |
|---|---:|---:|---|
| 本机 `cargo check --workspace --all-targets` | PASS（0 warnings） | **PASS（0 warnings）** | 本机命令输出 |
| 本机 `python tests/run_offline_verification.py` | 25/25 PASSED | **25/25 PASSED** | CI Job `154089485978` |
| CI `Contract Schema & Offline Protocol Suite` | success | **success**（5s） | Job `154089485978` |
| CI `Rust Build & Test (windows-latest)` | 97 passed; 0 failed | **101 passed; 0 failed**（35 binaries，0 warnings） | Job `154089543951` |
| CI `Rust Build & Test (macos-latest)` | 97 passed; 0 failed | **101 passed; 0 failed**（35 binaries，0 warnings） | Job `154089543878` |
| CI `Rust Build & Test (ubuntu-latest)` | 97 passed; 0 failed | **101 passed; 0 failed**（35 binaries，0 warnings） | Job `154089544087` |

### 3.2 Windows Release `.exe` 真机规则、代理测通与 GUI 内存实测 `[已验证]`

- **产物尺寸**（Run `49989513346` 产物）：
  - `rustcatch.exe` **11,717,120 B**（11.174 MB）
  - `rustcatch-cli.exe` **1,344,512 B**（1.282 MB）
  - `rustcatch-nmhost.exe` **1,187,840 B**（1.133 MB）
  - `rustcatch-mcp.exe` **735,232 B**
  - `rustcatch-labserver.exe` **125,440 B**
- **`run_v03c_exe_e2e.py` 7/7 真机实测输出**：
  1. `config set category_rules.compressed "zip,rar,7z,iso"` -> 返回 `["zip","rar","7z","iso"]`。
  2. `task add http://127.0.0.1:<port>/distro.iso --queued` -> `category == "压缩包 (Compressed)"`。
  3. `network test --mode direct --url http://127.0.0.1:<ok_port>/probe` -> 退出码 `0`，**`ok=True, status=204, ms=1`**。
  4. `network test --mode manual --proxy http://user:SecretPass123@127.0.0.1:<dead_port> --timeout-ms 1500` -> 退出码 **`10`**，**`ok=False`**（绝不静默直连），**`secret_leaked=False`**，CLI `details.redacted_proxy` 为 **`http://***:***@127.0.0.1:<port>/`**，且守护日志 `network_test` 经 `LogRedactor` 剥离全部 userinfo，零泄漏 `SecretPass123`。
  5. 无头 `daemon stop` -> `{"stopping":true}` 并清理控制端点。
  6. `rustcatch.exe --start-minimized` 1.8s 存活探针 -> **`WorkingSet_MB=112.46`**（与 v0.2.0 112.02 MB / Phase A 112.75 MB 基本持平）、`tray_active=true`、`hidden_to_tray=true`。
  7. GUI 优雅退服 `daemon stop` -> **`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`**。

---

## 4. 状态判定与后续建议

- `[已验证]`：`config set category_rules.*` / `task add` 分类规则映射与重启持久化、`network test` `direct` 204 成功与死代理 `manual` 失败不回退直连且零密码泄漏（CLI + `nm` 守护日志双路径）、`Options` 非阻塞异步测通与草稿应用、三平台 101 项 Rust 测试与 25 项离线契约测试、Windows Release `.exe` 空闲内存 `112.46 MB` 与零强杀退出。
- `[未验证]`：用户手工打开桌面 `Options` 弹窗用鼠标修改 5 组规则文本并点击“测试代理连通性”连接外部真实商业/自建代理（如 Clash/V2Ray 7890/1080 端口与 `https://www.gstatic.com/generate_204`）的图形点击体感；以及 Phase B 的 Chrome/Edge 真机界面加载点击测试。
- **下一步**：v0.3 既定 A -> B -> C 三个核心阶段已全部开发、CI 三平台验证并经真机 Windows `.exe` 闭环实测完成，可交由用户确认是否将 `rustcatch/v0.3-roadmap` 合并至 `main` 并发布 `v0.3.0`。
