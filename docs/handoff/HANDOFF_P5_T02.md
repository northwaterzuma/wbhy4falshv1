# P5-T02 交接文档：静态 HTML 站点抓取四步向导与周期同步

```yaml
phase: "P5-T02"
status: "completed_and_verified"
updated_at_utc: "2026-12-17T10:47:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "rustcatch/p5-full-parity"
commits:
  - "2ec0c6f256961de2dc112b17a27bec03808d4f59" # Static HTML site grabber 4-step wizard, BFS crawler engine, periodic sync & tests
ci_run_id: 50032790050
ci_run_url: "https://github.com/northwaterzuma/wbhy4falshv1/actions/runs/50032790050"
local_artifact_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/ci-artifacts/p5-t02"
```

---

## 1. 本阶段改动清单

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/engine/src/site_grabber.rs` (新建), `lib.rs` | 实现静态 HTML 站点抓取执行器 `execute_site_grab()`（零 JS 执行）：强制 URL 校验 `validate_grabber_url()`（永久阻断 `file://` 与 `169.254.*`/`metadata.google.internal`/`fe80:` 云元数据 SSRF，默认阻断回环地址并支持显式 `--allow-lan` 放开 LAN）、有界 BFS 爬取（`depth <= 5`、`max_pages <= 500`、`max_total_bytes <= 2 GiB`、同站限定、扩展名过滤、原子 `.part` 落盘与离线相对路径重写） | 把此前仅有策略校验的 Grabber 模块接通为真实可抓、安全防越界且支持离线浏览的引擎 |
| `crates/engine/src/sync_runner.rs` (新建), `lib.rs` | 实现真实周期同步执行器 `execute_periodic_sync()`：`HEAD` 强校验器（`ETag` + `Content-Length`）比对，未变更零传输跳过；先下至 `.sync.stage` 再核对本地 SHA-256——本地未改先备份 `.prev.bak` 再替换，**本地已修改则原文件不动并另存远端版本为 `.conflict.bak`**；远端 `404`/`410` 绝不删本地 | 完成非破坏性周期同步闭环，保护用户本地编辑成果不丢失 |
| `crates/app/src/{sync,store,runner}.rs` | 新增 `SyncSubscription` 与 `grabber_history` 入 `PersistedState` 持久化；`WorkerHandle` 新增阻塞与异步 `site_grab` / `periodic_sync` 执行方法（完成后回调唤醒 GUI） | 让周期订阅与抓取历史跨重启可恢复、UI 操作零卡死 |
| `crates/app/src/{ui,app}.rs` | 把原 `SiteGrabber` 占位窗替换为真实 **4 步站点抓取向导**（第 1 步 URL/同站 -> 第 2 步目录/离线改写 -> 第 3 步深度/页数/后缀/LAN 安全选项 -> 第 4 步启动与结果回显）；在 `任务(T)` 菜单显式恢复入口；在 `计划任务/队列` 窗口接入“周期同步”添加/立即同步/移除列表 | 打通桌面 GUI 完整四步抓取与同步交互 |
| `crates/app/src/ipc_dispatch.rs`, `crates/cli/src/lib.rs`, `agent.md` | 新增 `grabber run/history` 与 `sync add/list/run/remove` CLI/IPC 及 `ui open-dialog grabber`（带 `effective_remote_probe_ipc_timeout_ms` 超时保护），同步更新 [agent.md](../../agent.md) | 保持 AI/脚本 CLI 1:1 覆写全操作与文档防漂移通过 |
| `crates/app/tests/p5_t02_grabber_and_sync.rs` (新建) | 新增 2 项端到端集成测试：多页静态站点 `depth=1` 有界爬取/越界阻断/离线相对链接改写/SSRF 拦截；5 阶段周期同步全生命周期（初下 -> 未变跳过 -> 正常更新 `.prev.bak` -> 本地编辑冲突 `.conflict.bak` -> 404 保留本地） | 固化边界、SSRF 防护与零覆盖冲突备份回归护栏 |

> 约束校验：`docs/agent-spec/` 下 33 个受 `CHECKSUMS.sha256` 保护文件未做任何修改。

---

## 2. CI 与真实 `.exe` 实测结果 `[已验证]`

### 2.1 三平台 CI（Run `50032790050`, `2ec0c6f`）
- **4/4 Jobs `success`**：
  - `Contract Schema & Offline Protocol Suite` (`154234595056`): `success`（7s，25/25 离线套件全过）
  - `Rust Build & Test (ubuntu-latest)` (`154234699019`): **107 passed across 37 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (windows-latest)` (`154234699182`): **107 passed across 37 binaries, 0 failed, 0 warnings**
  - `Rust Build & Test (macos-latest)` (`154234699211`): **107 passed across 37 binaries, 0 failed, 0 warnings**

### 2.2 真实 Windows Release `.exe` E2E（`run_p5_t02_exe_e2e.py` 5/5 全过）
- **产物尺寸**：`rustcatch.exe` **12,786,176 B**（12.194 MB）、`rustcatch-cli.exe` **1,478,656 B**（1.410 MB）、`rustcatch-nmhost.exe` **1,188,352 B**、`rustcatch-mcp.exe` **735,232 B**、`rustcatch-labserver.exe` **125,440 B**。
- **实测输出**：
  1. `grabber run --depth 1 --allow-lan --mode direct`：`pages=2, files=3, offline_links_rewritten=True`（`index.html` 中链接已正确改写为 `docs/guide.html` 与 `assets/app.css`，`depth=2` 的 `docs/deep/skip.html` 未拉取）。
  2. `sync add/run` 5 阶段实测：`initial_downloaded` -> `unchanged_skip`（0 B）-> `updated_with_backup`（生成 `.prev.bak`）-> `conflict_preserved_local`（保留 `user-edit`，远端存入 `.conflict.bak`）-> `remote_deleted_keep_local`（404 不删本地）。
  3. 无头 `daemon stop` -> `{"stopping":true}`。
  4. `rustcatch.exe --start-minimized` 1.8s 存活实测 -> **`WorkingSet_MB=112.29`**、`ui open-dialog grabber` 返回 `open_dialog=SiteGrabber`。
  5. GUI `daemon stop` -> **`CLEAN_EXIT_CODE=0`, `ENDPOINT_CLEANED_UP=True`**。

---

## 3. 状态判定与下一阶段

- `[已验证]`：静态 HTML 站点抓取有界爬行/离线相对路径改写/SSRF 防护、周期同步 `HEAD` ETag+Content-Length 比对/暂存/`.prev.bak`/冲突保护/`.conflict.bak`/404 保全、`PersistedState` 持久化与恢复、Windows `.exe` 空闲内存 `112.29 MB` 与干净退出、三平台 107 项测试。
- `[未验证]`：人工键鼠点击桌面 `站点抓取四步向导` 与 `周期同步` 面板对公网真实静态文档站点进行爬站/同步体验（已于 UI 与文案明确声明本模块为静态 HTML 抓取器，不支持 SPA/JS 动态渲染站点）。
- **下一阶段**：按用户指定顺序推进 **P5-T01**（FTP/FTPS 协议接入与企业高级认证策略）。
