use mdm_app::RustCatchDesktopApp;
use std::path::PathBuf;
use std::sync::Arc;

struct StartupArgs {
    headless: bool,
    data_dir: Option<PathBuf>,
    log_dir: Option<PathBuf>,
}

fn parse_startup_args() -> StartupArgs {
    let mut out = StartupArgs {
        headless: false,
        data_dir: None,
        log_dir: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--headless" => out.headless = true,
            "--data-dir" => {
                if let Some(val) = args.next() {
                    out.data_dir = Some(PathBuf::from(val));
                }
            }
            "--log-dir" => {
                if let Some(val) = args.next() {
                    out.log_dir = Some(PathBuf::from(val));
                }
            }
            _ => {}
        }
    }
    out
}

fn main() -> eframe::Result<()> {
    let startup = parse_startup_args();
    let data_dir = startup
        .data_dir
        .unwrap_or_else(mdm_app::default_data_directory);
    let log_dir = startup
        .log_dir
        .unwrap_or_else(mdm_app::default_log_directory);

    if startup.headless {
        if let Err(err) = mdm_app::run_headless_daemon(data_dir, log_dir) {
            eprintln!("RustCatch headless daemon failed: {}", err);
            std::process::exit(10);
        }
        return Ok(());
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustCatch Download Manager")
            .with_inner_size([1024.0, 640.0])
            .with_min_inner_size([720.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RustCatch",
        native_options,
        Box::new(move |cc| {
            let mut app = RustCatchDesktopApp::new_persistent(data_dir.clone(), log_dir.clone());
            let effective_cjk =
                app.use_system_cjk_font || mdm_app::fonts::env_requests_system_cjk_font();
            mdm_app::fonts::install_chinese_font_with_option(&cc.egui_ctx, effective_cjk);
            app.fonts_applied_system_cjk = effective_cjk;
            mdm_app::theme::apply_idm_light_theme(&cc.egui_ctx);
            let wake_ctx = cc.egui_ctx.clone();
            let wake_cb: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                wake_ctx.request_repaint();
            });
            app.worker.set_wake_callback(Arc::clone(&wake_cb));
            if let Err(err) = app.attach_ipc_server(&data_dir, &log_dir, Some(wake_cb)) {
                app.log_store.append_daemon(
                    "error",
                    "ipc",
                    &format!("Failed to start local control IPC server: {}", err),
                );
            }
            Ok(Box::new(app))
        }),
    )
}
