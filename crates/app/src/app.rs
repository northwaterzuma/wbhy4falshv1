use crate::table_view::{
    build_sorted_visible_ids, compute_category_counts, paint_task_progress_canvas, show_task_table,
};
use crate::theme::format_speed;
use crate::ui::{AppAction, LogLevel, RustCatchDesktopApp, UiDialog, compute_toolbar_states};
use mdm_ipc::TaskSnapshot;
use std::time::Duration;

impl eframe::App for RustCatchDesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_worker_events();
        self.poll_pending_format_probe();
        if self.drain_ipc_requests() {
            self.force_quit = true;
            self.persist_state();
            if let Some(ref mut tray) = self.tray_handle {
                tray.shutdown();
            }
            self.ipc_server = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        for ev in self.drain_tray_events() {
            match ev {
                crate::tray::TrayEvent::ShowWindow => {
                    self.pending_show_window = true;
                    self.hidden_to_tray = false;
                }
                crate::tray::TrayEvent::StartQueue => self.apply_action(AppAction::StartQueue),
                crate::tray::TrayEvent::StopQueue => self.apply_action(AppAction::StopQueue),
                crate::tray::TrayEvent::Quit => {
                    self.force_quit = true;
                    self.persist_state();
                    if let Some(ref mut tray) = self.tray_handle {
                        tray.shutdown();
                    }
                    self.ipc_server = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        if self.pending_show_window {
            self.pending_show_window = false;
            self.hidden_to_tray = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        } else if self.pending_hide_window {
            self.pending_hide_window = false;
            self.hidden_to_tray = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.close_to_tray
            && !self.force_quit
            && self.tray_handle.as_ref().is_some_and(|t| t.is_active())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.hidden_to_tray = true;
            self.status_message = "已最小化到系统托盘后台运行".to_string();
        }
        let desired_cjk =
            self.use_system_cjk_font || crate::fonts::env_requests_system_cjk_font();
        if desired_cjk != self.fonts_applied_system_cjk {
            crate::fonts::install_chinese_font_with_option(ctx, desired_cjk);
            self.fonts_applied_system_cjk = desired_cjk;
        }
        let mut action: Option<AppAction> = None;
        let _ = self.tick_shutdown_countdown();
        if self.shutdown_countdown.active {
            ctx.request_repaint_after(Duration::from_secs(1));
        }

        egui::TopBottomPanel::top("idm_menu_and_toolbar").show(ctx, |ui| {
            if self.shutdown_countdown.active {
                ui.horizontal(|ui| {
                    ui.colored_label(
                        egui::Color32::from_rgb(190, 40, 40),
                        format!(
                            "队列全部完成后将在 {} 秒后自动关机",
                            self.shutdown_countdown.remaining_seconds
                        ),
                    );
                    if ui.button("立即取消关机").clicked() {
                        self.cancel_shutdown_countdown();
                    }
                });
                ui.separator();
            }
            ui.horizontal(|ui| {
                ui.menu_button("任务(T)", |ui| {
                    if ui.button("添加地址... (Ctrl+N)").clicked() {
                        action = Some(AppAction::OpenAddUrl);
                    }
                    if ui.button("下载信息...").clicked() {
                        action = Some(AppAction::OpenDownloadInfo);
                    }
                    if ui.button("远程 ZIP 预览...").clicked() {
                        action = Some(AppAction::OpenZipPreview);
                    }
                    if ui.button("站点抓取 (Site Grabber)...").clicked() {
                        action = Some(AppAction::OpenGrabber);
                    }
                    if ui.button("浏览器集成...").clicked() {
                        action = Some(AppAction::OpenBrowserIntegration);
                    }
                    ui.separator();
                    if ui.button("开始队列").clicked() {
                        action = Some(AppAction::StartQueue);
                    }
                    if ui.button("停止队列").clicked() {
                        action = Some(AppAction::StopQueue);
                    }
                });
                ui.menu_button("文件(F)", |ui| {
                    if ui.button("新建下载任务").clicked() {
                        action = Some(AppAction::OpenAddUrl);
                    }
                    if ui.button("打开下载信息").clicked() {
                        action = Some(AppAction::OpenDownloadInfo);
                    }
                    ui.separator();
                    if ui.button("移除任务记录").clicked() {
                        action = Some(AppAction::RemoveSelected);
                    }
                    ui.separator();
                    if ui.button("退出 RustCatch").clicked() {
                        self.force_quit = true;
                        self.persist_state();
                        if let Some(ref mut tray) = self.tray_handle {
                            tray.shutdown();
                        }
                        self.ipc_server = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("下载(D)", |ui| {
                    if ui.button("恢复 (Resume)").clicked() {
                        action = Some(AppAction::ResumeSelected);
                    }
                    if ui.button("停止 (Stop)").clicked() {
                        action = Some(AppAction::StopSelected);
                    }
                    ui.separator();
                    if ui.button("计划任务 / 队列").clicked() {
                        action = Some(AppAction::OpenScheduler);
                    }
                });
                ui.menu_button("查看(V)", |ui| {
                    if ui.button("所有下载").clicked() {
                        action = Some(AppAction::SelectCategory(
                            "所有下载 (All Downloads)".to_string(),
                        ));
                    }
                    if ui.button("未完成").clicked() {
                        action = Some(AppAction::SelectCategory("未完成 (Unfinished)".to_string()));
                    }
                    if ui.button("已完成").clicked() {
                        action = Some(AppAction::SelectCategory("已完成 (Finished)".to_string()));
                    }
                    if ui.button("视频").clicked() {
                        action = Some(AppAction::SelectCategory("视频 (Video)".to_string()));
                    }
                    ui.separator();
                    if ui.button("任务日志").clicked() {
                        action = Some(AppAction::OpenTaskLog);
                    }
                });
                ui.menu_button("设置(S)", |ui| {
                    if ui.button("下载目录与常规选项...").clicked() {
                        action = Some(AppAction::OpenOptions);
                    }
                    if ui.button("浏览器集成 (Chrome / Edge)...").clicked() {
                        action = Some(AppAction::OpenBrowserIntegration);
                    }
                    ui.separator();
                    if ui.button("网络与代理设置...").clicked() {
                        action = Some(AppAction::OpenOptions);
                    }
                    if ui.button("文件分类规则...").clicked() {
                        action = Some(AppAction::OpenOptions);
                    }
                });
                ui.menu_button("帮助(H)", |ui| {
                    if ui.button("关于 RustCatch").clicked() {
                        action = Some(AppAction::OpenAbout);
                    }
                });
                ui.separator();
                ui.label(format!(
                    "队列: {}",
                    if self.queue_running {
                        "运行中"
                    } else {
                        "已停止"
                    }
                ));
            });
            ui.separator();

            let selected: Vec<TaskSnapshot> = self
                .selected_task_ids
                .iter()
                .filter_map(|id| {
                    self.coordinator
                        .tasks
                        .get(id)
                        .map(|task| task.to_snapshot())
                })
                .collect();
            let any_running = self.coordinator.tasks.values().any(|task| {
                matches!(
                    task.state,
                    mdm_ipc::TaskState::Running
                        | mdm_ipc::TaskState::Resolving
                        | mdm_ipc::TaskState::Finishing
                )
            });
            let states = compute_toolbar_states(&selected, any_running);

            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.add_url_input)
                        .desired_width(280.0)
                        .hint_text("输入下载直链或视频页面地址"),
                );
                if !self.add_url_input.is_empty()
                    && ui
                        .small_button("×")
                        .on_hover_text("清空地址栏")
                        .clicked()
                {
                    self.add_url_input.clear();
                }
                if ui
                    .add_enabled(states.can_add, egui::Button::new("添加地址 (Add URL)"))
                    .clicked()
                {
                    let typed_url = self.add_url_input.trim().to_string();
                    action = Some(if typed_url.is_empty() {
                        AppAction::OpenAddUrl
                    } else {
                        AppAction::PrepareAddUrl(typed_url)
                    });
                }
                if ui
                    .add_enabled(states.can_resume, egui::Button::new("恢复 (Resume)"))
                    .clicked()
                {
                    action = Some(AppAction::ResumeSelected);
                }
                if ui
                    .add_enabled(states.can_stop, egui::Button::new("停止 (Stop)"))
                    .clicked()
                {
                    action = Some(AppAction::StopSelected);
                }
                if ui
                    .add_enabled(
                        states.can_delete_record,
                        egui::Button::new("删除记录 (Delete)"),
                    )
                    .clicked()
                {
                    action = Some(AppAction::RemoveSelected);
                }
                ui.separator();
                if ui
                    .add_enabled(states.can_open_options, egui::Button::new("选项"))
                    .clicked()
                {
                    action = Some(AppAction::OpenOptions);
                }
                if ui.button("浏览器集成").clicked() {
                    action = Some(AppAction::OpenBrowserIntegration);
                }
                if ui
                    .add_enabled(states.can_open_scheduler, egui::Button::new("计划任务"))
                    .clicked()
                {
                    action = Some(AppAction::OpenScheduler);
                }
                if ui
                    .add_enabled(states.can_start_queue, egui::Button::new("开始队列"))
                    .clicked()
                {
                    action = Some(AppAction::StartQueue);
                }
                if ui
                    .add_enabled(states.can_stop_queue, egui::Button::new("停止队列"))
                    .clicked()
                {
                    action = Some(AppAction::StopQueue);
                }
                if ui.button("日志").clicked() {
                    action = Some(AppAction::OpenTaskLog);
                }
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut self.table_state.search_query)
                        .desired_width(140.0)
                        .hint_text("搜索文件名/地址"),
                );
                if !self.table_state.search_query.is_empty() && ui.small_button("×").clicked() {
                    self.table_state.search_query.clear();
                }
            });
        });

        let cat_counts = compute_category_counts(&self.coordinator.tasks);
        egui::SidePanel::left("idm_category_tree")
            .exact_width(185.0)
            .show(ctx, |ui| {
                ui.heading("分类 (Categories)");
                ui.add_space(4.0);
                for category in [
                    "所有下载 (All Downloads)",
                    "未完成 (Unfinished)",
                    "已完成 (Finished)",
                    "视频 (Video)",
                    "音乐 (Music)",
                    "压缩包 (Compressed)",
                    "文档 (Documents)",
                    "程序 (Programs)",
                    "主队列 (Main Queue)",
                    "同步队列 (Sync Queue)",
                ] {
                    let count = cat_counts.for_category(category);
                    let label = format!("{} ({})", category, count);
                    if ui
                        .selectable_label(self.selected_category == category, label)
                        .clicked()
                    {
                        action = Some(AppAction::SelectCategory(category.to_string()));
                    }
                }
            });

        let (active_count, total_speed) = self.coordinator.tasks.values().fold(
            (0usize, 0u64),
            |(cnt, spd), task| {
                if matches!(
                    task.state,
                    mdm_ipc::TaskState::Running
                        | mdm_ipc::TaskState::Resolving
                        | mdm_ipc::TaskState::Finishing
                ) {
                    (cnt + 1, spd.saturating_add(task.speed_bps))
                } else {
                    (cnt, spd)
                }
            },
        );
        let global_limit = self.worker.global_rate_limit();
        let tray_tip = if active_count > 0 {
            format!(
                "RustCatch - 活跃: {} | 速度: {}",
                active_count,
                format_speed(total_speed)
            )
        } else {
            format!("RustCatch - 就绪 ({} 个任务)", self.coordinator.tasks.len())
        };
        if tray_tip != self.last_tray_tip {
            self.last_tray_tip = tray_tip.clone();
            if let Some(ref tray) = self.tray_handle {
                tray.update_tooltip(&tray_tip);
            }
        }

        egui::TopBottomPanel::bottom("idm_status_bar")
            .exact_height(24.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&self.status_message);
                    ui.separator();
                    ui.monospace(format!("总速度: {}", format_speed(total_speed)));
                    if global_limit > 0 {
                        ui.separator();
                        ui.monospace(format!("限速: {}", format_speed(global_limit)));
                    }
                    ui.separator();
                    ui.label(format!(
                        "活跃: {} / 总计: {}",
                        active_count,
                        self.coordinator.tasks.len()
                    ));
                    if let Some(last) = self.log_lines.last() {
                        ui.separator();
                        ui.label(format!("最近日志 {}: {}", last.time, last.message));
                    }
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(table_action) = show_task_table(
                ui,
                &self.coordinator.tasks,
                &self.selected_category,
                &mut self.selected_task_ids,
                &mut self.table_state,
            ) {
                action = Some(table_action);
            }
        });

        if action.is_none() && !ctx.wants_keyboard_input() {
            let (ctrl_n, del_key, ctrl_a, esc_key) = ctx.input(|i| {
                (
                    i.modifiers.command && i.key_pressed(egui::Key::N),
                    i.key_pressed(egui::Key::Delete),
                    i.modifiers.command && i.key_pressed(egui::Key::A),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if ctrl_n {
                action = Some(AppAction::OpenAddUrl);
            } else if del_key && !self.selected_task_ids.is_empty() {
                action = Some(AppAction::RemoveSelected);
            } else if ctrl_a {
                self.selected_task_ids = build_sorted_visible_ids(
                    &self.coordinator.tasks,
                    &self.selected_category,
                    &self.table_state.search_query,
                    self.table_state.sort_column,
                    self.table_state.sort_direction,
                );
            } else if esc_key && self.open_dialog.is_some() {
                action = Some(AppAction::CloseDialog);
            }
        }

        if let Some(action) = action {
            self.apply_action(action);
        }
        self.show_dialogs(ctx);

        if active_count > 0 {
            ctx.request_repaint_after(Duration::from_millis(1000));
        }
    }
}

impl RustCatchDesktopApp {
    fn show_dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.open_dialog.take() else {
            return;
        };
        let reopen = dialog.clone();
        let mut keep_open = true;
        let mut next_dialog: Option<UiDialog> = None;

        match dialog {
            UiDialog::AddUrl => {
                let mut url = self.add_url_input.clone();
                let error = self.dialog_error.clone().unwrap_or_default();
                let mut submit = false;
                let mut cancel = false;
                egui::Window::new("添加地址 (Add URL)")
                    .open(&mut keep_open)
                    .resizable(false)
                    .default_width(560.0)
                    .show(ctx, |ui| {
                        ui.label("输入 HTTP/HTTPS 直链或视频页面地址（支持 YouTube watch / shorts / youtu.be）");
                        ui.text_edit_singleline(&mut url);
                        if !error.is_empty() {
                            ui.colored_label(egui::Color32::from_rgb(200, 40, 40), &error);
                        }
                        if !self.add_url_history.is_empty() {
                            ui.separator();
                            ui.label("历史地址：");
                            for item in self.add_url_history.iter().rev().take(5) {
                                ui.label(item);
                            }
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("下一步 (Next)").clicked() {
                                submit = true;
                            }
                            if ui.button("取消").clicked() {
                                cancel = true;
                            }
                        });
                    });
                self.add_url_input = url;
                self.dialog_error = if error.is_empty() { None } else { Some(error) };
                if submit {
                    let submitted_url = self.add_url_input.clone();
                    if self.prepare_add_url(&submitted_url) {
                        next_dialog = Some(UiDialog::DownloadInfo);
                    } else {
                        next_dialog = Some(UiDialog::AddUrl);
                    }
                } else if cancel {
                    keep_open = false;
                    self.dialog_error = None;
                    self.status_message = "已取消添加地址".to_string();
                }
            }
            UiDialog::DownloadInfo => {
                let pending_url = self.pending_url.clone();
                let pending_error = self.dialog_error.clone().unwrap_or_default();
                let mut file_name = self.pending_file_name.clone();
                let mut directory = self.pending_directory.clone();
                let mut category = self.pending_category.clone();
                let mut queue_id = self.pending_queue_id.clone();
                let mut start_now = self.pending_start_now;
                let error = pending_error;
                let mut submit = false;
                let mut cancel = false;
                let detail_lines = self
                    .pending_task_id
                    .as_ref()
                    .and_then(|task_id| self.coordinator.tasks.get(task_id))
                    .map(|task| {
                        vec![
                            format!("任务 ID: {}", task.task_id),
                            format!("状态: {:?} / 阶段: {:?}", task.state, task.phase),
                            format!("已接收字节: {} B", task.bytes_received),
                            format!(
                                "attempt: {}",
                                task.attempt_id.clone().unwrap_or_else(|| "无".to_string())
                            ),
                            format!(
                                "错误码: {}",
                                task.error_code.clone().unwrap_or_else(|| "无".to_string())
                            ),
                            format!(
                                "原因: {}",
                                task.reason.clone().unwrap_or_else(|| "无".to_string())
                            ),
                        ]
                    })
                    .unwrap_or_else(|| {
                        vec!["任务尚未创建；点击“确定”后会显示实时状态。".to_string()]
                    });
                let categories = [
                    "所有下载 (All Downloads)",
                    "未完成 (Unfinished)",
                    "已完成 (Finished)",
                    "视频 (Video)",
                    "音乐 (Music)",
                    "压缩包 (Compressed)",
                    "文档 (Documents)",
                    "程序 (Programs)",
                ];
                egui::Window::new("下载信息 (Download Info)")
                    .open(&mut keep_open)
                    .resizable(false)
                    .default_width(560.0)
                    .show(ctx, |ui| {
                        if let Some(task_id) = self.pending_task_id.as_ref()
                            && let Some(task) = self.coordinator.tasks.get(task_id)
                        {
                            paint_task_progress_canvas(
                                ui,
                                task,
                                self.table_state.speed_history.get(task_id),
                            );
                            ui.add_space(6.0);
                        }
                        ui.label("地址");
                        ui.label(&pending_url);
                        if let Some(src) = self.pending_prompt_source.as_deref() {
                            ui.colored_label(
                                egui::Color32::from_rgb(20, 100, 190),
                                format!(
                                    "已从{}自动捕获，按 Enter 或点击“确定”立即开始下载",
                                    src
                                ),
                            );
                        }
                        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                            submit = true;
                        }
                        ui.separator();
                        ui.label("当前状态");
                        for line in &detail_lines {
                            ui.label(line);
                        }
                        ui.separator();
                        let mut next_quality_sel: Option<(String, String)> = None;
                        let mut trigger_probe = false;
                        if self.pending_task_id.is_none()
                            && crate::runner::select_download_engine(
                                &pending_url,
                                None,
                                crate::runner::DownloadEngineMode::Auto,
                            ) == "ytdlp"
                        {
                            let cur_mode = self.pending_quality_mode.clone();
                            let cur_label = self.pending_quality_label.clone();
                            let probed = self.pending_probed_formats.clone();
                            ui.horizontal(|ui| {
                                ui.label("画质 / 分辨率");
                                egui::ComboBox::from_id_salt("download_info_quality_combo")
                                    .selected_text(&cur_label)
                                    .width(260.0)
                                    .show_ui(ui, |ui| {
                                        let best_lbl = "最高画质 (自动最佳)".to_string();
                                        if ui
                                            .selectable_label(cur_mode == "best", &best_lbl)
                                            .clicked()
                                        {
                                            next_quality_sel =
                                                Some(("best".to_string(), best_lbl));
                                        }
                                        if !probed.is_empty() {
                                            ui.separator();
                                            for opt in &probed {
                                                let mode = format!("fmt:{}", opt.format_id);
                                                if ui
                                                    .selectable_label(
                                                        cur_mode == mode,
                                                        &opt.label,
                                                    )
                                                    .clicked()
                                                {
                                                    next_quality_sel =
                                                        Some((mode, opt.label.clone()));
                                                }
                                            }
                                        }
                                        ui.separator();
                                        for (mode, lbl) in [
                                            ("2160", "4K (2160p 上限)"),
                                            ("1440", "2K (1440p 上限)"),
                                            ("1080", "1080p Full HD 上限"),
                                            ("720", "720p HD 上限"),
                                            ("480", "480p 标清上限"),
                                            ("360", "360p 流畅上限"),
                                            ("audio", "仅音频 (最佳音质)"),
                                        ] {
                                            if ui
                                                .selectable_label(cur_mode == mode, lbl)
                                                .clicked()
                                            {
                                                next_quality_sel = Some((
                                                    mode.to_string(),
                                                    lbl.to_string(),
                                                ));
                                            }
                                        }
                                    });
                                if ui
                                    .add_enabled(
                                        !self.pending_format_probe_in_flight,
                                        egui::Button::new("探测分辨率"),
                                    )
                                    .clicked()
                                {
                                    trigger_probe = true;
                                }
                            });
                            if self.pending_format_probe_in_flight {
                                ui.colored_label(
                                    egui::Color32::from_rgb(20, 100, 190),
                                    "正在后台探测网站可用清晰度（不影响现在直接点确定）...",
                                );
                            } else if !self.pending_probed_formats.is_empty() {
                                ui.colored_label(
                                    egui::Color32::from_rgb(30, 126, 52),
                                    format!(
                                        "已从站点获取 {} 档清晰度（下拉可精确点选）",
                                        self.pending_probed_formats.len()
                                    ),
                                );
                            } else if let Some(ref probe_err) = self.pending_format_probe_error {
                                ui.colored_label(
                                    egui::Color32::from_rgb(160, 100, 20),
                                    format!("探测提示（仍可用上方预设分辨率）: {}", probe_err),
                                );
                            }
                        }
                        ui.horizontal(|ui| {
                            ui.label("文件名");
                            ui.text_edit_singleline(&mut file_name);
                        });
                        if let Some((q_mode, q_label)) = next_quality_sel {
                            self.set_pending_quality_mode(q_mode, q_label);
                            file_name = self.pending_file_name.clone();
                            category = self.pending_category.clone();
                        }
                        if trigger_probe {
                            self.start_pending_format_probe();
                        }
                        ui.horizontal(|ui| {
                            ui.label("保存目录");
                            ui.text_edit_singleline(&mut directory);
                        });
                        egui::ComboBox::from_label("分类")
                            .selected_text(&category)
                            .show_ui(ui, |ui| {
                                for item in categories {
                                    ui.selectable_value(&mut category, item.to_string(), item);
                                }
                            });
                        egui::ComboBox::from_label("队列")
                            .selected_text(&queue_id)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut queue_id, "main".to_string(), "main");
                                ui.selectable_value(&mut queue_id, "sync".to_string(), "sync");
                            });
                        ui.checkbox(&mut start_now, "立即下载");
                        if !error.is_empty() {
                            ui.colored_label(egui::Color32::from_rgb(200, 40, 40), &error);
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("确定 (OK)").clicked() {
                                submit = true;
                            }
                            if ui.button("取消").clicked() {
                                cancel = true;
                            }
                        });
                    });
                self.pending_file_name = file_name;
                self.pending_directory = directory;
                self.pending_category = category;
                self.pending_queue_id = queue_id;
                self.pending_start_now = start_now;
                self.dialog_error = if error.is_empty() { None } else { Some(error) };
                if submit {
                    if self.confirm_pending_download() {
                        keep_open = false;
                    } else {
                        next_dialog = Some(UiDialog::DownloadInfo);
                    }
                } else if cancel {
                    keep_open = false;
                    self.dialog_error = None;
                    self.status_message = "已取消下载信息确认".to_string();
                }
            }
            UiDialog::Options => {
                let mut dir_input = self.options_dir_input.clone();
                let mut max_conn = self.options_max_connections.clamp(1, 16) as u32;
                let mut rate_kbs = self.options_rate_limit_kbs.clone();
                let mut net_mode = self.options_network_mode.clone();
                let mut proxy_input = self.options_proxy_input.clone();
                let mut proxy_test_url = self.options_proxy_test_url.clone();
                let mut cookies_input = self.options_ytdlp_cookies_file.clone();
                let mut close_to_tray = self.options_close_to_tray;
                let mut use_system_cjk = self.options_use_system_cjk_font;
                let mut launch_at_startup = self.options_launch_at_startup;
                let mut clipboard_monitor = self.options_clipboard_monitor_enabled;
                let mut browser_auto_start = self.options_browser_auto_start_without_dialog;
                let mut notify_desktop = self.options_notify_desktop;
                let mut open_folder_on_complete = self.options_open_folder_on_complete;
                let mut shutdown_on_complete = self.options_shutdown_on_queue_complete;
                let mut shutdown_secs = self.options_shutdown_countdown_secs.clone();
                let mut rule_drafts = self.options_category_rules.clone();
                let proxy_testing = self.proxy_test_in_flight;
                let proxy_status = self.proxy_test_status.clone();
                let dialogue_dir = self.log_store.site_dialogue_dir();
                let is_bridge_ok = self.is_browser_bridge_registered();
                let mut open_dl_dir = false;
                let mut auto_register_bridge = false;
                let mut open_browser_wizard = false;
                let mut run_proxy_test = false;
                let mut reset_rules = false;
                let mut save = false;
                let mut cancel = false;

                egui::Window::new("选项 (Options)")
                    .open(&mut keep_open)
                    .resizable(false)
                    .default_width(600.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("默认保存目录");
                            ui.add(
                                egui::TextEdit::singleline(&mut dir_input)
                                    .desired_width(350.0),
                            );
                            if ui.button("打开目录").clicked() {
                                open_dl_dir = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("默认单任务最大连接数");
                            ui.add(egui::Slider::new(&mut max_conn, 1..=16));
                        });
                        ui.horizontal(|ui| {
                            ui.label("全局限速 (KB/s，0 为不限)");
                            ui.add(
                                egui::TextEdit::singleline(&mut rate_kbs)
                                    .desired_width(120.0),
                            );
                        });
                        egui::ComboBox::from_label("网络模式")
                            .selected_text(&net_mode)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut net_mode, "system".to_string(), "system (系统代理)");
                                ui.selectable_value(&mut net_mode, "direct".to_string(), "direct (直连)");
                                ui.selectable_value(&mut net_mode, "manual".to_string(), "manual (自定义代理)");
                            });
                        ui.horizontal(|ui| {
                            ui.label("自定义代理地址");
                            ui.add(
                                egui::TextEdit::singleline(&mut proxy_input)
                                    .desired_width(370.0)
                                    .hint_text("http://127.0.0.1:7890 或 socks5://127.0.0.1:1080"),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label("测通目标地址");
                            ui.add(
                                egui::TextEdit::singleline(&mut proxy_test_url)
                                    .desired_width(275.0),
                            );
                            let test_btn = egui::Button::new(if proxy_testing {
                                "测试中..."
                            } else {
                                "测试代理连通性"
                            });
                            if ui.add_enabled(!proxy_testing, test_btn).clicked() {
                                run_proxy_test = true;
                            }
                        });
                        if let Some((ok, msg)) = &proxy_status {
                            let color = if *ok {
                                egui::Color32::from_rgb(35, 130, 55)
                            } else {
                                egui::Color32::from_rgb(190, 40, 40)
                            };
                            ui.colored_label(color, msg);
                        }
                        ui.checkbox(&mut close_to_tray, "关闭窗口时最小化到托盘");
                        ui.checkbox(
                            &mut launch_at_startup,
                            "开机自动启动并最小化到托盘 (Windows)",
                        );
                        ui.checkbox(
                            &mut use_system_cjk,
                            "启用系统完整中文字体回退（支持生僻汉字，开启后多占约 57 MB 内存）",
                        );
                        ui.checkbox(
                            &mut clipboard_monitor,
                            "剪贴板链接监听（复制直链或 YouTube/B站视频地址时自动弹出下载框）",
                        );
                        ui.checkbox(
                            &mut browser_auto_start,
                            "浏览器点击浮动条/拦截下载时静默直接开始（不弹出确认框）",
                        );
                        ui.horizontal(|ui| {
                            ui.label("媒体 Cookies 文件 (cookies.txt，可选)");
                            ui.add(
                                egui::TextEdit::singleline(&mut cookies_input)
                                    .hint_text("留空不启用；YouTube 403/人机验证时可填 Netscape cookies.txt 路径")
                                    .desired_width(305.0),
                            );
                        });
                        ui.separator();
                        egui::CollapsingHeader::new("分类扩展名规则 (逗号分隔)")
                            .default_open(true)
                            .show(ui, |ui| {
                                for &cat in &crate::model::EDITABLE_CATEGORIES {
                                    let entry = rule_drafts.entry(cat.to_string()).or_default();
                                    ui.horizontal(|ui| {
                                        ui.label(format!("{:<20}", cat));
                                        ui.add(
                                            egui::TextEdit::singleline(entry)
                                                .desired_width(340.0),
                                        );
                                    });
                                }
                                if ui.button("恢复默认规则").clicked() {
                                    reset_rules = true;
                                }
                            });
                        ui.separator();
                        egui::CollapsingHeader::new("下载完成后动作")
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.checkbox(&mut notify_desktop, "下载完成后状态提示");
                                ui.checkbox(&mut open_folder_on_complete, "下载完成后自动打开所在目录");
                                ui.horizontal(|ui| {
                                    ui.checkbox(
                                        &mut shutdown_on_complete,
                                        "全部队列无失败完成后自动关机 (倒计时秒数 ≥ 30)",
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(&mut shutdown_secs)
                                            .desired_width(60.0),
                                    );
                                });
                            });
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label("浏览器集成:");
                            if is_bridge_ok {
                                ui.colored_label(
                                    egui::Color32::from_rgb(35, 130, 55),
                                    format!(
                                        "已自动注册 (固定 ID: {})",
                                        crate::autostart::OFFICIAL_CHROME_EXTENSION_ID
                                    ),
                                );
                            } else {
                                ui.colored_label(
                                    egui::Color32::from_rgb(190, 90, 20),
                                    "未注册",
                                );
                            }
                            if ui.button("重新自动注册").clicked() {
                                auto_register_bridge = true;
                            }
                            if ui.button("浏览器集成向导...").clicked() {
                                open_browser_wizard = true;
                            }
                        });
                        ui.separator();
                        ui.label(format!("网站对话日志目录: {}", dialogue_dir.display()));
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("保存并应用").clicked() {
                                save = true;
                            }
                            if ui.button("取消").clicked() {
                                cancel = true;
                            }
                        });
                    });

                self.options_dir_input = dir_input;
                self.options_max_connections = (max_conn as u8).clamp(1, 16);
                self.options_rate_limit_kbs = rate_kbs;
                self.options_network_mode = net_mode.clone();
                self.options_proxy_input = proxy_input.clone();
                self.options_proxy_test_url = proxy_test_url.clone();
                self.options_ytdlp_cookies_file = cookies_input;
                self.options_close_to_tray = close_to_tray;
                self.options_launch_at_startup = launch_at_startup;
                self.options_use_system_cjk_font = use_system_cjk;
                self.options_clipboard_monitor_enabled = clipboard_monitor;
                self.options_browser_auto_start_without_dialog = browser_auto_start;
                self.options_notify_desktop = notify_desktop;
                self.options_open_folder_on_complete = open_folder_on_complete;
                self.options_shutdown_on_queue_complete = shutdown_on_complete;
                self.options_shutdown_countdown_secs = shutdown_secs;
                self.options_category_rules = rule_drafts;

                if open_dl_dir {
                    let trimmed_dir = self.options_dir_input.trim();
                    if !trimmed_dir.is_empty() {
                        let path = std::path::PathBuf::from(trimmed_dir);
                        let _ = std::fs::create_dir_all(&path);
                        let _ = Self::spawn_os_open_path(&path, false, false);
                    }
                }
                if auto_register_bridge {
                    let custom_id = self.browser_extension_id.clone();
                    self.install_browser_bridge_from_ui(&custom_id);
                }
                if open_browser_wizard {
                    next_dialog = Some(UiDialog::BrowserIntegration);
                }
                if reset_rules {
                    self.reset_category_rules_draft_to_default();
                }
                if run_proxy_test {
                    self.trigger_proxy_connectivity_test(
                        net_mode,
                        Some(proxy_input),
                        proxy_test_url,
                    );
                }

                if save {
                    let parsed_kbs = self
                        .options_rate_limit_kbs
                        .trim()
                        .parse::<u64>()
                        .unwrap_or(0);
                    let bps = parsed_kbs.saturating_mul(1024);
                    let dir = Some(self.options_dir_input.clone());
                    let max_c = self.options_max_connections;
                    let mode = self.options_network_mode.clone();
                    let proxy = Some(self.options_proxy_input.clone());
                    self.apply_category_rules_draft();
                    self.apply_completion_action_draft();
                    self.set_clipboard_and_browser_options(clipboard_monitor, browser_auto_start);
                    self.set_ytdlp_cookies_file(Some(self.options_ytdlp_cookies_file.clone()));
                    self.apply_options(
                        dir,
                        max_c,
                        bps,
                        mode,
                        proxy,
                        close_to_tray,
                        use_system_cjk,
                        launch_at_startup,
                    );
                    keep_open = false;
                } else if cancel {
                    self.sync_options_draft();
                    keep_open = false;
                }
            }
            UiDialog::QueueScheduler => {
                let queue_status = if self.queue_running {
                    "运行中"
                } else {
                    "已停止"
                };
                let task_rows: Vec<String> = self
                    .coordinator
                    .tasks
                    .values()
                    .map(|task| {
                        format!(
                            "{} | {:?} | {}",
                            task.task_id,
                            task.state,
                            task.output
                                .queue_id
                                .clone()
                                .unwrap_or_else(|| "main".to_string())
                        )
                    })
                    .collect();
                let sync_rows: Vec<_> = self.sync_subscriptions.values().cloned().collect();
                let mut sync_url = self.sync_url_input.clone();
                let mut sync_target = self.sync_target_input.clone();
                let mut sync_interval = self.sync_interval_input.clone();
                let sync_running = self.sync_in_flight;
                let sync_status = self.sync_status.clone();
                let mut start = false;
                let mut stop = false;
                let mut add_sync = false;
                let mut run_sync_id: Option<String> = None;
                let mut remove_sync_id: Option<String> = None;
                egui::Window::new("计划任务 / 队列与周期同步")
                    .open(&mut keep_open)
                    .default_width(580.0)
                    .show(ctx, |ui| {
                        ui.label(format!("当前队列状态: {}", queue_status));
                        ui.horizontal(|ui| {
                            if ui.button("开始队列").clicked() {
                                start = true;
                            }
                            if ui.button("停止队列").clicked() {
                                stop = true;
                            }
                        });
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt("queue_tasks_scroll")
                            .max_height(150.0)
                            .show(ui, |ui| {
                                for row in task_rows {
                                    ui.label(row);
                                }
                            });
                        ui.separator();
                        ui.heading("周期同步 (Periodic Sync)");
                        ui.horizontal(|ui| {
                            ui.label("远端 URL");
                            ui.add(egui::TextEdit::singleline(&mut sync_url).desired_width(250.0));
                            ui.label("间隔(分)");
                            ui.add(egui::TextEdit::singleline(&mut sync_interval).desired_width(45.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("本地路径");
                            ui.add(egui::TextEdit::singleline(&mut sync_target).desired_width(310.0));
                            if ui.button("添加同步项").clicked() {
                                add_sync = true;
                            }
                        });
                        if let Some((ok, ref msg)) = sync_status {
                            let color = if ok {
                                egui::Color32::from_rgb(35, 130, 55)
                            } else {
                                egui::Color32::from_rgb(190, 40, 40)
                            };
                            ui.colored_label(color, msg);
                        }
                        egui::ScrollArea::vertical()
                            .id_salt("sync_subs_scroll")
                            .max_height(130.0)
                            .show(ui, |ui| {
                                for sub in &sync_rows {
                                    ui.horizontal(|ui| {
                                        ui.label(format!(
                                            "{} | {} | {} ({})",
                                            sub.sync_id,
                                            sub.target_path,
                                            sub.last_outcome.as_deref().unwrap_or("未同步"),
                                            sub.interval_minutes
                                        ));
                                        if ui
                                            .add_enabled(!sync_running, egui::Button::new("立即同步"))
                                            .clicked()
                                        {
                                            run_sync_id = Some(sub.sync_id.clone());
                                        }
                                        if ui.button("移除").clicked() {
                                            remove_sync_id = Some(sub.sync_id.clone());
                                        }
                                    });
                                }
                            });
                    });
                self.sync_url_input = sync_url;
                self.sync_target_input = sync_target;
                self.sync_interval_input = sync_interval;
                if start {
                    self.apply_action(AppAction::StartQueue);
                }
                if stop {
                    self.apply_action(AppAction::StopQueue);
                }
                if add_sync {
                    let mins = self.sync_interval_input.trim().parse::<u32>().unwrap_or(60);
                    let url_c = self.sync_url_input.clone();
                    let target_c = self.sync_target_input.clone();
                    match self.add_sync_subscription(&url_c, &target_c, mins) {
                        Ok(sub) => {
                            self.sync_status =
                                Some((true, format!("已添加周期同步: {}", sub.sync_id)));
                        }
                        Err(e) => {
                            self.sync_status = Some((false, e));
                        }
                    }
                }
                if let Some(id) = run_sync_id {
                    self.trigger_sync_run(id);
                }
                if let Some(id) = remove_sync_id {
                    self.sync_subscriptions.remove(&id);
                    self.persist_state();
                    self.sync_status = Some((true, format!("已移除订阅 {} (保留本地文件)", id)));
                }
            }
            UiDialog::SiteGrabber => {
                let mut step = self.grabber_wizard_step.clamp(1, 4);
                let mut url_in = self.grabber_url_input.clone();
                let mut dir_in = self.grabber_out_dir_input.clone();
                let mut same_site = self.grabber_same_site;
                let mut max_depth = self.grabber_max_depth.min(5) as u32;
                let mut max_pages = self.grabber_max_pages.clone();
                let mut exts_in = self.grabber_extensions_input.clone();
                let mut rewrite = self.grabber_rewrite_offline;
                let mut allow_lan = self.grabber_allow_lan;
                let in_flight = self.grabber_in_flight;
                let grab_err = self.grabber_error.clone();
                let summary_opt = self.grabber_last_summary.clone();
                let mut run_grab = false;
                let mut close = false;

                egui::Window::new("站点抓取四步向导 (静态 HTML 抓取器)")
                    .open(&mut keep_open)
                    .default_width(600.0)
                    .show(ctx, |ui| {
                        ui.label(format!(
                            "当前步骤: 第 {} / 4 步（仅抓取静态 HTML 链接，不执行页面 JavaScript）",
                            step
                        ));
                        ui.separator();
                        match step {
                            1 => {
                                ui.label("第 1 步：输入起始网页 URL");
                                ui.add(
                                    egui::TextEdit::singleline(&mut url_in)
                                        .desired_width(520.0)
                                        .hint_text("https://docs.example.com/guide/"),
                                );
                                ui.checkbox(&mut same_site, "仅抓取同站点域名 (防外链扩散)");
                            }
                            2 => {
                                ui.label("第 2 步：保存目录与离线链接重写");
                                ui.add(egui::TextEdit::singleline(&mut dir_in).desired_width(520.0));
                                ui.checkbox(&mut rewrite, "保存后自动将 HTML 内链接改写为本地相对路径");
                            }
                            3 => {
                                ui.label("第 3 步：深度、页数上限与文件过滤");
                                ui.horizontal(|ui| {
                                    ui.label("最大抓取深度 (0..5)");
                                    ui.add(egui::Slider::new(&mut max_depth, 0..=5));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("最大保存文件数 (1..500)");
                                    ui.add(egui::TextEdit::singleline(&mut max_pages).desired_width(80.0));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("允许非 HTML 扩展名");
                                    ui.add(egui::TextEdit::singleline(&mut exts_in).desired_width(390.0));
                                });
                                ui.checkbox(&mut allow_lan, "允许显式抓取局域网/本机回环地址 (仍阻断云元数据 169.254.*)");
                            }
                            _ => {
                                ui.label("第 4 步：确认参数并启动站点抓取");
                                ui.label(format!("起始 URL: {}", url_in));
                                ui.label(format!("输出目录: {}", dir_in));
                                ui.label(format!(
                                    "深度={} | 最多={}页 | 同站={} | 离线改写={}",
                                    max_depth, max_pages, same_site, rewrite
                                ));
                                if ui
                                    .add_enabled(
                                        !in_flight,
                                        egui::Button::new(if in_flight {
                                            "抓取进行中..."
                                        } else {
                                            "开始站点抓取"
                                        }),
                                    )
                                    .clicked()
                                {
                                    run_grab = true;
                                }
                            }
                        }
                        if let Some(ref err) = grab_err {
                            ui.colored_label(egui::Color32::from_rgb(190, 40, 40), err);
                        }
                        if let Some(ref summary) = summary_opt {
                            ui.separator();
                            ui.colored_label(
                                egui::Color32::from_rgb(35, 130, 55),
                                format!(
                                    "上次结果: 抓取 {} 页, 保存 {} 文件, 共 {} B, 触发上限={}",
                                    summary.pages_crawled,
                                    summary.files_saved,
                                    summary.total_bytes,
                                    summary.truncated_by_limit
                                ),
                            );
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            if step > 1 && ui.button("上一步").clicked() {
                                step -= 1;
                            }
                            if step < 4 && ui.button("下一步").clicked() {
                                step += 1;
                            }
                            if ui.button("关闭").clicked() {
                                close = true;
                            }
                        });
                    });

                self.grabber_wizard_step = step;
                self.grabber_url_input = url_in;
                self.grabber_out_dir_input = dir_in;
                self.grabber_same_site = same_site;
                self.grabber_max_depth = (max_depth as u8).min(5);
                self.grabber_max_pages = max_pages;
                self.grabber_extensions_input = exts_in;
                self.grabber_rewrite_offline = rewrite;
                self.grabber_allow_lan = allow_lan;
                if run_grab {
                    self.trigger_site_grab_from_wizard();
                }
                if close {
                    keep_open = false;
                }
            }
            UiDialog::ZipPreview => {
                let mut url_input = self.zip_preview_url_input.clone();
                let previewing = self.zip_preview_in_flight;
                let extracting = self.zip_extract_in_flight;
                let preview_err = self.zip_preview_error.clone();
                let extract_status = self.zip_extract_status.clone();
                let preview_opt = self.zip_preview_result.clone();
                let mut do_preview = false;
                let mut extract_entry: Option<String> = None;
                let mut close = false;

                egui::Window::new("远程 ZIP/ZIP64 Range 预览与挑文件下载")
                    .open(&mut keep_open)
                    .default_width(680.0)
                    .default_height(420.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("ZIP 地址");
                            ui.add(
                                egui::TextEdit::singleline(&mut url_input)
                                    .desired_width(440.0)
                                    .hint_text("https://example.com/archive.zip"),
                            );
                            if ui
                                .add_enabled(
                                    !previewing,
                                    egui::Button::new(if previewing {
                                        "探测中..."
                                    } else {
                                        "预览目录"
                                    }),
                                )
                                .clicked()
                            {
                                do_preview = true;
                            }
                        });
                        if let Some(ref err) = preview_err {
                            ui.colored_label(egui::Color32::from_rgb(190, 40, 40), err);
                        }
                        if let Some((ok, ref msg)) = extract_status {
                            let color = if ok {
                                egui::Color32::from_rgb(35, 130, 55)
                            } else {
                                egui::Color32::from_rgb(190, 40, 40)
                            };
                            ui.colored_label(color, msg);
                        }
                        if let Some(ref preview) = preview_opt {
                            ui.separator();
                            ui.label(format!(
                                "总大小: {} B | 仅拉取尾目录: {} B | ZIP64: {} | 条目数: {}",
                                preview.total_archive_bytes,
                                preview.bytes_fetched,
                                preview.is_zip64,
                                preview.entry_count
                            ));
                            ui.separator();
                            egui::ScrollArea::vertical()
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    for entry in &preview.entries {
                                        ui.horizontal(|ui| {
                                            ui.label(&entry.name);
                                            ui.label(format!(
                                                "({} B -> 压缩 {} B)",
                                                entry.uncompressed_size, entry.compressed_size
                                            ));
                                            if entry.is_dir {
                                                ui.label("[目录]");
                                            } else if entry.is_encrypted {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(180, 110, 20),
                                                    "[已加密]",
                                                );
                                            } else if ui
                                                .add_enabled(
                                                    !extracting,
                                                    egui::Button::new("仅下载此文件"),
                                                )
                                                .clicked()
                                            {
                                                extract_entry = Some(entry.name.clone());
                                            }
                                        });
                                    }
                                });
                        }
                        ui.separator();
                        if ui.button("关闭").clicked() {
                            close = true;
                        }
                    });

                self.zip_preview_url_input = url_input;
                if do_preview {
                    let u = self.zip_preview_url_input.clone();
                    self.trigger_zip_preview(u);
                }
                if let Some(name) = extract_entry {
                    self.trigger_zip_extract(name);
                }
                if close {
                    keep_open = false;
                }
            }
            UiDialog::BrowserIntegration => {
                let mut ext_id = self.browser_extension_id.clone();
                let is_registered = self.is_browser_bridge_registered();
                let ext_dir = self.extension_dir_path();
                let status = self.browser_integration_status.clone();
                let mut open_dir = false;
                let mut do_install = false;
                let mut do_uninstall = false;
                let mut close = false;

                egui::Window::new("浏览器集成 (Chrome / Edge 浮动下载条)")
                    .open(&mut keep_open)
                    .resizable(false)
                    .default_width(600.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("桥接状态:");
                            if is_registered {
                                ui.colored_label(
                                    egui::Color32::from_rgb(35, 130, 55),
                                    format!(
                                        "已自动注册 Chrome / Edge Native Host (固定 ID: {})",
                                        crate::autostart::OFFICIAL_CHROME_EXTENSION_ID
                                    ),
                                );
                            } else {
                                ui.colored_label(
                                    egui::Color32::from_rgb(190, 90, 20),
                                    "未注册（点击下方按钮可立即自动注册，无需复制 ID）",
                                );
                            }
                        });
                        ui.label(format!(
                            "内置永久扩展 ID: {}（已锁定 manifest.json 公钥，升级或移动目录不再变化，程序启动时会自动写入注册表）",
                            crate::autostart::OFFICIAL_CHROME_EXTENSION_ID
                        ));
                        ui.separator();
                        ui.label("只需浏览器侧操作 1 次（Chrome/Edge 安全策略禁止外部程序静默安装扩展）：");
                        ui.label("1. 打开 chrome://extensions 或 edge://extensions，开启“开发者模式”，点击“加载已解压的扩展程序”选择下方 extension/ 目录（升级覆盖后点一次扩展“刷新”即可）：");
                        ui.horizontal(|ui| {
                            ui.label(ext_dir.display().to_string());
                            if ui.button("打开 extension/ 目录").clicked() {
                                open_dir = true;
                            }
                        });
                        ui.label("2. 若视频网页在安装前已打开，刷新该标签页后播放 1 秒即可看到「↓ 用 RustCatch 下载 ▾」浮动条。");
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("重新自动注册 Chrome & Edge 桥接").clicked() {
                                do_install = true;
                            }
                            if ui.button("卸载桥接").clicked() {
                                do_uninstall = true;
                            }
                            if ui.button("关闭").clicked() {
                                close = true;
                            }
                        });
                        ui.add_space(4.0);
                        egui::CollapsingHeader::new("高级：自定义扩展 ID（一般无需填写）")
                            .default_open(false)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("额外扩展 ID");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut ext_id)
                                            .hint_text("留空即可；仅自签名打包测试时填写 32 位 ID")
                                            .desired_width(340.0),
                                    );
                                });
                            });
                        if let Some((ok, msg)) = &status {
                            ui.separator();
                            let color = if *ok {
                                egui::Color32::from_rgb(35, 130, 55)
                            } else {
                                egui::Color32::from_rgb(190, 40, 40)
                            };
                            ui.colored_label(color, msg);
                        }
                    });

                self.browser_extension_id = ext_id;
                if open_dir {
                    self.open_extension_folder();
                }
                if do_install {
                    let id = self.browser_extension_id.clone();
                    self.install_browser_bridge_from_ui(&id);
                }
                if do_uninstall {
                    self.uninstall_browser_bridge_from_ui();
                }
                if close {
                    keep_open = false;
                }
            }
            UiDialog::TaskLog => {
                let logs = self.log_lines.clone();
                let dialogue_dir = self.log_store.site_dialogue_dir();
                let mut clear = false;
                let mut close = false;
                egui::Window::new("任务日志 (Task Log)")
                    .open(&mut keep_open)
                    .default_width(720.0)
                    .default_height(420.0)
                    .show(ctx, |ui| {
                        ui.label(format!("网站对话日志目录: {}", dialogue_dir.display()));
                        ui.horizontal(|ui| {
                            if ui.button("清空日志").clicked() {
                                clear = true;
                            }
                            if ui.button("关闭").clicked() {
                                close = true;
                            }
                        });
                        ui.separator();
                        egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                            if logs.is_empty() {
                                ui.label("暂无日志。创建任务或点击恢复后，这里会显示 worker 执行过程。");
                            }
                            for line in logs {
                                let color = match line.level {
                                    LogLevel::Info => egui::Color32::from_rgb(40, 90, 160),
                                    LogLevel::Progress => egui::Color32::from_rgb(60, 120, 60),
                                    LogLevel::Error => egui::Color32::from_rgb(190, 40, 40),
                                };
                                ui.colored_label(
                                    color,
                                    format!(
                                        "[{}] [{:?}] [{}] {}",
                                        line.time, line.level, line.task_id, line.message
                                    ),
                                );
                            }
                        });
                    });
                if clear {
                    self.apply_action(AppAction::ClearLog);
                }
                if close {
                    keep_open = false;
                }
            }
            UiDialog::About => {
                let mut close = false;
                egui::Window::new("关于 RustCatch")
                    .open(&mut keep_open)
                    .resizable(false)
                    .default_width(420.0)
                    .show(ctx, |ui| {
                        ui.heading("RustCatch Download Manager");
                        ui.label("Rust + egui/eframe 下载管理器原型");
                        ui.label(
                            "编译与测试由 GitHub Actions 执行；GUI 真机行为仍按 needs_env 记录。",
                        );
                        if ui.button("关闭").clicked() {
                            close = true;
                        }
                    });
                if close {
                    keep_open = false;
                }
            }
        }

        if let Some(next) = next_dialog {
            self.open_dialog = Some(next);
        } else if keep_open {
            self.open_dialog = Some(reopen);
        }
    }
}
