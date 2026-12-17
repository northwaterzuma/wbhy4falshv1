# P5-T03 交接文档：远程 ZIP/ZIP64 Range 预览、挑文件下载与完成后动作

```yaml
phase: "P5-T03"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T07:03:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/p5-full-parity"
commits:
  - "0a4464d469c59fd250a0850f8c2e133908d11dea" # Remote ZIP/ZIP64 Range preview, selective extraction, completion actions, UI/IPC/CLI/tests
  - "971cb0c1c4a5f93fbf87cd7e7964019a2a55bb36" # Reject Accept-Ranges: none during HEAD probe before issuing Range GET
ci_run_id: 49995496605
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/49995496605"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/p5-t03"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `Cargo.toml`, `crates/engine/Cargo.toml`, `crates/app/Cargo.toml` | 启用已在 `Cargo.lock` 锁定的纯 Rust `flate2` (`rust_backend`) 与 `crc32fast`（zero C deps） | 支撑远端 ZIP `Deflate` 单文件字节解压与强制 CRC-32 核验 |
| `crates/engine/src/transfer.rs` | 将 `build_http_client()` 设为 `pub(crate)` | 让远程 ZIP 探针复用统一直连/手动代理策略与零回退约束 |
| `crates/engine/src/zip_preview.rs` | 修复 `SIG_EOCD`/`SIG_ZIP64_*`/`SIG_CD_HEADER`/`SIG_LOCAL_HEADER` 魔数；补齐 ZIP64 EOCD/Locator 与 Extra `0x0001` 解析；新增 `fetch_remote_zip_preview()`（HEAD `Accept-Ranges: none` 前置熔断 + 200 OK 拒绝 + 仅拉尾目录 Range）与 `extract_remote_zip_entry()`（单文件局部头 Range 拉取、`DeflateDecoder::take(size+1)` 防炸弹、CRC-32 + 原子重命名落盘） | 无需下载整包即可预览压缩包目录并按需挑取单个文件 |
| `crates/app/src/{scheduler,store,runner}.rs` | `CompletionActionConfig` 持久化入 `PersistedState`；新增 `ShutdownCountdownState::tick_second()` 与受 `RUSTCATCH_DISABLE_SYSTEM_SHUTDOWN` 保护的 `trigger_os_shutdown_if_allowed()`；`WorkerHandle` 新增阻塞/异步 `zip_preview` 与 `zip_extract` 调用 | 打通异步不卡 UI 的 ZIP 操作与持久化的队列完成后动作 |
| `crates/app/src/{ui,app}.rs` | 新增 `UiDialog::ZipPreview`（目录与单文件下载按钮）、顶栏可中断关机倒计时红字提醒与“立即取消关机”按钮、`Options`“下载完成后动作”设置区、`WorkerEvent::Completed` 完成后自动开目录/触发 `>=30s` 关机倒计时 | 在 `egui` 桌面端完整交付远程 ZIP 浏览器与完成后动作 |
| `crates/app/src/ipc_dispatch.rs`, `crates/cli/src/lib.rs`, `agent.md` | 新增 `zip preview` / `zip extract`（带 `effective_remote_probe_ipc_timeout_ms` 超时保护）与 `completion get` / `completion set` / `completion cancel-shutdown` CLI/IPC 及 `ui open-dialog zip`，同步更新 [agent.md](../../agent.md) | 保持全操作 AI/CLI 1:1 控制与文档零漂移 |
| `crates/app/tests/p5_t03_zip_and_completion.rs` (新建) | 新增 4 项集成测试：512 KiB 兄弟条目零整包下载实测与 CRC-32/SHA-256 校验、不支持 Range / `../` 穿越 / 分卷 / >200x 炸弹拦截、ZIP64 EOCD+Locator 解析、完成后配置持久化与可取消 `>=30s` 关机倒计时 | 建立可重复回归的安全与节省带宽护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. CI 与真实 `.exe` 实测捕获及验证结果 `[已验证]`

### 2.1 三平台 CI（Run `49995496605`, `971cb0c`）
- **4/4 Jobs `success`**：
  - `Contract Schema & Offline Protocol Suite` (`154109037648`): `success`（5s，25/25 离线套件全过）
  - `Rust Build & Test (windows-latest)` (`154109092013`): **105 passed across 36 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (ubuntu-latest)` (`154109092036`): **105 passed across 36 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (macos-latest)` (`154109092057`): **105 passed across 36 binaries, 0 failed, 0 warnings**

### 2.2 真实 Windows Release `.exe` E2E（`run_p5_t03_exe_e2e.py` 6/6 全过）
- **产物尺寸**：`rustcatch.exe` **12,186,112 B**（11.622 MB）、`rustcatch-cli.exe` **1,401,856 B**（1.337 MB）、`rustcatch-nmhost.exe` **1,186,304 B**、`rustcatch-mcp.exe` **732,672 B**、`rustcatch-labserver.exe` **125,440 B**。
- **实测输出**：
  1. `zip preview`（本地 HTTP Range 托管 532,889 B 归档）：`entries=3, fetched=65557 / total=532889`（仅拉尾目录，未下整包）。
  2. `zip extract --entry docs/readme.txt`：`path=readme.txt`, `sha256_match=True`, **两步累计服务端实际发送总字节仅 `131,478 B`（< 归档总大小的 25%，成功跳过 520 KiB 兄弟文件）**。
  3. `completion set --shutdown-on-complete true --shutdown-countdown 45` + `completion get` + `completion cancel-shutdown`：倒计时持久化与取消全部通过。
  4. 无头 `daemon stop` -> `{"stopping":true}`。
  5. `rustcatch.exe --start-minimized` 1.8s 存活实测 -> **`WorkingSet_MB=115.36`**、`ui open-dialog zip` 返回 `open_dialog=ZipPreview`。
  6. GUI `daemon stop` -> **`CLEAN_EXIT_CODE=0`, `ENDPOINT_CLEANED_UP=True`**。

---

## 3. 状态判定与下一阶段

- `[已验证]`：远程 HTTP Range ZIP/ZIP64 目录预览与单文件提取（含 Deflate/Stored、CRC-32/SHA-256 核验与防目录穿越/炸弹/分卷/无 Range 服务端拒载）、`completion set/get/cancel-shutdown` 持久化与倒计时逻辑、Windows `.exe` 115.36 MB 空闲内存与干净退出、三平台 105 项测试。
- `[未验证]`：人工键鼠操作桌面 `远程 ZIP 预览` 弹窗、真实 Windows 倒计时归零后实际调用 `shutdown /s /t 0` 物理关机（测试通过 `RUSTCATCH_DISABLE_SYSTEM_SHUTDOWN=1` 阻断以免误关实机）。
- **下一阶段**：按用户指定顺序推进 **P5-T02**（站点抓取 Site Grabber 四步向导/爬站引擎 + 周期同步）。
