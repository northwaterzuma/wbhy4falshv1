# P5-T04 交接文档：macOS / Linux 桌面能力适配层与全项目完工评审

```yaml
phase: "P5-T04"
status: "completed_and_verified_win_linux"
updated_at_utc: "2026-12-17T11:29:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/p5-full-parity"
commits:
  - "34bc446" # macOS/Linux desktop adapters, cross-platform NMH/autostart, and platform matrix
ci_run_id: 50040630306
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/50040630306"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/p5-t04"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/autostart.rs` | 保留 Windows `HKCU` API，新增 `TargetOs`、macOS `LaunchAgent` plist 生成/读写/清理（含 XML 转义）、Linux XDG `.desktop` 生成/读写/清理、统一 `apply_os_autostart()`/`is_os_autostart_enabled()`、全平台 `native_host_manifest_paths()`（覆盖 Chrome/Edge/Chromium/Firefox）以及 `detect_platform_capabilities()`（如实声明非 Windows `tray_supported=false`） | 补齐 macOS 与 Linux 自启和浏览器宿主发现路径，不伪造未实现托盘 |
| `crates/app/src/{ui,ipc_dispatch}.rs` | `Options` 保存与 `config set launch_at_startup` 改为调用跨平台 `apply_os_autostart()`；`doctor` 响应新增 `platform` 平台能力诊断对象 | 让全平台 UI/CLI 启动项与 `doctor` 能力报告一致且真实可测 |
| `crates/cli/src/lib.rs`, `agent.md` | 新增 Firefox 清单生成 `generate_firefox_native_host_manifest()`（`allowed_extensions`）；`register-host --browser` 扩展支持 `all|chrome|edge|chromium|firefox` 并在 macOS/Linux 按原生目录安装/卸载清单文件；同步更新 [agent.md](../../agent.md) | 实现四浏览器跨平台 Native Messaging 注册与文档 1:1 对齐 |
| `crates/app/tests/p5_t04_cross_platform.rs` (新建), `crates/cli/tests/cli_and_agent_doc.rs` | 新增 4 项跨平台适配器测试（macOS plist 转义与往返、Linux XDG `.desktop` 往返、macOS/Linux 多浏览器 NMH 路径、`doctor.platform` 真值与护栏）及 1 项 Firefox 清单/参数测试 | 确保三平台文件格式、路径、脱敏与文档契约回归受保护 |
| `docs/PLATFORM_MATRIX.md` (新建), `docs/PROJECT_COMPLETION_REVIEW.md` (新建) | 输出按证据分级的跨平台能力矩阵与 P0–P5 全项目完工评审报告（严格标明 `needs_env` / `[未验证]`） | 收口交付文档并客观披露外部硬件/域控依赖边界 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. CI 与真实 `.exe` 实测结果 `[已验证]`

### 2.1 CI 构建测试（Run `50040630306`, `34bc446`）
- `Contract Schema & Offline Protocol Suite` (`154261562854`): `success`（25/25 离线套件全过）
- `Rust Build & Test (ubuntu-latest)` (`154261644703`): `success` — **120 passed across 39 binaries, 0 failed, 0 warnings**
- `Rust Build & Test (windows-latest)` (`154261644672`): `success` — **120 passed across 39 binaries, 0 failed, 0 warnings**
- `Rust Build & Test (macos-latest)` (`154261644763`): **归档时刻仍在 GitHub Actions macOS 队列 `queued`**（`[未验证]`，待 runner 调度完成后可再复核）

### 2.2 真实 Windows Release `.exe` E2E（`run_p5_t04_exe_e2e.py` 3/3 全过）
- **产物尺寸**：`rustcatch.exe` **13,236,224 B**、`rustcatch-cli.exe` **1,486,848 B**、`rustcatch-nmhost.exe` **1,188,352 B**、`rustcatch-mcp.exe` **734,720 B**、`rustcatch-labserver.exe` **125,440 B**。
- **实测输出**：
  1. `register-host --browser firefox --extension-id rustcatch@example.org --manifest-out ...` 成功写出合规 `allowed_extensions` 清单并准确报告 `os="windows"`。
  2. `doctor --json` 返回真实 `platform` 能力对象（`os=windows`, `autostart_backend=windows_hkcu_run`, `tray_backend=win32_shell_notify_icon`, `tray_supported=true`, `credential_redaction=true`）。
  3. `rustcatch.exe --start-minimized` 空闲内存 **`WorkingSet_MB=112.15`**，`daemon stop` 返回 **`CLEAN_EXIT_CODE=0`**、`ENDPOINT_CLEANED_UP=True`。

---

## 3. 状态判定与后续建议

- `[已验证]`：macOS LaunchAgent plist / Linux XDG `.desktop` / 全平台四浏览器 NMH 路径与 Firefox 清单生成、`doctor.platform` 真实诊断输出、Windows 与 Linux **120 项** 测试（0 失败 / 0 警告）及 Windows `.exe` E2E（`112.15 MB`）。
- `[未验证]` / `needs_env`：1) `macos-latest` CI 任务 `154261644763`（归档时仍在队列排队）；2) macOS / Linux 物理桌面 GUI、HiDPI 与浏览器真机联调（以及桌面托盘目前有意保留 `tray_supported=false`）；3) AD 域控 SSPI、公网正式 FTPS 与签名安装包。
- **下一动作**：向用户呈交 **P5-T01 + P5-T04** 完整交付结论，待用户确认是否将 `rustcatch/p5-full-parity` 合并至 `main` 并发布新版本 Tag（如 `v0.4.0`）。
