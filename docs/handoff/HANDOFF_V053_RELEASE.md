# RustCatch v0.5.3 Release 交接文档

```yaml
release: "v0.5.3"
status: "published_and_verified"
updated_at_utc: "2026-12-18T11:39:00Z"
repo_path: "c:/g2027work/rustcatch"
remote: "https://github.com/northwaterzuma/wbhy4falshv1"
branch: "main"
tag_commit: "a4a2e71"
release_url: "https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.3"
release_workflow_run_id: 50285739870
main_ci_run_id: 50285732162
local_verify_dir: "C:/Users/admin/.gemini/antigravity/brain/40eb7907-6b9c-4487-a750-5d3c2ab24df8/scratch/v053-release"
```

---

## 1. 修复内容与根因闭环（含 `c6c721a` + `a4a2e71`）`[已验证]`

1. **Windows「打开所在文件夹」弹出“文档”目录而非下载目录**：
   - **根因**：程序置于含空格路径（如 `C:\dowload test\Downloads\youtube_8Gz7ZraVEqI.webm`）时，Rust `Command::arg(format!("/select,{}", path.display()))` 会因路径含空格将整段参数包裹成 `"/select,C:\dowload test\..."`；Windows `explorer.exe` 解析不到未加引号的 `/select,` 开关，导致直接回退打开默认「文档」目录。
   - **修复**：在 `crates/app/src/autostart.rs` 新增 `normalize_windows_shell_path` 与 `format_windows_explorer_select_arg`（输出 `/select,"<clean_path>"` 并剥离 `\\?\` 且统一反斜杠），并在 `ui.rs::spawn_os_open_path` 与 `cli/src/lib.rs::open_or_reveal_artifact` 使用 `CommandExt::raw_arg` 传入。
2. **YouTube 多音轨碎片残留（`.f251-7.webm`）与微博无扩展名产物**：
   - **根因**：`runner.rs::is_fragment` 仅匹配纯数字格式 ID（遇到 `f251-7` 或 `f251-drc` 提前截断而漏删）；同时 `output_template` 去掉扩展名且未加 `.%(ext)s`，导致无需 FFmpeg 合并的微博单流视频直接落盘为无后缀文件，进而使 `finalize_output` 无法定位 `owned_artifact_paths`。
   - **修复**：`output_template` 补全 `.%(ext)s` 占位符，`is_fragment` 支持数字+字母/`-`/`_` 组合格式 ID（如 `f251-7`、`f251-drc`），`finalize_output` 在无匹配后缀时保留历史无后缀大文件兜底查找。
3. **浏览器扩展 Native Host 注册表 `\\?\` 路径前缀修复（随 `c6c721a` 一并入包）**：
   - **修复**：在 `autostart.rs`、`ui.rs`、`cli/src/lib.rs` 统一调用 `strip_windows_verbatim_prefix` 消除 `std::fs::canonicalize` 产生的 `\\?\` 前缀，彻底避免 Chrome/Edge 报 `Access to the specified native messaging host is forbidden.`；同时在 `extension/video.js` 红色提示按钮增加悬停 `title` 展示真实报错信息。

---

## 2. Release 产物与 CI 矩阵验证 `[已验证]`

- **`v0.5.3` Release（Workflow Run `50285739870`, Job `155103101020`, 5m48s `success`）**：
  - 发布页面：[`v0.5.3`](https://github.com/northwaterzuma/wbhy4falshv1/releases/tag/v0.5.3)
  - 资产名称：`rustcatch-win64-portable.zip`（`isPrerelease=false`）
  - 下载地址：[`rustcatch-win64-portable.zip`](https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.5.3/rustcatch-win64-portable.zip)
  - 文件字节数：**213,662,775 B**（`203.76 MB`）
  - SHA-256：`207ba448a8b1aef87e5e8958a5794c097367883cf55c7bb3e6e72f9dddbe970e`
  - 媒体组件锁：`COMPONENT_LOCK.json` 为 `resolved_verified`（`component_set_id = ytdlp-2026.12.12-deno-v2.9.9-ffmpeg-n9.1`）。
- **`main` 分支 CI（提交 `a4a2e71`，Run `50285732162`）**：
  - `Contract Schema & Offline Protocol Suite` (`155103072633`): `success`（25/25 离线协议套件通过，`docs/agent-spec/` 未改）
  - `Rust Build & Test (windows-latest)` (`155103135024`): `success` — **131 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (ubuntu-latest)` (`155103135155`): `success` — **131 passed across 40 binaries, max_failed=0, warns=0**
  - `Rust Build & Test (macos-latest)` (`155103135020`): 归档检查时仍处于 `in_progress`（`[未验证]`）。

---

## 3. 本机解包真机冒烟实测（`verify_v053_release.py`）`[已验证]`

1. `PE_SUBSYSTEM rustcatch.exe=2`（确认为 Windows GUI 无控制台子系统）。
2. `register-host --extension-id idnddebhppooopmdaaldhambbhfolpla --manifest-out`：清单 `"path"` 字段无 `\\?\` 前缀。
3. `doctor --verify-components` 返回 `resolved_verified`；`ui prompt-download` 打开 `DownloadInfo`（`filename=BV1cckXzrEo9.mp4`、`category=视频 (Video)`）。
4. GUI 常驻内存 **`WorkingSet_MB=115.24`**、`CLEAN_EXIT_CODE=0`、`ENDPOINT_CLEANED_UP=True`。

---

## 4. 未解决/外部环境保留项 `[未验证]` / `needs_env`

- **真机 Windows 文件资源管理器点击「打开所在文件夹」目视定位高亮**：已在单测（`windows_explorer_select_arg_handles_spaces_verbatim_and_slashes`）精准断言生成的 `/select,"C:\dowload test\Downloads\youtube_8Gz7ZraVEqI.webm"` 参数格式；实际弹出 `explorer.exe` 窗口的目视效果待用户在 `v0.5.3` 解压版上右键验证。
- **`v0.5.3` CI Run `50285732162` 的 `macos-latest` (`155103135020`)**：归档检查时仍在运行中（`in_progress`）。
