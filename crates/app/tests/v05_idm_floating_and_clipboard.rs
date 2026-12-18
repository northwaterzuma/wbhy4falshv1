use mdm_app::RustCatchDesktopApp;
use mdm_app::clipboard::extract_downloadable_clipboard_url;
use mdm_app::control_ipc::IpcRequest;
use mdm_app::model::default_category_rules;
use mdm_app::ui::UiDialog;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{}-{}-{}", prefix, std::process::id(), nanos));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn ipc_req(command: &str, args: serde_json::Value) -> IpcRequest {
    IpcRequest {
        version: 1,
        token: String::new(),
        command: command.to_string(),
        args,
    }
}

#[test]
fn clipboard_url_filter_accepts_media_and_archives_but_rejects_plain_pages() {
    let rules = default_category_rules();

    for accept in [
        "https://www.youtube.com/shorts/zEYbS2DuGQ4?feature=share",
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
        "https://youtu.be/l7sCL3geF0U",
        "https://www.bilibili.com/video/BV1xx411c7mD",
        "https://github.com/northwaterzuma/wbhy4falshv1/releases/download/v0.4.1/rustcatch-win64-portable.zip",
        "ftp://mirror.example.org/pub/disk.iso",
        "https://cdn.example.org/live/stream.m3u8",
    ] {
        assert_eq!(
            extract_downloadable_clipboard_url(accept, &rules).as_deref(),
            Some(accept),
            "should detect downloadable URL: {}",
            accept
        );
    }

    for reject in [
        "",
        "   ",
        "https://www.youtube.com/",
        "https://github.com/northwaterzuma/wbhy4falshv1",
        "check this link https://example.com/a.zip",
        "line1\nhttps://example.com/a.zip",
        "sftp://host/file.bin",
        "file:///C:/a.zip",
        "not a url",
    ] {
        assert_eq!(
            extract_downloadable_clipboard_url(reject, &rules),
            None,
            "should ignore non-downloadable clipboard text: {:?}",
            reject
        );
    }
}

#[test]
fn ui_prompt_download_opens_dialog_and_restores_from_tray() {
    let dir = temp_dir("rustcatch-v05-prompt");
    let mut app = RustCatchDesktopApp::new_persistent(dir.clone(), dir.join("logs"));

    let (hide_resp, _) = app.handle_ipc_request(&ipc_req("ui.hide", serde_json::json!({})));
    assert!(hide_resp.ok);
    assert!(app.hidden_to_tray);

    let (prompt_resp, _) = app.handle_ipc_request(&ipc_req(
        "ui.prompt_download",
        serde_json::json!({
            "url": "https://www.youtube.com/shorts/zEYbS2DuGQ4?feature=share",
            "source": "浏览器扩展"
        }),
    ));
    assert!(prompt_resp.ok);
    let data = prompt_resp.data.unwrap();
    assert_eq!(data["prompted"], true);
    assert_eq!(data["open_dialog"], "DownloadInfo");
    assert!(!app.hidden_to_tray);
    assert!(app.pending_show_window);
    assert_eq!(app.open_dialog, Some(UiDialog::DownloadInfo));
    assert_eq!(app.pending_file_name, "youtube_zEYbS2DuGQ4.mp4");
}

#[test]
fn ui_prompt_download_respects_browser_auto_start_toggle_and_force_dialog() {
    let dir = temp_dir("rustcatch-v05-autostart-mode");
    let mut app = RustCatchDesktopApp::new_persistent(dir.clone(), dir.join("logs"));

    let (set_resp, _) = app.handle_ipc_request(&ipc_req(
        "config.set",
        serde_json::json!({ "key": "browser_auto_start_without_dialog", "value": "true" }),
    ));
    assert!(set_resp.ok);

    let (direct_resp, _) = app.handle_ipc_request(&ipc_req(
        "ui.prompt_download",
        serde_json::json!({
            "url": "https://example.invalid/archive.zip",
            "start_now": false
        }),
    ));
    assert!(direct_resp.ok);
    let direct_data = direct_resp.data.unwrap();
    assert_eq!(direct_data["task_id"], "task-1");
    assert_eq!(app.open_dialog, None);

    let (forced_resp, _) = app.handle_ipc_request(&ipc_req(
        "ui.prompt_download",
        serde_json::json!({
            "url": "https://example.invalid/second.zip",
            "force_dialog": true
        }),
    ));
    assert!(forced_resp.ok);
    assert_eq!(app.open_dialog, Some(UiDialog::DownloadInfo));
}

#[test]
fn browser_integration_dialog_and_clipboard_config_persistence_roundtrip() {
    let dir = temp_dir("rustcatch-v05-persist");
    let logs = dir.join("logs");

    {
        let mut app = RustCatchDesktopApp::new_persistent(dir.clone(), logs.clone());
        let (dlg_resp, _) = app.handle_ipc_request(&ipc_req(
            "ui.open_dialog",
            serde_json::json!({ "dialog": "browser" }),
        ));
        assert!(dlg_resp.ok);
        assert_eq!(dlg_resp.data.unwrap()["open_dialog"], "BrowserIntegration");

        let (c1, _) = app.handle_ipc_request(&ipc_req(
            "config.set",
            serde_json::json!({ "key": "clipboard_monitor_enabled", "value": "false" }),
        ));
        assert!(c1.ok);
        let (c2, _) = app.handle_ipc_request(&ipc_req(
            "config.set",
            serde_json::json!({ "key": "browser_auto_start_without_dialog", "value": "true" }),
        ));
        assert!(c2.ok);
    }

    {
        let app = RustCatchDesktopApp::new_persistent(dir, logs);
        assert!(!app.clipboard_monitor_enabled);
        assert!(app.browser_auto_start_without_dialog);
    }
}

#[test]
fn prepare_add_url_rejects_concatenated_urls() {
    let dir = temp_dir("rustcatch-v051-concat-url");
    let mut app = RustCatchDesktopApp::new_persistent(dir.clone(), dir.join("logs"));
    let mangled = "https://www.yohttps//www.bilibili.com/video/BV1cckXzrEo9?t=0.0utube.com%2Fshorts%2FeSE5mmB5l2k%3Ffeature%3Dshare";
    assert!(!app.prepare_add_url(mangled));
    let err = app.dialog_error.as_deref().unwrap_or("");
    assert!(
        err.contains("拼接"),
        "expected concatenation error hint, got: {:?}",
        err
    );
}

#[test]
fn bilibili_url_routes_to_video_category_and_clears_address_bar() {
    let dir = temp_dir("rustcatch-v051-bili-clear");
    let mut app = RustCatchDesktopApp::new_persistent(dir.clone(), dir.join("logs"));
    let bili = "https://www.bilibili.com/video/BV1cckXzrEo9?t=0.0";
    assert!(app.prepare_add_url(bili));
    assert_eq!(app.open_dialog, Some(UiDialog::DownloadInfo));
    assert!(
        app.pending_file_name.ends_with(".mp4"),
        "expected .mp4 filename for Bilibili video, got {}",
        app.pending_file_name
    );
    assert_eq!(app.pending_category, "视频 (Video)");

    app.pending_start_now = false;
    assert!(app.confirm_pending_download());
    assert!(
        app.add_url_input.is_empty(),
        "expected address bar to be cleared after confirm_pending_download, got {:?}",
        app.add_url_input
    );
}

#[test]
fn strip_windows_verbatim_prefix_normalizes_drive_and_unc_paths() {
    use mdm_app::autostart::strip_windows_verbatim_prefix;
    use std::path::Path;

    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"\\?\C:\dowload test\com.rustcatch.bridge.json")),
        Path::new(r"C:\dowload test\com.rustcatch.bridge.json")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new(r"\\?\UNC\server\share\rustcatch.json")),
        Path::new(r"\\server\share\rustcatch.json")
    );
    assert_eq!(
        strip_windows_verbatim_prefix(Path::new("/Users/test/bridge.json")),
        Path::new("/Users/test/bridge.json")
    );
}

#[test]
fn windows_explorer_select_arg_handles_spaces_verbatim_and_slashes() {
    use mdm_app::autostart::format_windows_explorer_select_arg;
    use std::path::Path;

    let arg = format_windows_explorer_select_arg(Path::new(
        r"\\?\C:\dowload test/Downloads/youtube_8Gz7ZraVEqI.webm",
    ));
    assert_eq!(
        arg,
        r#"/select,"C:\dowload test\Downloads\youtube_8Gz7ZraVEqI.webm""#
    );
}
