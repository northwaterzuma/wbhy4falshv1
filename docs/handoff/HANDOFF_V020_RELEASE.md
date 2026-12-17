# RustCatch v0.2.0 正式合并与 Release 发布交接文档

```yaml
release_tag: "v0.2.0"
status: "published_and_verified"
updated_at_utc: "2026-12-17T04:47:00Z"
branch: "main"
tagged_commit: "b01e207f8671284416a8e18801001b054d4c6d7f"
main_ci_run_id: 49976554438
release_workflow_run_id: 49977591265
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.2.0"
local_release_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/release-v0.2.0"
```

---

## 1. v0.2.0 封板补充改动清单 (`b01e207`)

| 文件路径 | 改动内容 | 核心目的 |
|---|---|---|
| `crates/app/src/{store,fonts,ui,ipc_dispatch,app,main}.rs`, `agent.md`, `phase4_ui_perf.rs` | 新增 `use_system_cjk_font` 配置（默认 `false`）、`Options` 界面显式勾选框、CLI `config get/set use_system_cjk_font`、运行时无需重启即时字体热切换，并统一网络模式选项为 `system \| manual \| direct` | 默认维持 ~112 MB 低内存，同时允许中文重度用户一键启用系统生僻字回退 |
| `.github/workflows/release.yml` | 携带 `GITHUB_TOKEN`；固定 `yt-dlp` (`2026.12.12`)、`deno` (`v2.9.9`)、`FFmpeg` (`autobuild-2026-12-16-13-58` `n9.1`) 并强制校验官方 `SHA2-256SUMS` / `.sha256sum` / `checksums.sha256`；生成无 BOM UTF-8 的 `COMPONENT_LOCK.json`；打包前增加 `doctor --verify-components` 冒烟门禁；正式 tag 发布为非 prerelease | 彻底解除 `unresolved_do_not_execute` 占位锁，用零降级供应链安全发布便携版 |

---

## 2. CI 与 GitHub Release 实测验证 `[已验证]`

### 2.1 `main` 分支合入 CI 验证（Run `49976554438`）
- **Contract Schema & Offline Protocol Suite** (`154047280826`): `success`
- **Rust Build & Test (`ubuntu-latest`, `154047366395`)**: **91 passed across 32 binaries, 0 failed, 0 warnings**
- **Rust Build & Test (`windows-latest`, `154047366423`)**: **91 passed across 32 binaries, 0 failed, 0 warnings**
- **Rust Build & Test (`macos-latest`, `154047366489`)**: **91 passed across 32 binaries, 0 failed, 0 warnings**

### 2.2 Release Workflow 与已解析组件校验锁（Run `49977591265` / `154050701105`）
- GitHub Release 地址：<https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.2.0>（正式发布 `isPrerelease: false`）
- 打包资产：`rustcatch-win64-portable.zip`（**212,806,242 B**）
- 产物内 `COMPONENT_LOCK.json`（`component_set_id`: `"ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1"`, `status`: `"resolved_verified"`）：
  - `yt-dlp` / `yt-dlp-ejs` (`2026.12.12`): `4ecf269cf8d492df9a1e5c8b52658a2b531bb18cb7739045229707fa3d8c76b6`
  - `deno` (`v2.9.9`): `0c4af03c7512cd49fb3133539a75d4df13359ea4dc60fbf0029c8303ec061b88`
  - `ffmpeg` (`n9.1`): `afa63ea7f24450fabb597b5a674143b2f98eec69fa8d29a66a77973cd202599c`
  - `ffprobe` (`n9.1`): `47f383021d20f45b5dd89e06886ec5d5ef7eade28c93f81227e5e84735be5d39`

### 2.3 本机解压 GitHub Release `v0.2.0` 真机实测 `[已验证]`
1. `rustcatch-cli.exe --json doctor --verify-components`：返回 `"component_lock_status":"resolved_verified"`, `"component_verify_error":null`（exit 0）。
2. `config get/set use_system_cjk_font`：默认 `false` -> 设置 `true` 后返回 `true` -> 复原 `false`。
3. 启动解压目录中的 `rustcatch.exe` 1.5s 探测：`GUI_ALIVE=True PID=11368 WorkingSet_MB=112.02`；向运行中的 GUI 实例执行 `--no-autostart --json doctor --verify-components` 返回 `resolved_verified`，执行 `--no-autostart --json daemon stop` 优雅退出 (`CLEAN_EXIT_CODE=0`)。

---

## 3. 下一里程碑入口（v0.3 优先级已锁定）

1. **v0.3 Phase A**：Windows 系统托盘常驻与开机自启。
2. **v0.3 Phase B**：浏览器扩展 + `rustcatch-nmhost.exe` 真实 Chrome/Edge 嗅探联调。
3. **v0.3 Phase C**：在 `Options` 补齐扩展名自动分类规则与代理一键测通。
