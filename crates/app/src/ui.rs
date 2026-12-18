//! IDM Classic Light UI View-Model and egui/eframe Window Bindings (UI-01 .. UI-12).

use crate::control_ipc::{ControlIpcServer, PendingIpcCall};
use crate::model::{
    EDITABLE_CATEGORIES, default_category_rules, format_extension_list,
    infer_category_with_rules, normalize_category_rules, normalize_extension_list,
};
use crate::runner::{
    DownloadEngineMode, StartRequest, WorkerEvent, WorkerHandle, select_download_engine,
    spawn_worker_with_config,
};
use crate::scheduler::{
    CompletionActionConfig, ShutdownCountdownState, trigger_os_shutdown_if_allowed,
};
use crate::sync::SyncSubscription;
use mdm_engine::{GrabberRequest, GrabberRunSummary, PeriodicSyncAction, PeriodicSyncOutcome, PeriodicSyncRequest};
use crate::site_log::{LogRedactor, SiteLogConfig, SiteLogStore};
use crate::store::{JsonWalStore, PersistedState, StateRepository, reconcile_recovered_state};
use crate::task_coordinator::TaskCoordinator;
use mdm_ipc::{
    CURRENT_SCHEMA_VERSION, CallerOriginKind, CallerScope, CapabilityScope, CollisionPolicy,
    ControlOp, DirectoryPolicy, ErrorDetail, MediaIntent, MediaKind, MediaPreset, OutputPolicy,
    Replayability, ResponseStatus, SourceSpec, SubtitlePolicy, TaskSnapshot, TaskState,
    sanitize_file_name,
};
use mdm_tools::video::extract_youtube_identity;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdmWindowId {
    Ui01Main,
    Ui02AddUrl,
    Ui03DownloadInfo,
    Ui04Progress,
    Ui05VideoSelector,
    Ui06CompletionProperties,
    Ui07Options,
    Ui08QueueScheduler,
    Ui09BrowserFloatingBar,
    Ui10BatchGrabberWizard,
    Ui11RecoveryDiagnostics,
    Ui12DesktopTrayBasket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiDialog {
    AddUrl,
    DownloadInfo,
    Options,
    QueueScheduler,
    SiteGrabber,
    ZipPreview,
    BrowserIntegration,
    TaskLog,
    About,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppAction {
    OpenAddUrl,
    PrepareAddUrl(String),
    OpenDownloadInfo,
    StartQueue,
    StopQueue,
    ResumeSelected,
    StopSelected,
    RemoveSelected,
    DeleteSelectedFiles,
    OpenSelectedFile,
    RevealSelectedFile,
    OpenOptions,
    OpenScheduler,
    OpenGrabber,
    OpenZipPreview,
    OpenBrowserIntegration,
    OpenTaskLog,
    ClearLog,
    OpenAbout,
    CloseDialog,
    SelectCategory(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Progress,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    pub time: String,
    pub level: LogLevel,
    pub task_id: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolbarButtonStates {
    pub can_add: bool,
    pub can_resume: bool,
    pub can_stop: bool,
    pub can_stop_all: bool,
    pub can_delete_record: bool,
    pub can_open_options: bool,
    pub can_open_scheduler: bool,
    pub can_start_queue: bool,
    pub can_stop_queue: bool,
    pub can_open_grabber: bool,
}

/// Computes IDM classic toolbar button enable/disable states based on current selection.
pub fn compute_toolbar_states(selected: &[TaskSnapshot], any_running: bool) -> ToolbarButtonStates {
    let can_resume = selected.iter().any(|t| {
        matches!(
            t.state,
            TaskState::Paused | TaskState::Failed | TaskState::Queued
        )
    });
    let can_stop = selected.iter().any(|t| {
        matches!(
            t.state,
            TaskState::Running | TaskState::Resolving | TaskState::Finishing
        )
    });
    let can_delete_record = !selected.is_empty();

    ToolbarButtonStates {
        can_add: true,
        can_resume,
        can_stop,
        can_stop_all: any_running,
        can_delete_record,
        can_open_options: true,
        can_open_scheduler: true,
        can_start_queue: true,
        can_stop_queue: true,
        can_open_grabber: true,
    }
}

pub struct RustCatchDesktopApp {
    pub coordinator: TaskCoordinator,
    pub selected_category: String,
    pub selected_task_ids: Vec<String>,
    pub add_url_input: String,
    pub close_to_tray: bool,
    pub status_message: String,
    pub open_dialog: Option<UiDialog>,
    pub pending_task_id: Option<String>,
    pub pending_url: String,
    pub pending_file_name: String,
    pub pending_directory: String,
    pub pending_category: String,
    pub pending_queue_id: String,
    pub pending_media_id: Option<String>,
    pub pending_start_now: bool,
    pub dialog_error: Option<String>,
    pub queue_running: bool,
    pub add_url_history: Vec<String>,
    pub last_task_id: Option<String>,
    pub worker: WorkerHandle,
    pub worker_events: Receiver<WorkerEvent>,
    pub log_lines: Vec<LogLine>,
    pub state_store: Option<JsonWalStore>,
    pub log_store: Arc<SiteLogStore>,
    pub default_max_connections: u8,
    pub network_mode: String,
    pub proxy_url: Option<String>,
    pub default_download_dir: Option<String>,
    pub ipc_rx: Option<Receiver<PendingIpcCall>>,
    pub ipc_server: Option<ControlIpcServer>,
    pub pending_shutdown: bool,
    pub table_state: crate::table_view::TaskTableState,
    pub options_dir_input: String,
    pub options_rate_limit_kbs: String,
    pub options_proxy_input: String,
    pub ytdlp_cookies_file: Option<String>,
    pub options_ytdlp_cookies_file: String,
    pub use_system_cjk_font: bool,
    pub fonts_applied_system_cjk: bool,
    pub options_use_system_cjk_font: bool,
    pub options_max_connections: u8,
    pub options_network_mode: String,
    pub options_close_to_tray: bool,
    pub launch_at_startup: bool,
    pub options_launch_at_startup: bool,
    pub hidden_to_tray: bool,
    pub force_quit: bool,
    pub pending_show_window: bool,
    pub pending_hide_window: bool,
    pub tray_handle: Option<crate::tray::SystemTrayHandle>,
    pub tray_rx: Option<Receiver<crate::tray::TrayEvent>>,
    pub last_tray_tip: String,
    pub category_rules: BTreeMap<String, Vec<String>>,
    pub options_category_rules: BTreeMap<String, String>,
    pub options_proxy_test_url: String,
    pub proxy_test_in_flight: bool,
    pub proxy_test_status: Option<(bool, String)>,
    pub proxy_test_rx: Option<Receiver<mdm_engine::NetworkTestResult>>,
    pub completion_action: CompletionActionConfig,
    pub shutdown_countdown: ShutdownCountdownState,
    pub last_countdown_tick: Option<Instant>,
    pub options_notify_desktop: bool,
    pub options_open_folder_on_complete: bool,
    pub options_shutdown_on_queue_complete: bool,
    pub options_shutdown_countdown_secs: String,
    pub zip_preview_url_input: String,
    pub zip_preview_in_flight: bool,
    pub zip_preview_result: Option<mdm_engine::ZipPreviewResult>,
    pub zip_preview_error: Option<String>,
    pub zip_preview_rx: Option<Receiver<Result<mdm_engine::ZipPreviewResult, ErrorDetail>>>,
    pub zip_extract_in_flight: bool,
    pub zip_extract_status: Option<(bool, String)>,
    pub zip_extract_rx: Option<Receiver<Result<mdm_engine::ZipExtractResult, ErrorDetail>>>,
    pub sync_subscriptions: BTreeMap<String, SyncSubscription>,
    pub grabber_history: Vec<GrabberRunSummary>,
    pub grabber_wizard_step: u8,
    pub grabber_url_input: String,
    pub grabber_out_dir_input: String,
    pub grabber_same_site: bool,
    pub grabber_max_depth: u8,
    pub grabber_max_pages: String,
    pub grabber_extensions_input: String,
    pub grabber_rewrite_offline: bool,
    pub grabber_allow_lan: bool,
    pub grabber_in_flight: bool,
    pub grabber_last_summary: Option<GrabberRunSummary>,
    pub grabber_error: Option<String>,
    pub grabber_rx: Option<Receiver<Result<GrabberRunSummary, ErrorDetail>>>,
    pub sync_url_input: String,
    pub sync_target_input: String,
    pub sync_interval_input: String,
    pub sync_in_flight: bool,
    pub sync_status: Option<(bool, String)>,
    pub sync_rx: Option<Receiver<Result<PeriodicSyncOutcome, ErrorDetail>>>,
    pub clipboard_monitor_enabled: bool,
    pub options_clipboard_monitor_enabled: bool,
    pub browser_auto_start_without_dialog: bool,
    pub options_browser_auto_start_without_dialog: bool,
    pub browser_extension_id: String,
    pub browser_integration_status: Option<(bool, String)>,
    pub last_clipboard_prompt_url: Option<String>,
    pub pending_prompt_source: Option<String>,
    pub pending_referer: Option<String>,
    pub pending_quality_mode: String,
    pub pending_quality_label: String,
    pub pending_probed_formats: Vec<crate::runner::MediaFormatOption>,
    pub pending_format_probe_in_flight: bool,
    pub pending_format_probe_error: Option<String>,
    pub pending_format_probe_rx:
        Option<Receiver<Result<crate::runner::MediaProbeResult, String>>>,
}

impl Default for RustCatchDesktopApp {
    fn default() -> Self {
        let log_store = Arc::new(SiteLogStore::new(SiteLogConfig {
            root_dir: std::env::temp_dir().join("rustcatch-test-logs"),
            ..Default::default()
        }));
        let (worker, worker_events) = spawn_worker_with_config(Arc::clone(&log_store), 3);
        Self {
            coordinator: TaskCoordinator::new(),
            selected_category: "所有下载 (All Downloads)".to_string(),
            selected_task_ids: Vec::new(),
            add_url_input: String::new(),
            close_to_tray: true,
            status_message: "就绪 (Ready) | 全局速度: 0 B/s".to_string(),
            open_dialog: None,
            pending_task_id: None,
            pending_url: String::new(),
            pending_file_name: String::new(),
            pending_directory: String::new(),
            pending_category: "视频 (Video)".to_string(),
            pending_queue_id: "main".to_string(),
            pending_media_id: None,
            pending_start_now: true,
            dialog_error: None,
            queue_running: false,
            add_url_history: Vec::new(),
            last_task_id: None,
            worker,
            worker_events,
            log_lines: Vec::new(),
            state_store: None,
            log_store,
            default_max_connections: 8,
            network_mode: "system".to_string(),
            proxy_url: None,
            default_download_dir: None,
            ipc_rx: None,
            ipc_server: None,
            pending_shutdown: false,
            table_state: crate::table_view::TaskTableState::default(),
            options_dir_input: default_download_directory(),
            options_rate_limit_kbs: "0".to_string(),
            options_proxy_input: String::new(),
            ytdlp_cookies_file: None,
            options_ytdlp_cookies_file: String::new(),
            use_system_cjk_font: false,
            fonts_applied_system_cjk: false,
            options_use_system_cjk_font: false,
            options_max_connections: 8,
            options_network_mode: "system".to_string(),
            options_close_to_tray: true,
            launch_at_startup: false,
            options_launch_at_startup: false,
            hidden_to_tray: false,
            force_quit: false,
            pending_show_window: false,
            pending_hide_window: false,
            tray_handle: None,
            tray_rx: None,
            last_tray_tip: String::new(),
            category_rules: default_category_rules(),
            options_category_rules: default_category_rules()
                .into_iter()
                .map(|(k, v)| (k, format_extension_list(&v)))
                .collect(),
            options_proxy_test_url: mdm_engine::DEFAULT_CONNECTIVITY_TEST_URL.to_string(),
            proxy_test_in_flight: false,
            proxy_test_status: None,
            proxy_test_rx: None,
            completion_action: CompletionActionConfig::default(),
            shutdown_countdown: ShutdownCountdownState::default(),
            last_countdown_tick: None,
            options_notify_desktop: true,
            options_open_folder_on_complete: false,
            options_shutdown_on_queue_complete: false,
            options_shutdown_countdown_secs: "60".to_string(),
            zip_preview_url_input: String::new(),
            zip_preview_in_flight: false,
            zip_preview_result: None,
            zip_preview_error: None,
            zip_preview_rx: None,
            zip_extract_in_flight: false,
            zip_extract_status: None,
            zip_extract_rx: None,
            sync_subscriptions: BTreeMap::new(),
            grabber_history: Vec::new(),
            grabber_wizard_step: 1,
            grabber_url_input: String::new(),
            grabber_out_dir_input: default_download_directory(),
            grabber_same_site: true,
            grabber_max_depth: 2,
            grabber_max_pages: "100".to_string(),
            grabber_extensions_input: "html, htm, css, js, png, jpg, jpeg, gif, svg, pdf, zip".to_string(),
            grabber_rewrite_offline: true,
            grabber_allow_lan: false,
            grabber_in_flight: false,
            grabber_last_summary: None,
            grabber_error: None,
            grabber_rx: None,
            sync_url_input: String::new(),
            sync_target_input: String::new(),
            sync_interval_input: "60".to_string(),
            sync_in_flight: false,
            sync_status: None,
            sync_rx: None,
            clipboard_monitor_enabled: true,
            options_clipboard_monitor_enabled: true,
            browser_auto_start_without_dialog: false,
            options_browser_auto_start_without_dialog: false,
            browser_extension_id: String::new(),
            browser_integration_status: None,
            last_clipboard_prompt_url: None,
            pending_prompt_source: None,
            pending_referer: None,
            pending_quality_mode: "best".to_string(),
            pending_quality_label: "最高画质 (自动最佳)".to_string(),
            pending_probed_formats: Vec::new(),
            pending_format_probe_in_flight: false,
            pending_format_probe_error: None,
            pending_format_probe_rx: None,
        }
    }
}

pub(crate) fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub(crate) fn safe_file_stem(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches(|c| c == '.' || c == '_');
    if cleaned.is_empty() {
        "download".to_string()
    } else {
        cleaned.to_string()
    }
}

/// Default save directory shown in UI-03: `Downloads` next to the running executable.
pub fn default_download_directory() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("Downloads")))
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "Downloads".to_string())
}

/// Maps a category-tree label to a predicate over task records.
/// Status categories use `state`; type categories use the inferred file category;
/// queue categories use `queue_id`.
pub fn task_matches_category(
    task: &crate::model::TaskRecord,
    category: &str,
) -> bool {
    if category.starts_with("所有下载") {
        return true;
    }
    if category.starts_with("未完成") {
        return !matches!(task.state, TaskState::Completed | TaskState::Cancelled);
    }
    if category.starts_with("已完成") {
        return task.state == TaskState::Completed;
    }
    if category.starts_with("主队列") {
        return task.queue_id == "main";
    }
    if category.starts_with("同步队列") {
        return task.queue_id == "sync";
    }
    task.category == category
}

pub(crate) fn default_media_intent() -> MediaIntent {
    MediaIntent {
        version: 1,
        kind: MediaKind::VideoAudio,
        preset: MediaPreset::HighestQuality,
        max_height: None,
        codec_preference: vec!["av1".into(), "vp9".into(), "h264".into()],
        container: "auto".into(),
        hdr: "preserve".into(),
        audio_language: "original".into(),
        subtitles: SubtitlePolicy {
            languages: vec![],
            source: "manual_preferred".into(),
            mode: "sidecar".into(),
            required: false,
        },
        allow_quality_downgrade: false,
        allow_transcode: false,
        require_exact_format: false,
        selected_format_ids: vec![],
    }
}

pub fn build_media_intent_from_selection(
    max_height: Option<u32>,
    format_id: Option<&str>,
    audio_only: bool,
) -> MediaIntent {
    let mut intent = default_media_intent();
    if audio_only {
        intent.kind = MediaKind::AudioOnly;
        intent.preset = MediaPreset::AudioOnly;
    }
    if let Some(fid) = format_id.map(str::trim).filter(|s| !s.is_empty()) {
        intent.selected_format_ids = vec![fid.to_string()];
        if !audio_only {
            intent.preset = MediaPreset::Custom;
        }
    }
    if let Some(h) = max_height.filter(|&h| h >= 144) {
        intent.max_height = Some(h);
        if !audio_only {
            intent.preset = MediaPreset::Custom;
        }
        intent.allow_quality_downgrade = true;
    }
    intent
}

impl RustCatchDesktopApp {
    /// Production constructor enabling durable JSON+WAL state persistence,
    /// crash reconciliation on startup, and dedicated site-dialogue logging.
    pub fn new_persistent(data_dir: PathBuf, log_dir: PathBuf) -> Self {
        let log_store = Arc::new(SiteLogStore::new(SiteLogConfig {
            root_dir: log_dir,
            ..Default::default()
        }));
        let _ = log_store.run_retention_cleanup();

        let state_store = JsonWalStore::new(data_dir);
        let (worker, worker_events) = spawn_worker_with_config(Arc::clone(&log_store), 3);

        let mut app = Self {
            coordinator: TaskCoordinator::new(),
            selected_category: "所有下载 (All Downloads)".to_string(),
            selected_task_ids: Vec::new(),
            add_url_input: String::new(),
            close_to_tray: true,
            status_message: "就绪 (Ready) | 全局速度: 0 B/s".to_string(),
            open_dialog: None,
            pending_task_id: None,
            pending_url: String::new(),
            pending_file_name: String::new(),
            pending_directory: String::new(),
            pending_category: "视频 (Video)".to_string(),
            pending_queue_id: "main".to_string(),
            pending_media_id: None,
            pending_start_now: true,
            dialog_error: None,
            queue_running: false,
            add_url_history: Vec::new(),
            last_task_id: None,
            worker,
            worker_events,
            log_lines: Vec::new(),
            state_store: Some(state_store.clone()),
            log_store: Arc::clone(&log_store),
            default_max_connections: 8,
            network_mode: "system".to_string(),
            proxy_url: None,
            default_download_dir: None,
            ipc_rx: None,
            ipc_server: None,
            pending_shutdown: false,
            table_state: crate::table_view::TaskTableState::default(),
            options_dir_input: default_download_directory(),
            options_rate_limit_kbs: "0".to_string(),
            options_proxy_input: String::new(),
            ytdlp_cookies_file: None,
            options_ytdlp_cookies_file: String::new(),
            use_system_cjk_font: false,
            fonts_applied_system_cjk: false,
            options_use_system_cjk_font: false,
            options_max_connections: 8,
            options_network_mode: "system".to_string(),
            options_close_to_tray: true,
            launch_at_startup: false,
            options_launch_at_startup: false,
            hidden_to_tray: false,
            force_quit: false,
            pending_show_window: false,
            pending_hide_window: false,
            tray_handle: None,
            tray_rx: None,
            last_tray_tip: String::new(),
            category_rules: default_category_rules(),
            options_category_rules: default_category_rules()
                .into_iter()
                .map(|(k, v)| (k, format_extension_list(&v)))
                .collect(),
            options_proxy_test_url: mdm_engine::DEFAULT_CONNECTIVITY_TEST_URL.to_string(),
            proxy_test_in_flight: false,
            proxy_test_status: None,
            proxy_test_rx: None,
            completion_action: CompletionActionConfig::default(),
            shutdown_countdown: ShutdownCountdownState::default(),
            last_countdown_tick: None,
            options_notify_desktop: true,
            options_open_folder_on_complete: false,
            options_shutdown_on_queue_complete: false,
            options_shutdown_countdown_secs: "60".to_string(),
            zip_preview_url_input: String::new(),
            zip_preview_in_flight: false,
            zip_preview_result: None,
            zip_preview_error: None,
            zip_preview_rx: None,
            zip_extract_in_flight: false,
            zip_extract_status: None,
            zip_extract_rx: None,
            sync_subscriptions: BTreeMap::new(),
            grabber_history: Vec::new(),
            grabber_wizard_step: 1,
            grabber_url_input: String::new(),
            grabber_out_dir_input: default_download_directory(),
            grabber_same_site: true,
            grabber_max_depth: 2,
            grabber_max_pages: "100".to_string(),
            grabber_extensions_input: "html, htm, css, js, png, jpg, jpeg, gif, svg, pdf, zip".to_string(),
            grabber_rewrite_offline: true,
            grabber_allow_lan: false,
            grabber_in_flight: false,
            grabber_last_summary: None,
            grabber_error: None,
            grabber_rx: None,
            sync_url_input: String::new(),
            sync_target_input: String::new(),
            sync_interval_input: "60".to_string(),
            sync_in_flight: false,
            sync_status: None,
            sync_rx: None,
            clipboard_monitor_enabled: true,
            options_clipboard_monitor_enabled: true,
            browser_auto_start_without_dialog: false,
            options_browser_auto_start_without_dialog: false,
            browser_extension_id: String::new(),
            browser_integration_status: None,
            last_clipboard_prompt_url: None,
            pending_prompt_source: None,
            pending_referer: None,
            pending_quality_mode: "best".to_string(),
            pending_quality_label: "最高画质 (自动最佳)".to_string(),
            pending_probed_formats: Vec::new(),
            pending_format_probe_in_flight: false,
            pending_format_probe_error: None,
            pending_format_probe_rx: None,
        };

        match state_store.load() {
            Ok(Some(mut persisted)) => {
                let reconciled = reconcile_recovered_state(&mut persisted);
                app.coordinator.restore_persisted_fields(
                    persisted.next_task_counter,
                    persisted.next_attempt_counter,
                    persisted.tasks.clone(),
                    persisted.handoffs.clone(),
                    persisted.tombstones.clone(),
                );
                app.add_url_history = persisted.add_url_history.clone();
                app.close_to_tray = persisted.close_to_tray;
                app.default_max_connections = persisted.default_max_connections.clamp(1, 16);
                app.network_mode = persisted.network_mode.clone();
                app.proxy_url = persisted.proxy_url.clone();
                app.ytdlp_cookies_file = persisted.ytdlp_cookies_file.clone();
                app.default_download_dir = persisted.default_download_dir.clone();
                app.use_system_cjk_font = persisted.use_system_cjk_font;
                app.launch_at_startup = persisted.launch_at_startup;
                app.category_rules = normalize_category_rules(&persisted.category_rules);
                app.completion_action = persisted.completion_action.clone();
                app.completion_action.shutdown_countdown_seconds =
                    app.completion_action.shutdown_countdown_seconds.max(30);
                app.sync_subscriptions = persisted.sync_subscriptions.clone();
                app.grabber_history = persisted.grabber_history.clone();
                app.clipboard_monitor_enabled = persisted.clipboard_monitor_enabled;
                app.browser_auto_start_without_dialog = persisted.browser_auto_start_without_dialog;
                app.browser_extension_id = persisted.browser_extension_id.clone().unwrap_or_default();
                app.worker
                    .set_global_rate_limit(persisted.global_rate_limit_bps);
                app.sync_options_draft();
                if reconciled > 0 {
                    let _ = state_store.save(&persisted);
                    let msg = format!(
                        "已恢复 {} 个任务（其中 {} 个从上次中断转为暂停）",
                        app.coordinator.tasks.len(),
                        reconciled
                    );
                    log_store.append_daemon("info", "recovery", &msg);
                    app.status_message = msg;
                } else {
                    let msg = format!("已加载 {} 个历史任务", app.coordinator.tasks.len());
                    log_store.append_daemon("info", "startup", &msg);
                }
            }
            Ok(None) => {
                log_store.append_daemon("info", "startup", "Initialized fresh state store");
            }
            Err(err) => {
                let msg = format!("状态恢复失败: {:?}: {}", err.code, err.message);
                log_store.append_daemon("error", "startup", &msg);
                app.status_message = msg;
            }
        }
        app
    }

    pub fn persist_state(&mut self) {
        let Some(ref store) = self.state_store else {
            return;
        };
        let (next_task_counter, next_attempt_counter, tasks, handoffs, tombstones) =
            self.coordinator.export_persisted_fields();
        let state = PersistedState {
            schema_version: CURRENT_SCHEMA_VERSION,
            saved_at_utc: chrono::Utc::now().to_rfc3339(),
            next_task_counter,
            next_attempt_counter,
            tasks,
            handoffs,
            tombstones,
            add_url_history: self.add_url_history.clone(),
            close_to_tray: self.close_to_tray,
            global_rate_limit_bps: self.worker.global_rate_limit(),
            default_max_connections: self.default_max_connections,
            network_mode: self.network_mode.clone(),
            proxy_url: self.proxy_url.clone(),
            ytdlp_cookies_file: self.ytdlp_cookies_file.clone(),
            default_download_dir: self.default_download_dir.clone(),
            use_system_cjk_font: self.use_system_cjk_font,
            launch_at_startup: self.launch_at_startup,
            category_rules: self.category_rules.clone(),
            completion_action: self.completion_action.clone(),
            sync_subscriptions: self.sync_subscriptions.clone(),
            grabber_history: self.grabber_history.clone(),
            clipboard_monitor_enabled: self.clipboard_monitor_enabled,
            browser_auto_start_without_dialog: self.browser_auto_start_without_dialog,
            browser_extension_id: if self.browser_extension_id.trim().is_empty() {
                None
            } else {
                Some(self.browser_extension_id.trim().to_string())
            },
        };
        if let Err(err) = store.save(&state) {
            let msg = format!("状态持久化失败: {:?}: {}", err.code, err.message);
            self.log_store.append_daemon("error", "persistence", &msg);
            self.log_lines.push(LogLine {
                time: chrono::Local::now().format("%H:%M:%S").to_string(),
                level: LogLevel::Error,
                task_id: "store".to_string(),
                message: msg,
            });
        }
    }

    pub fn push_log(&mut self, level: LogLevel, task_id: &str, message: impl Into<String>) {
        let message = LogRedactor::redact_free_text(&message.into());
        self.log_lines.push(LogLine {
            time: chrono::Local::now().format("%H:%M:%S").to_string(),
            level,
            task_id: task_id.to_string(),
            message: message.clone(),
        });
        if self.log_lines.len() > 500 {
            self.log_lines.remove(0);
        }
        if level != LogLevel::Progress {
            self.status_message = message;
        }
    }

    pub fn start_task_worker(&mut self, task_id: &str) -> bool {
        let Some(task) = self.coordinator.tasks.get(task_id) else {
            self.push_log(LogLevel::Error, task_id, "任务不存在，无法启动 worker");
            return false;
        };
        let Some(attempt_id) = task.attempt_id.clone() else {
            self.push_log(
                LogLevel::Error,
                task_id,
                "任务没有 attempt_id，无法启动 worker",
            );
            return false;
        };
        if task.worker_source_url.trim().is_empty() {
            self.push_log(
                LogLevel::Error,
                task_id,
                "任务缺少可执行的源地址，无法启动 worker",
            );
            return false;
        }
        self.worker.start(StartRequest {
            task_id: task.task_id.clone(),
            attempt_id,
            page_url: task.worker_source_url.clone(),
            file_name_hint: task.output.file_name_hint.clone(),
            output_dir: task.output.directory_ref.clone(),
            media_intent: task.media_intent.clone(),
            engine_mode: DownloadEngineMode::Auto,
            max_connections: self.default_max_connections.clamp(1, 16),
            network_mode: self.network_mode.clone(),
            proxy_url: self.proxy_url.clone(),
            ytdlp_cookies_file: self.ytdlp_cookies_file.clone(),
            referer: task.referer.clone(),
        });
        self.push_log(LogLevel::Info, task_id, "已提交下载任务到后台 worker");
        true
    }

    pub fn drain_worker_events(&mut self) {
        while let Ok(event) = self.worker_events.try_recv() {
            self.record_worker_event(event);
        }
        let finished_probe = self
            .proxy_test_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(res) = finished_probe {
            self.proxy_test_in_flight = false;
            self.proxy_test_rx = None;
            let summary = if res.ok {
                format!(
                    "连通成功: HTTP {} ({} ms) [{}]",
                    res.status_code.unwrap_or(0),
                    res.latency_ms,
                    res.effective_mode
                )
            } else {
                format!(
                    "连通失败 ({} ms) [{}]: {}",
                    res.latency_ms,
                    res.effective_mode,
                    res.error.as_deref().unwrap_or("未知网络错误")
                )
            };
            self.log_store.append_daemon(
                if res.ok { "info" } else { "error" },
                "network_test",
                &summary,
            );
            self.proxy_test_status = Some((res.ok, summary));
        }

        let finished_preview = self
            .zip_preview_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(res) = finished_preview {
            self.zip_preview_in_flight = false;
            self.zip_preview_rx = None;
            match res {
                Ok(preview) => {
                    self.zip_preview_error = None;
                    self.status_message = format!(
                        "ZIP 预览成功: {} 个条目 (仅拉取 {} B / 总 {} B)",
                        preview.entry_count, preview.bytes_fetched, preview.total_archive_bytes
                    );
                    self.zip_preview_result = Some(preview);
                }
                Err(err) => {
                    self.zip_preview_error = Some(format!("{:?}: {}", err.code, err.message));
                    self.status_message = format!("ZIP 预览失败: {}", err.message);
                }
            }
        }

        let finished_extract = self
            .zip_extract_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok());
        if let Some(res) = finished_extract {
            self.zip_extract_in_flight = false;
            self.zip_extract_rx = None;
            match res {
                Ok(ext) => {
                    let msg = format!(
                        "已提取 {} -> {} ({} B, CRC32={})",
                        ext.entry_name, ext.output_path, ext.uncompressed_bytes, ext.crc32_hex
                    );
                    self.push_log(LogLevel::Info, "zip_extract", msg.clone());
                    self.zip_extract_status = Some((true, msg));
                }
                Err(err) => {
                    let msg = format!("提取失败 {:?}: {}", err.code, err.message);
                    self.push_log(LogLevel::Error, "zip_extract", msg.clone());
                    self.zip_extract_status = Some((false, msg));
                }
            }
        }

        let finished_grab = self.grabber_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(res) = finished_grab {
            self.grabber_in_flight = false;
            self.grabber_rx = None;
            match res {
                Ok(summary) => {
                    self.grabber_error = None;
                    let msg = format!(
                        "站点抓取完成: {} 页, {} 文件 ({} B) -> {}",
                        summary.pages_crawled,
                        summary.files_saved,
                        summary.total_bytes,
                        summary.output_dir
                    );
                    self.push_log(LogLevel::Info, &summary.project_id, msg);
                    self.record_grabber_summary(summary.clone());
                    self.grabber_last_summary = Some(summary);
                }
                Err(err) => {
                    let msg = format!("{:?}: {}", err.code, err.message);
                    self.grabber_error = Some(msg.clone());
                    self.push_log(LogLevel::Error, "grabber", msg);
                }
            }
        }

        let finished_sync = self.sync_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(res) = finished_sync {
            self.sync_in_flight = false;
            self.sync_rx = None;
            match res {
                Ok(outcome) => {
                    let msg = format!("[{}] {}", outcome.sync_id, outcome.message);
                    self.push_log(LogLevel::Info, &outcome.sync_id, msg.clone());
                    self.apply_sync_outcome(&outcome);
                    self.sync_status = Some((true, msg));
                }
                Err(err) => {
                    let msg = format!("同步失败 {:?}: {}", err.code, err.message);
                    self.push_log(LogLevel::Error, "sync", msg.clone());
                    self.sync_status = Some((false, msg));
                }
            }
        }
    }

    pub fn record_worker_event(&mut self, event: WorkerEvent) {
        match event {
            WorkerEvent::Log { task_id, message } => {
                let level = if message.contains("stderr")
                    || message.contains("失败")
                    || message.contains("拒绝执行")
                {
                    LogLevel::Error
                } else {
                    LogLevel::Info
                };
                self.push_log(level, &task_id, message);
            }
            WorkerEvent::Progress {
                task_id,
                attempt_id,
                bytes,
                total_bytes,
                speed_bps,
            } => {
                let _ = self.coordinator.apply_worker_progress_meta(
                    &task_id,
                    &attempt_id,
                    bytes,
                    total_bytes,
                    speed_bps,
                );
                self.table_state.record_speed(&task_id, speed_bps);
                let total_speed: u64 = self
                    .coordinator
                    .tasks
                    .values()
                    .filter(|t| matches!(t.state, TaskState::Running | TaskState::Resolving))
                    .map(|t| t.speed_bps)
                    .sum();
                self.status_message = format!(
                    "下载中 | 全局速度: {}",
                    crate::theme::format_speed(total_speed)
                );
                self.push_log(
                    LogLevel::Progress,
                    &task_id,
                    format!("已接收 {} B ({:.1} KB/s)", bytes, (speed_bps as f64) / 1024.0),
                );
            }
            WorkerEvent::Completed {
                task_id,
                attempt_id,
                final_path,
            } => {
                let bytes = self
                    .coordinator
                    .tasks
                    .get(&task_id)
                    .map(|task| task.bytes_received)
                    .unwrap_or(0);
                match self.coordinator.mark_task_completed_with_artifact(
                    &task_id,
                    &attempt_id,
                    bytes,
                    final_path.as_deref(),
                ) {
                    Ok(_) => {
                        self.push_log(LogLevel::Info, &task_id, "下载完成");
                        if self.completion_action.open_folder_on_complete
                            && std::env::var("RUSTCATCH_DISABLE_COMPLETION_OS_ACTIONS").is_err()
                        {
                            if let Some(ref p) = final_path {
                                let pb = PathBuf::from(p);
                                if pb.exists() {
                                    let _ = Self::spawn_os_open_path(&pb, true, pb.is_file());
                                }
                            }
                        }
                        let pending_active = self.coordinator.tasks.values().any(|t| {
                            matches!(
                                t.state,
                                TaskState::Queued
                                    | TaskState::Resolving
                                    | TaskState::Running
                                    | TaskState::Finishing
                                    | TaskState::Pausing
                                    | TaskState::Cancelling
                            )
                        });
                        let any_failed = self
                            .coordinator
                            .tasks
                            .values()
                            .any(|t| t.state == TaskState::Failed);
                        if self.completion_action.shutdown_on_queue_complete
                            && !pending_active
                            && !any_failed
                        {
                            self.shutdown_countdown = ShutdownCountdownState::start_if_eligible(
                                &self.completion_action,
                                true,
                            );
                            self.last_countdown_tick = Some(Instant::now());
                            if self.shutdown_countdown.active {
                                self.push_log(
                                    LogLevel::Info,
                                    "scheduler",
                                    format!(
                                        "全部任务已完成，将在 {} 秒后自动关机（可点击取消关机）",
                                        self.shutdown_countdown.remaining_seconds
                                    ),
                                );
                            }
                        }
                        self.persist_state();
                    }
                    Err(error) => self.push_log(
                        LogLevel::Error,
                        &task_id,
                        format!("完成事件被拒绝: {}", error.message),
                    ),
                }
            }
            WorkerEvent::Cancelled {
                task_id,
                attempt_id,
            } => {
                self.push_log(
                    LogLevel::Info,
                    &task_id,
                    format!("后台进程树已终止 (attempt={})", attempt_id),
                );
                self.persist_state();
            }
            WorkerEvent::Failed {
                task_id,
                attempt_id,
                error,
            } => {
                let message = format!("{:?}: {}", error.code, error.message);
                if let Err(reject) =
                    self.coordinator
                        .mark_task_failed(&task_id, &attempt_id, &error, now_epoch_ms())
                {
                    self.push_log(
                        LogLevel::Error,
                        &task_id,
                        format!("失败事件被拒绝: {}", reject.message),
                    );
                }
                self.push_log(LogLevel::Error, &task_id, message);
                self.persist_state();
            }
        }
    }

    pub fn ui_caller() -> CallerScope {
        CallerScope {
            os_user: "local-desktop-user".to_string(),
            origin_kind: CallerOriginKind::DesktopUi,
            instance_id: "desktop-ui".to_string(),
            profile_id: "default".to_string(),
            capabilities: vec![
                CapabilityScope::Read,
                CapabilityScope::Add,
                CapabilityScope::Control,
                CapabilityScope::DeleteFiles,
                CapabilityScope::InspectNetwork,
                CapabilityScope::ManageQueue,
                CapabilityScope::ManageLimits,
            ],
        }
    }

    pub(crate) fn looks_like_concatenated_url(trimmed: &str) -> bool {
        let lower = trimmed.to_ascii_lowercase();
        let rest = lower.get(8..).unwrap_or("");
        ["http://", "https://", "http//", "https//", "ftp://", "ftps://"]
            .iter()
            .any(|marker| rest.contains(marker))
    }

    /// Validates the address bar and opens the UI-03 download-info dialog.
    /// No task is created before the user confirms the download info.
    pub fn prepare_add_url(&mut self, raw_url: &str) -> bool {
        self.prepare_add_url_with_referer(raw_url, None)
    }

    pub fn prepare_add_url_with_referer(&mut self, raw_url: &str, referer: Option<&str>) -> bool {
        let trimmed = raw_url.trim();
        self.dialog_error = None;
        if trimmed.is_empty() {
            self.dialog_error = Some("请输入 HTTP/HTTPS/FTP/FTPS 直链或视频页面地址".to_string());
            return false;
        }
        if Self::looks_like_concatenated_url(trimmed) {
            self.dialog_error =
                Some("地址栏疑似拼接了多个网址，请先清空输入框再重新粘贴单个链接".to_string());
            return false;
        }
        let parsed = match url::Url::parse(trimmed) {
            Ok(parsed) => parsed,
            Err(_) => {
                self.dialog_error = Some(format!("地址格式无效: {}", trimmed));
                return false;
            }
        };
        if parsed.scheme().eq_ignore_ascii_case("sftp") {
            self.dialog_error = Some(
                "不支持 SFTP (SSH 文件传输协议)；请使用 http/https/ftp/ftps".to_string(),
            );
            return false;
        }
        if !matches!(parsed.scheme(), "http" | "https" | "ftp" | "ftps") {
            self.dialog_error = Some(format!(
                "不支持的协议: {}（仅支持 http/https/ftp/ftps）",
                parsed.scheme()
            ));
            return false;
        }

        let identity = extract_youtube_identity(trimmed);
        let is_media_site = identity.is_some()
            || select_download_engine(trimmed, None, DownloadEngineMode::Auto) == "ytdlp";
        let file_name = if let Some((_, media_id)) = &identity {
            format!("youtube_{}.mp4", safe_file_stem(media_id))
        } else {
            let last_segment = parsed
                .path_segments()
                .and_then(|segments| segments.last().map(str::to_string))
                .filter(|segment| !segment.is_empty())
                .unwrap_or_else(|| "download.bin".to_string());
            let stem = safe_file_stem(&last_segment);
            if stem.contains('.') {
                stem
            } else if is_media_site {
                format!("{}.mp4", stem)
            } else {
                format!("{}.bin", stem)
            }
        };
        if let Err(err) = sanitize_file_name(&file_name) {
            self.dialog_error = Some(format!("{:?}: {}", err.code, err.message));
            return false;
        }

        self.add_url_input = trimmed.to_string();
        self.pending_task_id = None;
        self.pending_prompt_source = None;
        self.pending_referer = referer
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        self.pending_url = trimmed.to_string();
        self.pending_category =
            infer_category_with_rules(&file_name, is_media_site, &self.category_rules);
        self.pending_file_name = file_name;
        self.pending_directory = default_download_directory();
        self.pending_queue_id = "main".to_string();
        self.pending_media_id = identity.map(|(_, media_id)| media_id);
        self.pending_start_now = true;
        self.pending_quality_mode = "best".to_string();
        self.pending_quality_label = "最高画质 (自动最佳)".to_string();
        self.pending_probed_formats.clear();
        self.pending_format_probe_in_flight = false;
        self.pending_format_probe_error = None;
        self.pending_format_probe_rx = None;
        if is_media_site {
            self.start_pending_format_probe();
        }
        self.open_dialog = Some(UiDialog::DownloadInfo);
        self.status_message = format!("地址已解析，等待确认: {}", trimmed);
        true
    }

    pub fn start_pending_format_probe(&mut self) {
        if self.pending_url.trim().is_empty() || self.pending_format_probe_in_flight {
            return;
        }
        self.pending_format_probe_error = None;
        self.pending_format_probe_in_flight = true;
        self.pending_format_probe_rx = Some(self.worker.spawn_media_formats_probe(
            self.pending_url.clone(),
            self.network_mode.clone(),
            self.proxy_url.clone(),
            self.ytdlp_cookies_file.clone(),
            self.pending_referer.clone(),
        ));
    }

    pub fn poll_pending_format_probe(&mut self) {
        let Some(ref rx) = self.pending_format_probe_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(res)) => {
                self.pending_format_probe_in_flight = false;
                self.pending_format_probe_rx = None;
                self.pending_probed_formats = res.formats;
                self.pending_format_probe_error = None;
                if let Some(fid) = self.pending_quality_mode.strip_prefix("fmt:")
                    && let Some(found) = self
                        .pending_probed_formats
                        .iter()
                        .find(|opt| opt.format_id == fid)
                {
                    self.pending_quality_label = found.label.clone();
                }
            }
            Ok(Err(err)) => {
                self.pending_format_probe_in_flight = false;
                self.pending_format_probe_rx = None;
                self.pending_format_probe_error = Some(err);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending_format_probe_in_flight = false;
                self.pending_format_probe_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    pub fn set_pending_quality_mode(&mut self, mode: String, label: String) {
        self.pending_quality_mode = mode.clone();
        self.pending_quality_label = label;
        let is_audio = mode == "audio"
            || mode
                .strip_prefix("fmt:")
                .and_then(|fid| {
                    self.pending_probed_formats
                        .iter()
                        .find(|f| f.format_id == fid)
                })
                .is_some_and(|f| f.is_audio_only);
        if is_audio {
            if let Some((stem, _)) = self.pending_file_name.rsplit_once('.') {
                self.pending_file_name = format!("{}.m4a", stem);
            }
            self.pending_category = "音乐 (Music)".to_string();
        } else if select_download_engine(&self.pending_url, None, DownloadEngineMode::Auto)
            == "ytdlp"
        {
            if let Some((stem, ext)) = self.pending_file_name.rsplit_once('.')
                && matches!(ext.to_ascii_lowercase().as_str(), "m4a" | "mp3" | "opus" | "bin")
            {
                self.pending_file_name = format!("{}.mp4", stem);
            }
            self.pending_category = "视频 (Video)".to_string();
        }
    }

    pub fn apply_pending_quality(
        &mut self,
        max_height: Option<u32>,
        format_id: Option<&str>,
        audio_only: bool,
        label_override: Option<&str>,
    ) {
        let fid = format_id.map(str::trim).filter(|s| !s.is_empty());
        let (mode, default_label) = if audio_only {
            ("audio".to_string(), "仅音频 (最佳音质)".to_string())
        } else if let Some(id) = fid {
            (format!("fmt:{}", id), format!("格式 #{}", id))
        } else if let Some(h) = max_height.filter(|&h| h >= 144) {
            (h.to_string(), format!("{}p", h))
        } else {
            ("best".to_string(), "最高画质 (自动最佳)".to_string())
        };
        let label = label_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or(default_label);
        self.set_pending_quality_mode(mode, label);
    }

    pub(crate) fn pending_media_intent(&self) -> Option<MediaIntent> {
        let is_ytdlp = self.pending_media_id.is_some()
            || select_download_engine(&self.pending_url, None, DownloadEngineMode::Auto) == "ytdlp";
        if !is_ytdlp {
            return None;
        }
        let mode = self.pending_quality_mode.as_str();
        if mode == "audio" {
            return Some(build_media_intent_from_selection(None, None, true));
        }
        if let Some(fid) = mode.strip_prefix("fmt:") {
            let is_audio = self
                .pending_probed_formats
                .iter()
                .find(|f| f.format_id == fid)
                .is_some_and(|f| f.is_audio_only);
            return Some(build_media_intent_from_selection(None, Some(fid), is_audio));
        }
        if let Ok(h) = mode.parse::<u32>() {
            return Some(build_media_intent_from_selection(Some(h), None, false));
        }
        Some(default_media_intent())
    }

    /// Confirms the download-info dialog. Creates a new task, or saves edits to an existing task.
    pub fn confirm_pending_download(&mut self) -> bool {
        self.dialog_error = None;
        if self.pending_url.trim().is_empty() && self.pending_task_id.is_none() {
            self.dialog_error = Some("下载地址为空，无法创建任务".to_string());
            return false;
        }
        if let Err(err) = sanitize_file_name(&self.pending_file_name) {
            self.dialog_error = Some(format!("{:?}: {}", err.code, err.message));
            return false;
        }
        let directory_ref = if self.pending_directory.trim().is_empty() {
            None
        } else {
            Some(self.pending_directory.trim().to_string())
        };

        if let Some(task_id) = self.pending_task_id.clone() {
            let Some(task) = self.coordinator.tasks.get_mut(&task_id) else {
                self.dialog_error = Some(format!("任务不存在: {}", task_id));
                return false;
            };
            task.output.file_name_hint = self.pending_file_name.clone();
            task.output.directory_ref = directory_ref;
            task.output.queue_id = Some(self.pending_queue_id.clone());
            task.category = infer_category_with_rules(
                &self.pending_file_name,
                task.media_intent.is_some(),
                &self.category_rules,
            );
            task.revision += 1;
            self.status_message = format!("下载信息已保存: {}", task_id);
            self.open_dialog = None;
            self.persist_state();
            return true;
        }

        let media_intent = self.pending_media_intent();
        let routed_engine = select_download_engine(
            &self.pending_url,
            media_intent.as_ref(),
            DownloadEngineMode::Auto,
        );
        let source = if matches!(routed_engine, "native_http" | "native_ftp") {
            SourceSpec::DirectHttp {
                url: self.pending_url.clone(),
                page_url: None,
                method: "GET".to_string(),
                replayability: Replayability::KnownReplayable,
                replayability_evidence_ref: Some("user_manual_add".to_string()),
            }
        } else {
            SourceSpec::PageUrl {
                url: self.pending_url.clone(),
                page_url: Some(self.pending_url.clone()),
                platform_media_id: self.pending_media_id.clone(),
            }
        };
        let output = OutputPolicy {
            directory_policy: if directory_ref.is_some() {
                DirectoryPolicy::UserSelected
            } else {
                DirectoryPolicy::CategoryDefault
            },
            file_name_hint: self.pending_file_name.clone(),
            directory_ref,
            queue_id: Some(self.pending_queue_id.clone()),
            collision: CollisionPolicy::Rename,
        };
        let caller = Self::ui_caller();
        let request_id = format!("ui-add-{}", Uuid::new_v4());
        let idempotency_key = format!("ui-add-url:{}", request_id);
        let response = self.coordinator.add_task(
            &caller,
            &request_id,
            &idempotency_key,
            &source,
            output,
            None,
            "default".to_string(),
            media_intent,
        );
        if let Some(err) = response.error {
            self.dialog_error = Some(format!("{:?}: {}", err.code, err.message));
            return false;
        }
        let task_id = response.task_id.unwrap_or_default();
        if let Some(rec) = self.coordinator.tasks.get_mut(&task_id) {
            let is_video_cat = rec.media_intent.as_ref().is_some_and(|m| m.kind != MediaKind::AudioOnly);
            rec.category = infer_category_with_rules(
                &self.pending_file_name,
                is_video_cat,
                &self.category_rules,
            );
            rec.referer = self.pending_referer.clone();
        }
        self.selected_task_ids = vec![task_id.clone()];
        self.last_task_id = Some(task_id.clone());
        self.push_log(
            LogLevel::Info,
            &task_id,
            format!("任务已创建: {}，引擎={}", self.pending_file_name, routed_engine),
        );
        if !self.add_url_history.contains(&self.pending_url) {
            self.add_url_history.push(self.pending_url.clone());
            if self.add_url_history.len() > 20 {
                self.add_url_history.remove(0);
            }
        }
        self.add_url_input.clear();

        if self.pending_start_now {
            let rev = self
                .coordinator
                .tasks
                .get(&task_id)
                .map(|task| task.revision)
                .unwrap_or(1);
            let request_id = format!("ui-start-{}", Uuid::new_v4());
            let start_response = self.coordinator.control_task(
                &caller,
                &request_id,
                &task_id,
                rev,
                ControlOp::Resume,
                now_epoch_ms(),
            );
            if let Some(error) = start_response.error {
                self.push_log(
                    LogLevel::Error,
                    &task_id,
                    format!("启动失败: {:?}: {}", error.code, error.message),
                );
            } else {
                self.queue_running = true;
                self.start_task_worker(&task_id);
                self.status_message = format!(
                    "任务已提交后台 worker: {} | {}",
                    task_id, self.pending_file_name
                );
            }
        } else {
            self.status_message =
                format!("任务已加入队列: {} | {}", task_id, self.pending_file_name);
        }
        self.open_dialog = None;
        self.persist_state();
        true
    }

    pub fn open_download_info_for_selected(&mut self) {
        let task_id = self
            .selected_task_ids
            .first()
            .cloned()
            .or_else(|| self.last_task_id.clone());
        let Some(task_id) = task_id else {
            self.status_message = "请先选择一个任务，再打开下载信息".to_string();
            return;
        };
        let Some(task) = self.coordinator.tasks.get(&task_id) else {
            self.status_message = format!("任务不存在: {}", task_id);
            return;
        };
        self.pending_task_id = Some(task_id.clone());
        self.pending_url = task.source_display.clone();
        self.pending_file_name = task.output.file_name_hint.clone();
        self.pending_directory = task.output.directory_ref.clone().unwrap_or_default();
        self.pending_queue_id = task
            .output
            .queue_id
            .clone()
            .unwrap_or_else(|| "main".to_string());
        self.pending_media_id = task.media_intent.as_ref().map(|_| task.task_id.clone());
        self.pending_start_now = false;
        self.dialog_error = None;
        self.open_dialog = Some(UiDialog::DownloadInfo);
        self.status_message = format!("已打开下载信息: {}", task_id);
    }

    pub fn control_selected(&mut self, op: ControlOp, label: &str) {
        if self.selected_task_ids.is_empty() {
            self.status_message = format!("请先选择任务，再执行“{}”", label);
            return;
        }
        if op == ControlOp::RemoveRecord {
            self.handle_delete_key(false, now_epoch_ms());
            return;
        }
        let caller = Self::ui_caller();
        let now = now_epoch_ms();
        let ids = self.selected_task_ids.clone();
        let mut changed = 0usize;
        for id in ids {
            let Some(rev) = self.coordinator.tasks.get(&id).map(|task| task.revision) else {
                continue;
            };
            let request_id = format!("ui-{}-{}", label, Uuid::new_v4());
            let response = self
                .coordinator
                .control_task(&caller, &request_id, &id, rev, op, now);
            if response.status != ResponseStatus::Error {
                changed += 1;
                if op == ControlOp::Resume || op == ControlOp::Retry {
                    self.start_task_worker(&id);
                } else if matches!(op, ControlOp::Pause | ControlOp::Cancel) {
                    self.worker.cancel(&id);
                }
            }
        }
        if changed > 0 {
            self.persist_state();
        }
        self.status_message = format!("{}: {} 个任务状态已更新", label, changed);
    }

    pub fn set_queue_running(&mut self, running: bool) {
        let caller = Self::ui_caller();
        let now = now_epoch_ms();
        let ids: Vec<String> = self
            .coordinator
            .tasks
            .values()
            .filter(|task| {
                if running {
                    task.state == TaskState::Queued
                } else {
                    matches!(
                        task.state,
                        TaskState::Running | TaskState::Resolving | TaskState::Finishing
                    )
                }
            })
            .map(|task| task.task_id.clone())
            .collect();
        let op = if running {
            ControlOp::Resume
        } else {
            ControlOp::Pause
        };
        let mut changed = 0usize;
        for id in ids {
            let Some(rev) = self.coordinator.tasks.get(&id).map(|task| task.revision) else {
                continue;
            };
            let request_id = format!("ui-queue-{}-{}", running, Uuid::new_v4());
            let response = self
                .coordinator
                .control_task(&caller, &request_id, &id, rev, op, now);
            if response.status != ResponseStatus::Error {
                changed += 1;
                if running {
                    self.start_task_worker(&id);
                } else {
                    self.worker.cancel(&id);
                }
            }
        }
        self.queue_running = running;
        if changed > 0 {
            self.persist_state();
        }
        self.status_message = format!(
            "{}: {} 个任务状态已更新",
            if running {
                "开始队列"
            } else {
                "停止队列"
            },
            changed
        );
    }

    /// Keyboard Delete triggers `RemoveRecord` only (never `DeleteFiles` unless explicitly confirmed with Shift+Delete).
    pub fn handle_delete_key(&mut self, shift_delete_files: bool, now_epoch_ms: u64) {
        let caller = Self::ui_caller();
        let ids = self.selected_task_ids.clone();
        let mut removed = 0usize;
        for id in ids {
            self.worker.cancel(&id);
            if let Some(rec) = self.coordinator.tasks.get(&id) {
                let rev = rec.revision;
                if shift_delete_files {
                    let _ = self.coordinator.control_task(
                        &caller,
                        "ui-del-files",
                        &id,
                        rev,
                        ControlOp::DeleteFiles,
                        now_epoch_ms,
                    );
                }
                let next_rev = self
                    .coordinator
                    .tasks
                    .get(&id)
                    .map(|r| r.revision)
                    .unwrap_or(rev);
                let response = self.coordinator.control_task(
                    &caller,
                    "ui-rm-rec",
                    &id,
                    next_rev,
                    ControlOp::RemoveRecord,
                    now_epoch_ms,
                );
                if response.status != ResponseStatus::Error {
                    removed += 1;
                }
            }
        }
        self.selected_task_ids.clear();
        if self
            .last_task_id
            .as_deref()
            .map(|id| !self.coordinator.tasks.contains_key(id))
            .unwrap_or(false)
        {
            self.last_task_id = None;
        }
        self.status_message = format!("已移除 {} 条任务记录（未删除下载文件）", removed);
        if removed > 0 {
            self.persist_state();
        }
    }

    pub fn sync_options_draft(&mut self) {
        self.options_dir_input = self
            .default_download_dir
            .clone()
            .unwrap_or_else(default_download_directory);
        let kbps = self.worker.global_rate_limit() / 1024;
        self.options_rate_limit_kbs = kbps.to_string();
        self.options_proxy_input = self.proxy_url.clone().unwrap_or_default();
        self.options_ytdlp_cookies_file = self.ytdlp_cookies_file.clone().unwrap_or_default();
        self.options_use_system_cjk_font = self.use_system_cjk_font;
        self.options_max_connections = self.default_max_connections.clamp(1, 16);
        self.options_network_mode = if self.network_mode == "proxy" {
            "manual".to_string()
        } else {
            self.network_mode.clone()
        };
        self.options_close_to_tray = self.close_to_tray;
        self.options_launch_at_startup = self.launch_at_startup;
        let normalized = normalize_category_rules(&self.category_rules);
        self.options_category_rules = EDITABLE_CATEGORIES
            .iter()
            .map(|&cat| {
                let list = normalized.get(cat).map(Vec::as_slice).unwrap_or(&[]);
                (cat.to_string(), format_extension_list(list))
            })
            .collect();
        self.options_notify_desktop = self.completion_action.notify_desktop;
        self.options_open_folder_on_complete = self.completion_action.open_folder_on_complete;
        self.options_shutdown_on_queue_complete = self.completion_action.shutdown_on_queue_complete;
        self.options_shutdown_countdown_secs =
            self.completion_action.shutdown_countdown_seconds.max(30).to_string();
        self.options_clipboard_monitor_enabled = self.clipboard_monitor_enabled;
        self.options_browser_auto_start_without_dialog = self.browser_auto_start_without_dialog;
    }

    pub fn set_clipboard_and_browser_options(
        &mut self,
        clipboard_monitor: bool,
        browser_auto_start: bool,
    ) {
        self.clipboard_monitor_enabled = clipboard_monitor;
        self.options_clipboard_monitor_enabled = clipboard_monitor;
        self.browser_auto_start_without_dialog = browser_auto_start;
        self.options_browser_auto_start_without_dialog = browser_auto_start;
        self.persist_state();
    }

    /// Brings the desktop window forward and pops up the DownloadInfo dialog pre-filled with `raw_url`.
    pub fn prompt_download_dialog(
        &mut self,
        raw_url: &str,
        filename_override: Option<&str>,
        out_dir_override: Option<&str>,
        source_label: Option<&str>,
    ) -> Result<serde_json::Value, ErrorDetail> {
        self.prompt_download_dialog_with_quality(
            raw_url,
            filename_override,
            out_dir_override,
            source_label,
            None,
            None,
            false,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prompt_download_dialog_with_quality(
        &mut self,
        raw_url: &str,
        filename_override: Option<&str>,
        out_dir_override: Option<&str>,
        source_label: Option<&str>,
        max_height: Option<u32>,
        format_id: Option<&str>,
        audio_only: bool,
        quality_label: Option<&str>,
        referer: Option<&str>,
    ) -> Result<serde_json::Value, ErrorDetail> {
        if !self.prepare_add_url_with_referer(raw_url, referer) {
            return Err(ErrorDetail {
                code: mdm_ipc::ErrorCode::InvalidRequest,
                message: self
                    .dialog_error
                    .clone()
                    .unwrap_or_else(|| "Invalid URL".to_string()),
                retryable: false,
                retry_after_ms: None,
            });
        }
        if let Some(name) = filename_override
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "download.bin")
        {
            sanitize_file_name(name)?;
            self.pending_file_name = name.to_string();
            let is_media = select_download_engine(raw_url, None, DownloadEngineMode::Auto) == "ytdlp";
            self.pending_category = infer_category_with_rules(
                name,
                is_media,
                &self.category_rules,
            );
        }
        if let Some(dir) = out_dir_override.map(str::trim).filter(|s| !s.is_empty()) {
            self.pending_directory = dir.to_string();
        }
        if max_height.is_some()
            || format_id.is_some_and(|s| !s.trim().is_empty())
            || audio_only
        {
            self.apply_pending_quality(max_height, format_id, audio_only, quality_label);
        }
        self.pending_prompt_source = source_label.map(str::to_string);
        self.pending_show_window = true;
        self.pending_hide_window = false;
        self.hidden_to_tray = false;
        self.status_message = format!(
            "已从{}捕获下载请求，请确认信息",
            self.pending_prompt_source.as_deref().unwrap_or("外部")
        );
        Ok(serde_json::json!({
            "prompted": true,
            "open_dialog": "DownloadInfo",
            "url_redacted": LogRedactor::redact_url(&self.pending_url),
            "filename": self.pending_file_name,
            "category": self.pending_category,
            "quality_mode": self.pending_quality_mode,
            "quality_label": self.pending_quality_label,
            "hidden_to_tray": false,
        }))
    }

    pub fn is_browser_bridge_registered(&self) -> bool {
        if cfg!(windows) {
            matches!(
                crate::autostart::query_native_host_registry_at(crate::autostart::CHROME_NMH_SUBKEY),
                Ok(Some(_))
            ) || matches!(
                crate::autostart::query_native_host_registry_at(crate::autostart::EDGE_NMH_SUBKEY),
                Ok(Some(_))
            )
        } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
            crate::autostart::native_host_manifest_paths(
                crate::autostart::TargetOs::current(),
                "chrome",
                &home,
                xdg.as_deref(),
            )
            .into_iter()
            .any(|(_, p)| p.is_file())
        } else {
            false
        }
    }

    pub fn extension_dir_path(&self) -> PathBuf {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let sibling = exe_dir.join("extension");
        if sibling.is_dir() {
            sibling
        } else {
            PathBuf::from("extension")
        }
    }

    pub fn open_extension_folder(&mut self) {
        let path = self.extension_dir_path();
        if let Err(err) = Self::spawn_os_open_path(&path, false, false) {
            self.browser_integration_status = Some((false, format!("打开扩展目录失败: {}", err)));
        } else {
            self.browser_integration_status =
                Some((true, format!("已打开扩展目录: {}", path.display())));
        }
    }

    /// Automatically registers the built-in fixed Chrome/Edge Extension ID on startup
    /// when `RUSTCATCH_DISABLE_REGISTRY_WRITES=1` is not set and `rustcatch-nmhost` sits
    /// beside the GUI executable.
    pub fn ensure_official_browser_bridge_registered(&mut self) {
        if crate::autostart::registry_writes_disabled() {
            return;
        }
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let nmhost_name = if cfg!(windows) {
            "rustcatch-nmhost.exe"
        } else {
            "rustcatch-nmhost"
        };
        if !exe_dir.join(nmhost_name).is_file() {
            return;
        }
        let extra = self.browser_extension_id.clone();
        self.install_browser_bridge_from_ui(&extra);
    }

    pub fn build_browser_bridge_manifest(&self, extension_id_raw: &str) -> serde_json::Value {
        let extra_ext_id = extension_id_raw.trim().trim_matches('/');
        let mut allowed_origins = vec![format!(
            "chrome-extension://{}/",
            crate::autostart::OFFICIAL_CHROME_EXTENSION_ID
        )];
        if !extra_ext_id.is_empty()
            && extra_ext_id != crate::autostart::OFFICIAL_CHROME_EXTENSION_ID
        {
            allowed_origins.push(format!("chrome-extension://{}/", extra_ext_id));
        }
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(std::path::Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."));
        let nmhost_name = if cfg!(windows) {
            "rustcatch-nmhost.exe"
        } else {
            "rustcatch-nmhost"
        };
        let nmhost_path =
            crate::autostart::strip_windows_verbatim_prefix(&exe_dir.join(nmhost_name));
        serde_json::json!({
            "name": "com.rustcatch.bridge",
            "description": "RustCatch Native Messaging Host Bridge",
            "path": nmhost_path.to_string_lossy(),
            "type": "stdio",
            "allowed_origins": allowed_origins
        })
    }

    pub fn install_browser_bridge_from_ui(&mut self, extension_id_raw: &str) {
        let extra_ext_id = extension_id_raw.trim().trim_matches('/');
        let manifest_json = self.build_browser_bridge_manifest(extra_ext_id);
        let data_dir = self
            .state_store
            .as_ref()
            .map(|s| s.root_dir().to_path_buf())
            .unwrap_or_else(crate::store::default_data_directory);
        if let Err(err) = std::fs::create_dir_all(&data_dir) {
            self.browser_integration_status = Some((false, format!("创建目录失败: {}", err)));
            return;
        }
        let manifest_path = data_dir.join("com.rustcatch.bridge.json");
        let body = serde_json::to_string_pretty(&manifest_json).unwrap_or_default();
        if let Err(err) = std::fs::write(&manifest_path, &body) {
            self.browser_integration_status = Some((false, format!("写入清单失败: {}", err)));
            return;
        }
        let abs_manifest = crate::autostart::strip_windows_verbatim_prefix(
            &std::fs::canonicalize(&manifest_path).unwrap_or(manifest_path),
        );

        if cfg!(windows) {
            for subkey in [
                crate::autostart::CHROME_NMH_SUBKEY,
                crate::autostart::EDGE_NMH_SUBKEY,
            ] {
                if let Err(err) =
                    crate::autostart::set_native_host_registry_at(subkey, Some(&abs_manifest))
                {
                    self.browser_integration_status =
                        Some((false, format!("注册表写入失败: {}", err)));
                    return;
                }
            }
        } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
            for (browser, target) in crate::autostart::native_host_manifest_paths(
                crate::autostart::TargetOs::current(),
                "all",
                &home,
                xdg.as_deref(),
            ) {
                if browser == "firefox" {
                    continue;
                }
                if let Some(parent) = target.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Err(err) = std::fs::write(&target, &body) {
                    self.browser_integration_status =
                        Some((false, format!("写入 {} 清单失败: {}", browser, err)));
                    return;
                }
            }
        }

        self.browser_extension_id = extra_ext_id.to_string();
        self.persist_state();
        self.browser_integration_status = Some((
            true,
            format!(
                "Chrome & Edge 桥接已自动注册（固定扩展 ID: {}，清单: {}）",
                crate::autostart::OFFICIAL_CHROME_EXTENSION_ID,
                abs_manifest.display()
            ),
        ));
    }

    pub fn uninstall_browser_bridge_from_ui(&mut self) {
        if cfg!(windows) {
            for subkey in [
                crate::autostart::CHROME_NMH_SUBKEY,
                crate::autostart::EDGE_NMH_SUBKEY,
            ] {
                if let Err(err) = crate::autostart::set_native_host_registry_at(subkey, None) {
                    self.browser_integration_status =
                        Some((false, format!("卸载失败: {}", err)));
                    return;
                }
            }
        }
        self.browser_integration_status = Some((true, "已移除 Chrome & Edge 桥接注册".to_string()));
    }

    pub fn apply_completion_action_draft(&mut self) {
        self.completion_action.notify_desktop = self.options_notify_desktop;
        self.completion_action.open_folder_on_complete = self.options_open_folder_on_complete;
        self.completion_action.shutdown_on_queue_complete =
            self.options_shutdown_on_queue_complete;
        let secs = self
            .options_shutdown_countdown_secs
            .trim()
            .parse::<u32>()
            .unwrap_or(60)
            .max(30);
        self.completion_action.shutdown_countdown_seconds = secs;
    }

    pub fn trigger_zip_preview(&mut self, url: String) {
        let trimmed = url.trim().to_string();
        if trimmed.is_empty() {
            self.zip_preview_error = Some("请输入远程 ZIP 文件 URL".to_string());
            return;
        }
        self.zip_preview_url_input = trimmed.clone();
        self.zip_preview_in_flight = true;
        self.zip_preview_error = None;
        self.zip_extract_status = None;
        self.zip_preview_rx = Some(self.worker.spawn_zip_preview(
            trimmed,
            self.network_mode.clone(),
            self.proxy_url.clone(),
            15_000,
        ));
    }

    pub fn trigger_zip_extract(&mut self, entry_name: String) {
        let url = self.zip_preview_url_input.trim().to_string();
        if url.is_empty() {
            self.zip_extract_status = Some((false, "请先预览远程 ZIP URL".to_string()));
            return;
        }
        let out_dir = PathBuf::from(
            self.default_download_dir
                .clone()
                .unwrap_or_else(default_download_directory),
        );
        self.zip_extract_in_flight = true;
        self.zip_extract_status = Some((true, format!("正在仅拉取条目 {} ...", entry_name)));
        self.zip_extract_rx = Some(self.worker.spawn_zip_extract(
            url,
            entry_name,
            out_dir,
            self.network_mode.clone(),
            self.proxy_url.clone(),
            30_000,
        ));
    }

    pub fn tick_shutdown_countdown(&mut self) -> bool {
        if !self.shutdown_countdown.active {
            return false;
        }
        let now = Instant::now();
        let should_step = self
            .last_countdown_tick
            .map(|prev| now.duration_since(prev) >= std::time::Duration::from_secs(1))
            .unwrap_or(true);
        if !should_step {
            return false;
        }
        self.last_countdown_tick = Some(now);
        if self.shutdown_countdown.tick_second() {
            match trigger_os_shutdown_if_allowed() {
                Ok(true) => {
                    self.push_log(LogLevel::Info, "scheduler", "倒计时结束，已执行系统关机");
                }
                Ok(false) => {
                    self.push_log(
                        LogLevel::Info,
                        "scheduler",
                        "倒计时结束（RUSTCATCH_DISABLE_SYSTEM_SHUTDOWN 已阻断真实关机）",
                    );
                }
                Err(err) => {
                    self.push_log(LogLevel::Error, "scheduler", err);
                }
            }
            return true;
        }
        false
    }

    pub fn cancel_shutdown_countdown(&mut self) {
        self.shutdown_countdown.cancel();
        self.last_countdown_tick = None;
        self.status_message = "已取消队列完成自动关机倒计时".to_string();
    }

    pub fn record_grabber_summary(&mut self, summary: GrabberRunSummary) {
        self.grabber_history.push(summary);
        if self.grabber_history.len() > 20 {
            let drain = self.grabber_history.len() - 20;
            self.grabber_history.drain(0..drain);
        }
        self.persist_state();
    }

    pub fn trigger_site_grab_from_wizard(&mut self) {
        let start_url = self.grabber_url_input.trim().to_string();
        if let Err(err) = mdm_engine::validate_grabber_url(&start_url, self.grabber_allow_lan) {
            self.grabber_error = Some(format!("{:?}: {}", err.code, err.message));
            return;
        }
        let out_dir = PathBuf::from(if self.grabber_out_dir_input.trim().is_empty() {
            default_download_directory()
        } else {
            self.grabber_out_dir_input.trim().to_string()
        });
        let max_pages = self
            .grabber_max_pages
            .trim()
            .parse::<usize>()
            .unwrap_or(100)
            .clamp(1, 500);
        let allowed_extensions = normalize_extension_list(&self.grabber_extensions_input);
        let project_id = format!("grab-{}", self.grabber_history.len() + 1);
        let req = GrabberRequest {
            project_id,
            start_url,
            output_dir: out_dir,
            same_site_only: self.grabber_same_site,
            max_depth: self.grabber_max_depth.min(5),
            max_pages,
            max_total_bytes: mdm_engine::MAX_GRABBER_TOTAL_BYTES,
            allowed_extensions,
            allow_explicit_lan: self.grabber_allow_lan,
            rewrite_offline_links: self.grabber_rewrite_offline,
            network_mode: self.network_mode.clone(),
            proxy_url: self.proxy_url.clone(),
            timeout_ms: 15_000,
        };
        self.grabber_in_flight = true;
        self.grabber_error = None;
        self.grabber_rx = Some(self.worker.spawn_site_grab(req));
    }

    pub fn add_sync_subscription(
        &mut self,
        raw_url: &str,
        target_path: &str,
        interval_minutes: u32,
    ) -> Result<SyncSubscription, String> {
        let trimmed_url = raw_url.trim();
        let parsed = url::Url::parse(trimmed_url).map_err(|_| "URL 格式无效".to_string())?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err("仅支持 http/https 周期同步地址".to_string());
        }
        let trimmed_target = target_path.trim();
        if trimmed_target.is_empty() {
            return Err("目标保存路径不能为空".to_string());
        }
        let mut idx = self.sync_subscriptions.len() + 1;
        let sync_id = loop {
            let candidate = format!("sync-{}", idx);
            if !self.sync_subscriptions.contains_key(&candidate) {
                break candidate;
            }
            idx += 1;
        };
        let sub = SyncSubscription {
            sync_id: sync_id.clone(),
            url: trimmed_url.to_string(),
            target_path: trimmed_target.to_string(),
            interval_minutes: interval_minutes.clamp(1, 10_080),
            enabled: true,
            last_validator: None,
            last_sha256: None,
            last_run_utc: None,
            last_outcome: None,
        };
        self.sync_subscriptions.insert(sync_id, sub.clone());
        self.persist_state();
        Ok(sub)
    }

    pub fn apply_sync_outcome(&mut self, outcome: &PeriodicSyncOutcome) {
        if let Some(sub) = self.sync_subscriptions.get_mut(&outcome.sync_id) {
            sub.last_run_utc = Some(chrono::Utc::now().to_rfc3339());
            sub.last_outcome = Some(format!("{:?}", outcome.action));
            if matches!(
                outcome.action,
                PeriodicSyncAction::InitialDownloaded | PeriodicSyncAction::UpdatedWithBackup
            ) {
                if outcome.new_validator.is_some() {
                    sub.last_validator = outcome.new_validator.clone();
                }
                if outcome.new_sha256.is_some() {
                    sub.last_sha256 = outcome.new_sha256.clone();
                }
            }
        }
        self.persist_state();
    }

    pub fn trigger_sync_run(&mut self, sync_id: String) {
        let Some(sub) = self.sync_subscriptions.get(&sync_id).cloned() else {
            self.sync_status = Some((false, format!("未找到同步订阅: {}", sync_id)));
            return;
        };
        self.sync_in_flight = true;
        self.sync_status = Some((true, format!("正在执行同步 {} ...", sync_id)));
        let req = PeriodicSyncRequest {
            sync_id: sub.sync_id,
            url: sub.url,
            target_path: PathBuf::from(&sub.target_path),
            last_validator: sub.last_validator,
            last_sha256: sub.last_sha256,
            network_mode: self.network_mode.clone(),
            proxy_url: self.proxy_url.clone(),
            timeout_ms: 15_000,
        };
        self.sync_rx = Some(self.worker.spawn_periodic_sync(req));
    }

    pub fn apply_category_rules_draft(&mut self) {
        let mut updated = BTreeMap::new();
        for &cat in &EDITABLE_CATEGORIES {
            let raw = self
                .options_category_rules
                .get(cat)
                .map(String::as_str)
                .unwrap_or("");
            updated.insert(cat.to_string(), normalize_extension_list(raw));
        }
        self.category_rules = normalize_category_rules(&updated);
    }

    pub fn reset_category_rules_draft_to_default(&mut self) {
        let defaults = default_category_rules();
        for &cat in &EDITABLE_CATEGORIES {
            let list = defaults.get(cat).map(Vec::as_slice).unwrap_or(&[]);
            self.options_category_rules
                .insert(cat.to_string(), format_extension_list(list));
        }
    }

    pub fn trigger_proxy_connectivity_test(
        &mut self,
        mode: String,
        proxy_url: Option<String>,
        target_url: String,
    ) {
        self.proxy_test_in_flight = true;
        self.proxy_test_status = Some((true, "正在测试连通性...".to_string()));
        let cleaned_proxy = proxy_url
            .map(|p| p.trim().to_string())
            .filter(|s| !s.is_empty());
        let cleaned_target = if target_url.trim().is_empty() {
            mdm_engine::DEFAULT_CONNECTIVITY_TEST_URL.to_string()
        } else {
            target_url.trim().to_string()
        };
        self.proxy_test_rx = Some(self.worker.spawn_network_test(
            mode,
            cleaned_proxy,
            cleaned_target,
            5000,
        ));
    }

    pub fn apply_options(
        &mut self,
        default_download_dir: Option<String>,
        default_max_connections: u8,
        global_rate_limit_bps: u64,
        network_mode: String,
        proxy_url: Option<String>,
        close_to_tray: bool,
        use_system_cjk_font: bool,
        launch_at_startup: bool,
    ) {
        self.default_download_dir = default_download_dir.and_then(|d| {
            let trimmed = d.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });
        self.default_max_connections = default_max_connections.clamp(1, 16);
        self.worker.set_global_rate_limit(global_rate_limit_bps);
        self.network_mode = match network_mode.trim() {
            "direct" | "manual" | "system" => network_mode.trim().to_string(),
            "proxy" => "manual".to_string(),
            _ => "system".to_string(),
        };
        self.proxy_url = proxy_url.and_then(|p| {
            let trimmed = p.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });
        self.close_to_tray = close_to_tray;
        self.use_system_cjk_font = use_system_cjk_font;
        let startup_changed = self.launch_at_startup != launch_at_startup;
        self.launch_at_startup = launch_at_startup;
        let mut startup_err: Option<String> = None;
        if self.state_store.is_some() && startup_changed {
            if let Err(err) = crate::autostart::apply_os_autostart(launch_at_startup) {
                self.log_store.append_daemon("error", "autostart", &err);
                startup_err = Some(err);
            }
        }
        self.sync_options_draft();
        self.persist_state();
        if let Some(err) = startup_err {
            self.status_message = format!("部分设置已保存，但开机自启配置失败: {}", err);
        } else {
            self.status_message = format!(
                "设置已保存：连接数={}, 全局限速={}, 模式={}, 生僻字回退={}, 开机自启={}",
                self.default_max_connections,
                if global_rate_limit_bps == 0 {
                    "不限".to_string()
                } else {
                    crate::theme::format_speed(global_rate_limit_bps)
                },
                self.network_mode,
                if self.use_system_cjk_font { "开" } else { "关" },
                if self.launch_at_startup { "开" } else { "关" }
            );
        }
    }

    pub fn set_ytdlp_cookies_file(&mut self, raw: Option<String>) {
        self.ytdlp_cookies_file = raw.and_then(|s| {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });
        self.options_ytdlp_cookies_file = self.ytdlp_cookies_file.clone().unwrap_or_default();
        self.persist_state();
    }

    pub fn attach_system_tray(&mut self, wake_cb: Option<Arc<dyn Fn() + Send + Sync>>) {
        if self.tray_handle.is_some() {
            return;
        }
        match crate::tray::SystemTrayHandle::start(wake_cb) {
            Ok((handle, rx)) => {
                self.log_store
                    .append_daemon("info", "tray", handle.status_note());
                self.tray_handle = Some(handle);
                self.tray_rx = Some(rx);
            }
            Err(err) => {
                self.log_store.append_daemon("error", "tray", &err);
            }
        }
    }

    pub fn drain_tray_events(&mut self) -> Vec<crate::tray::TrayEvent> {
        let Some(ref rx) = self.tray_rx else {
            return Vec::new();
        };
        let mut events = Vec::new();
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
        events
    }

    pub fn open_selected_task_file(&mut self, reveal: bool) {
        let Some(task_id) = self.selected_task_ids.first().cloned() else {
            self.status_message = "请先选择一个任务".to_string();
            return;
        };
        let Some(task) = self.coordinator.tasks.get(&task_id) else {
            return;
        };
        let artifact = task.owned_artifact_paths.last().map(PathBuf::from);
        let fallback_dir = task.output.directory_ref.as_deref().map(PathBuf::from);

        let target = if let Some(ref file_path) = artifact {
            if file_path.exists() {
                Some((file_path.clone(), true))
            } else if reveal {
                fallback_dir.filter(|d| d.exists()).map(|d| (d, false))
            } else {
                None
            }
        } else if reveal {
            fallback_dir.filter(|d| d.exists()).map(|d| (d, false))
        } else {
            None
        };

        let Some((path, is_file)) = target else {
            self.status_message = "目标文件或目录不存在（可能尚未下载完成或已被移动）".to_string();
            return;
        };

        if let Err(err) = Self::spawn_os_open_path(&path, reveal, is_file) {
            self.status_message = format!("打开失败: {}", err);
        }
    }

    pub(crate) fn spawn_os_open_path(
        path: &std::path::Path,
        reveal: bool,
        is_file: bool,
    ) -> std::io::Result<std::process::Child> {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            if reveal && is_file {
                std::process::Command::new("explorer")
                    .raw_arg(crate::autostart::format_windows_explorer_select_arg(path))
                    .spawn()
            } else if reveal || !is_file {
                std::process::Command::new("explorer")
                    .arg(crate::autostart::normalize_windows_shell_path(path))
                    .spawn()
            } else {
                std::process::Command::new("cmd")
                    .args(["/C", "start", ""])
                    .arg(crate::autostart::normalize_windows_shell_path(path))
                    .creation_flags(0x0800_0000)
                    .spawn()
            }
        }
        #[cfg(target_os = "macos")]
        {
            let mut cmd = std::process::Command::new("open");
            if reveal && is_file {
                cmd.arg("-R");
            }
            cmd.arg(path).spawn()
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let open_path = if reveal && is_file {
                path.parent().unwrap_or(path)
            } else {
                path
            };
            std::process::Command::new("xdg-open").arg(open_path).spawn()
        }
    }

    pub fn apply_action(&mut self, action: AppAction) {
        match action {
            AppAction::OpenAddUrl => {
                self.dialog_error = None;
                self.open_dialog = Some(UiDialog::AddUrl);
                self.status_message = "已打开“添加地址”窗口".to_string();
            }
            AppAction::PrepareAddUrl(url) => {
                if !self.prepare_add_url(&url) {
                    self.open_dialog = Some(UiDialog::AddUrl);
                }
            }
            AppAction::OpenDownloadInfo => self.open_download_info_for_selected(),
            AppAction::StartQueue => self.set_queue_running(true),
            AppAction::StopQueue => self.set_queue_running(false),
            AppAction::ResumeSelected => self.control_selected(ControlOp::Resume, "恢复"),
            AppAction::StopSelected => self.control_selected(ControlOp::Pause, "停止"),
            AppAction::RemoveSelected => self.control_selected(ControlOp::RemoveRecord, "移除记录"),
            AppAction::DeleteSelectedFiles => {
                self.status_message = "删除文件需要显式二次确认；此入口不直接删除文件".to_string();
            }
            AppAction::OpenSelectedFile => self.open_selected_task_file(false),
            AppAction::RevealSelectedFile => self.open_selected_task_file(true),
            AppAction::OpenOptions => {
                self.sync_options_draft();
                self.open_dialog = Some(UiDialog::Options);
                self.status_message = "已打开“选项”窗口".to_string();
            }
            AppAction::OpenScheduler => {
                self.open_dialog = Some(UiDialog::QueueScheduler);
                self.status_message = "已打开“计划任务/队列”窗口".to_string();
            }
            AppAction::OpenGrabber => {
                self.open_dialog = Some(UiDialog::SiteGrabber);
                self.status_message = "已打开“站点抓取”窗口".to_string();
            }
            AppAction::OpenZipPreview => {
                self.zip_preview_error = None;
                self.open_dialog = Some(UiDialog::ZipPreview);
                self.status_message = "已打开“远程 ZIP 预览”窗口".to_string();
            }
            AppAction::OpenBrowserIntegration => {
                self.open_dialog = Some(UiDialog::BrowserIntegration);
                self.status_message = "已打开“浏览器集成”向导窗口".to_string();
            }
            AppAction::OpenTaskLog => {
                self.open_dialog = Some(UiDialog::TaskLog);
                self.status_message = format!("已打开任务日志，共 {} 行", self.log_lines.len());
            }
            AppAction::ClearLog => {
                self.log_lines.clear();
                self.status_message = "任务日志已清空".to_string();
            }
            AppAction::OpenAbout => {
                self.open_dialog = Some(UiDialog::About);
                self.status_message = "已打开“关于”窗口".to_string();
            }
            AppAction::CloseDialog => {
                self.open_dialog = None;
                self.dialog_error = None;
            }
            AppAction::SelectCategory(category) => {
                self.selected_category = category.clone();
                self.status_message = format!("当前分类: {}", category);
            }
        }
    }
}
