//! The application frame loop and native window handle.

use super::*;

impl eframe::App for Shell {
    #[cfg(target_os = "macos")]
    fn on_exit(&mut self) {
        self.exiting();
    }

    // Windows and Linux builds include the glow renderer, which changes the
    // signature.
    #[cfg(not(target_os = "macos"))]
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.exiting();
    }

    /// The editor's canvas: the central panel is not filled (#744).
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.extreme_bg_color.to_normalized_gamma_f32()
    }

    /// Before every `ui`, and alone while the window is minimized or
    /// hidden: a waiting quit goes on either way (#604).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_quit_wait(ctx);
        self.poll_terminate(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ctx = ctx.clone();
        if self.native_window.is_none() {
            self.native_window = Some(native_window(frame));
        }
        // TEXT3_MEASURE_EXIT=1: the start-up has been measured.
        if text3_app::startprobe::frame_start() {
            std::process::exit(0);
        }
        self.pace_frame(&ctx);
        // The Metal drawable that waits for the next frame is freed a
        // second after the last frame while another app is active or the
        // window is hidden (#326); in front 4 s after start-up and after
        // 30 s idle (#526).
        // Only this window's: its content view (an address, only
        // compared) picks it out.
        #[cfg(target_os = "macos")]
        let input = ctx.input(|i| pacing::user_input(&i.events) || !i.raw.dropped_files.is_empty());
        #[cfg(target_os = "macos")]
        text3_platform::trim_drawables_when_idle(std::time::Duration::from_secs(1), input, || {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            let view = match frame.window_handle().map(|h| h.as_raw()) {
                Ok(RawWindowHandle::AppKit(h)) => h.ns_view.as_ptr() as usize,
                _ => 0,
            };
            let ctx = ctx.clone();
            (view, Box::new(move || ctx.request_repaint()))
        });
        // TEXT3_BENCH: the next step of the measured workload.
        if self.bench.is_some() {
            self.bench_frame_start(&ctx);
        }
        // The first frame has been presented when the second one starts.
        #[cfg(target_os = "macos")]
        if self.menu_pending && ctx.cumulative_frame_nr() > 0 {
            self.build_pending_menu(&ctx);
        }
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        if ctx.cumulative_frame_nr() == 0 {
            self.fit_to_screen(&ctx);
        }
        // Once start-up has settled, the allocator gives back the free
        // memory start-up left behind (#309). Started on the first frame,
        // since an idle window may never draw a second one; the thread
        // only sleeps until then. Only glibc keeps that memory
        // (`release_free_memory` does nothing elsewhere).
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        if ctx.cumulative_frame_nr() == 0 {
            release_free_memory_later();
        }
        self.track_window(&ctx);
        self.poll_fonts(&ctx);
        self.poll_user_languages();
        self.poll_themes();
        if self.print_needs_poll() {
            self.poll_print(&ctx);
        }
        self.focus_frame_start(&ctx);
        // Files dropped onto the window open in tabs.
        // Files opened from the system (Finder on macOS) are handled the same way.
        let dropped: Vec<std::path::PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        // Before this frame's opens, which wait for the next frame.
        self.flush_system_recent(ctx.cumulative_frame_nr(), |paths| {
            text3_platform::note_recent_documents(paths)
        });
        for p in self.files_to_open(dropped) {
            if p.is_file() {
                self.open(&p);
            }
        }

        // A quit attempt that neither closed the window nor left a dialog
        // open (a cancelled Save As, a save that hit a conflict, …) is
        // over: the next attempt starts afresh.
        self.end_unfinished_quit();
        // A close a signal asked for (#616) is not stopped either: unlike
        // `allow_close`, on_exit still records the session then.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && !self.terminating {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.request_quit(&ctx);
            }
        }

        let mut actions = Vec::new();
        // Cmd/Ctrl+= also zooms in (US layouts), whatever the menu shows.
        if self.dialog.is_none() {
            let eq = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Equals);
            let plus = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::Plus);
            if ctx.input_mut(|i| i.consume_shortcut(&eq) || i.consume_shortcut(&plus)) {
                actions.push(MenuAction::ZoomIn);
            }
        }
        // Which of them came from a keyboard shortcut.
        let mut keyed = Vec::new();
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            for (a, key) in m.poll() {
                actions.push(a);
                if key {
                    keyed.push(a);
                }
            }
        }
        // Without a native menu, file, tab and quit shortcuts are handled
        // here; editing shortcuts arrive as key events in the view.
        if !self.has_native_menu() && self.dialog.is_none() && self.recording.is_none() {
            let text_field = self.text_field_focused(&ctx);
            // Settings › Toolbar's list moves items with Alt+Up/Down (#548).
            let toolbar_list = ctx.memory(|m| m.focused()) == Some(crate::toolbarview::list_id());
            for a in MenuAction::ALL {
                // Clipboard shortcuts arrive as clipboard events; editing
                // commands belong to the focused text field if it is not
                // the editor.
                let skip = matches!(a, MenuAction::Cut | MenuAction::Copy | MenuAction::Paste)
                    || (text_field && a.edits_text())
                    || (toolbar_list
                        && a.shortcut(&self.settings.keymap)
                            .is_some_and(|s| crate::toolbarview::is_list_key(s.logical_key)));
                if skip {
                    continue;
                }
                if let Some(s) = a.shortcut(&self.settings.keymap)
                    && ctx.input_mut(|i| {
                        // Arrow, Tab and function key shortcuts must match
                        // all modifiers: egui's logical matching ignores
                        // extra Shift/Alt and would steal rectangular
                        // selection or duplicate-line keys, and run F6 for
                        // Shift+F6 (Ctrl+Tab for Ctrl+Shift+Tab).
                        use egui::Key as K;
                        if matches!(
                            s.logical_key,
                            K::ArrowUp
                                | K::ArrowDown
                                | K::ArrowLeft
                                | K::ArrowRight
                                | K::Tab
                                | K::F1
                                | K::F2
                                | K::F3
                                | K::F4
                                | K::F5
                                | K::F6
                                | K::F7
                                | K::F8
                                | K::F9
                                | K::F10
                                | K::F11
                                | K::F12
                        ) {
                            let mut consumed = false;
                            i.events.retain(|event| {
                                let matches = matches!(event, egui::Event::Key {
                                    key, pressed: true, modifiers, ..
                                } if *key == s.logical_key && modifiers.matches_exact(s.modifiers));
                                consumed |= matches;
                                !matches
                            });
                            consumed
                        } else {
                            i.consume_shortcut(&s)
                        }
                    })
                {
                    actions.push(a);
                    keyed.push(a);
                }
            }
        }

        if !self.has_native_menu() && self.focus_mode.is_none() {
            let p = theme::palette(&ctx);
            let frame = egui::Frame::NONE
                .fill(p.surface)
                .inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("menu").frame(frame).show(ui, |ui| {
                let label = |id: &str| self.t(id, &[]);
                let state = |a| self.item_state(a);
                if let Some(a) = menu::in_window(ui, &label, &state, &self.settings.keymap) {
                    actions.push(a);
                }
            });
        }
        self.print_keyed = keyed.contains(&MenuAction::Print);
        for a in actions {
            self.dispatch(a, &ctx);
        }
        self.print_keyed = false;
        #[cfg(target_os = "macos")]
        if let Some(m) = &self.native_menu {
            m.update(&|a| self.item_state(a), &|id: &str| self.t(id, &[]));
        }
        if let Some((region, entry)) = self.focus.pending.take() {
            self.focus.enter(&ctx, region, entry);
        }
        if let Some(from) = self.focus.back_from.take() {
            ctx.memory_mut(|m| {
                m.request_focus(from);
                m.move_focus(egui::FocusDirection::Previous);
            });
        }

        self.export_escape(&ctx);
        self.focus_mode_escape(&ctx);
        let p = theme::palette(&ctx);
        let focus_mode = self.focus_mode.is_some();
        if !focus_mode {
            self.toolbar_row(ui);
            self.sidebar_panel(ui);
            egui::Panel::top("tabs")
                .frame(egui::Frame::NONE.fill(p.surface))
                .show(ui, |ui| self.tab_bar(ui, &ctx));
        }
        if self.find.open {
            let tab = self.ws.active().id;
            self.find.refresh(tab, &self.ws.active().editor, &ctx);
            let current = self
                .find
                .matches
                .index_of(&self.editor().selections().primary().range());
            let l10n = &self.l10n;
            let t = |id: &str, a: Option<(&str, i64)>, b: Option<(&str, i64)>| {
                let args: Vec<(&str, FluentValue<'_>)> = [a, b]
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k, v.into()))
                    .collect();
                tr(l10n, id, &args)
            };
            let mut event = None;
            let focus = &mut self.focus;
            let r = egui::Panel::top("find")
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    crate::barwidgets::toolbar(ui, |ui| {
                        focus.edge(ui, Region::Find, Edge::Head);
                        event = self.find.show(ui, &t, current);
                        focus.edge(ui, Region::Find, Edge::Tail);
                    });
                });
            self.focus.now.layout.find = true;
            self.focus.now.rects.push((Region::Find, r.response.rect));
            if let Some(e) = event {
                self.find_event(e);
            }
        }
        self.update_syntax(&ctx);
        self.update_words();
        let mut status_slot = None;
        if focus_mode {
            self.status_chip(&ctx);
        } else {
            let slot = self.status_slot(ui);
            self.focus.now.rects.push((Region::Status, slot.panel));
            status_slot = Some(slot);
        }
        if self.folder.open && !focus_mode {
            let l10n = &self.l10n;
            let t = |id: &str, a: Option<(&str, i64)>, b: Option<(&str, i64)>| {
                let args: Vec<(&str, FluentValue<'_>)> = [a, b]
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k, v.into()))
                    .collect();
                tr(l10n, id, &args)
            };
            let mut event = None;
            let focus = &mut self.focus;
            let r = egui::Panel::bottom("folder-search")
                .resizable(true)
                .default_size(240.0)
                .frame(egui::Frame::NONE.fill(p.surface))
                .show(ui, |ui| {
                    focus.edge(ui, Region::Folder, Edge::Head);
                    event = self.folder.ui(ui, &t);
                    focus.edge(ui, Region::Folder, Edge::Tail);
                });
            self.focus.now.layout.folder = true;
            self.focus.now.rects.push((Region::Folder, r.response.rect));
            use crate::folderpanel::PanelEvent;
            match event {
                Some(PanelEvent::Leave) => self.focus_active(),
                Some(PanelEvent::Close) => {
                    self.folder.open = false;
                    self.focus_active();
                }
                Some(PanelEvent::ChooseFolder) => {
                    if let Some(dir) = self.choose_folder(None, "") {
                        self.folder.root = Some(dir);
                    }
                }
                Some(PanelEvent::Search) => self.folder_search(ui.ctx()),
                Some(PanelEvent::ReplaceInFiles) => {
                    let (count, files) = (self.folder.hit_count(), self.folder.hit_files().len());
                    self.dialog = Some(Dialog::ConfirmReplaceFiles(count, files));
                }
                Some(PanelEvent::OpenHit(hit)) => {
                    self.open(&hit.path);
                    if self.editor().file().is_some_and(|f| f.path == hit.path) {
                        self.editor_mut().select(hit.chars.clone());
                        let id = self.ws.active().id;
                        self.active_view(id).reveal();
                        self.focus_active();
                    }
                }
                None => {}
            }
        }
        if !focus_mode {
            self.outline_panel(ui);
        }
        // Not filled: the window is cleared with the same colour first
        // (`clear_color`), so the canvas is not drawn twice; without a GPU
        // every layer is rasterised on the CPU (#744). Its colour is still
        // the background egui sees (the scroll areas' edge fades).
        let canvas = egui::UiBuilder::new().ui_stack_info(
            egui::UiStackInfo::new(egui::UiKind::Frame)
                .with_frame(egui::Frame::NONE.fill(p.canvas)),
        );
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                ui.scope_builder(canvas, |ui| self.central_area(ui, focus_mode));
            });
        // After the editor: the bar shows the caret and text this frame's
        // keys left (#737).
        if let Some(slot) = status_slot {
            self.status_fill(ui, &slot);
        }
        self.take_focus_go();
        if let Some(rule) = self.toolbar_surrender.take() {
            ctx.options_mut(|o| o.input_options.surrender_focus_on = rule);
        }

        self.poll_update();
        self.poll_purge();
        self.dialogs(&ctx);
        self.floating_last = self.floating_now.take();
        self.one_floating_window();
        self.settings_window(&ctx);
        self.default_apps_window(&ctx);
        self.history_window(&ctx);
        self.replace_preview_window(&ctx);
        self.about_window(&ctx);
        self.encoding_window(&ctx);
        // After a command run from the palette: keyboard focus goes back
        // to the document unless the command moved it somewhere (a dialog,
        // another prompt, a window's field).
        if std::mem::take(&mut self.refocus)
            && !self.palette.open
            && self.dialog.is_none()
            && ctx
                .memory(|m| m.focused())
                .is_none_or(|f| Some(f) == self.palette.field)
        {
            self.focus_active();
        }
        if !self.palette.open || self.palette.mode != crate::palette::Mode::Anything {
            self.end_goto();
        }
        if self.palette.open
            && self.dialog.is_none()
            && self.palette.mode != crate::palette::Mode::Commands
        {
            self.goto_palette(&ctx);
        } else if self.palette.open && self.dialog.is_none() {
            let entries: Vec<Entry> = MenuAction::ALL
                .into_iter()
                .filter(|a| *a != MenuAction::CommandPalette)
                .filter(|a| a.available())
                .map(|a| Entry {
                    action: a,
                    label: self.t(a.label_id(), &[]).trim_end_matches('…').to_owned(),
                    shortcut: a
                        .shortcut(&self.settings.keymap)
                        .map(|s| ctx.format_shortcut(&s))
                        .unwrap_or_default(),
                    enabled: self.enabled(a),
                })
                .collect();
            let hint = self.t("palette-placeholder", &[]);
            if let Some(a) = self.palette.show(&ctx, &entries, &hint) {
                self.dispatch(a, &ctx);
                self.refocus = true;
                ctx.request_repaint();
            } else if !self.palette.open {
                self.focus_active();
            }
        }
        self.check_system_appearance(&ctx);
        self.apply_theme(&ctx);
        // From the first frame on: the title bar has the drawn theme before
        // the window is shown (egui does not set it on Windows, #365).
        #[cfg(windows)]
        self.keep_title_bar(&ctx, frame);
        // The frame (its window handle) is only needed on Windows and macOS.
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = frame;
        // Last of all drawing: the keyboard focus ring (#438).
        theme::paint_focus_ring(&ctx);
        self.focus.end_frame(&ctx);

        let (wait, error) = self.ws.tick(std::time::Instant::now());
        if let Some(wait) = wait {
            ctx.request_repaint_after(wait);
        }
        if let Some(reason) = error {
            let msg = self.t("status-recovery-failed", &[("reason", reason.into())]);
            self.status = Some((msg, true));
        }

        let dirty = if self.editor().document().is_dirty() {
            "yes"
        } else {
            "no"
        };
        let title = self.t(
            "window-title",
            &[
                ("name", self.display_name().into()),
                ("dirty", dirty.into()),
            ],
        );
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if text3_app::startprobe::active() {
            let text_shown =
                self.active_log().is_some() || self.editor().document().len_chars() > 0;
            if text3_app::startprobe::frame_end(text_shown) {
                ctx.request_repaint();
            }
        }
        if self.bench.is_some() {
            self.bench_frame_end(&ctx);
        }
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        raw_input.max_texture_side = raw_input.max_texture_side.map(atlas_side);
        if self.bench.is_some() {
            self.bench_input(raw_input);
        }
    }
}

/// The main window for [`text3_platform::hide_window`] and the print
/// dialogs: the HWND on Windows, the content NSView on macOS, the X11 or
/// Wayland window elsewhere (#616, #667).
fn native_window(frame: &eframe::Frame) -> text3_platform::NativeWindow {
    use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
    match (frame.window_handle(), frame.display_handle()) {
        (Ok(window), Ok(display)) => text3_platform::NativeWindow::new(window, display),
        _ => text3_platform::NativeWindow::default(),
    }
}
