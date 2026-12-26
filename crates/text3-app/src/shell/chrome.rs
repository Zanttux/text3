//! Appearance, theme and title bar (part of #772).

use super::*;

impl Shell {
    /// Read the system's contrast setting again when the window regains
    /// focus or the system theme changes (no polling), and the user's
    /// theme files while Settings › Appearance is open.
    pub(super) fn check_system_appearance(&mut self, ctx: &egui::Context) {
        let now = (ctx.input(|i| i.focused), ctx.system_theme());
        if now == self.seen_system {
            return;
        }
        let regained = now.0 && !self.seen_system.0;
        let theme_changed = now.1 != self.seen_system.1;
        self.seen_system = now;
        if regained || theme_changed {
            self.os_high_contrast = text3_platform::high_contrast();
            self.themes_maybe_edited();
            if regained {
                self.own_theme_maybe_edited();
            }
        }
    }

    /// Which high-contrast palette "Match system" shows, if any (#246):
    /// Windows high contrast by its scheme's window colour; macOS
    /// "Increase contrast" and GTK by the light or dark appearance.
    pub(super) fn system_high_contrast(&self, ctx: &egui::Context) -> Option<egui::Theme> {
        if self.settings.theme != ThemeChoice::System || !self.os_high_contrast {
            return None;
        }
        let light = text3_platform::high_contrast_is_light()
            .unwrap_or(ctx.system_theme() != Some(egui::Theme::Dark));
        Some(if light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        })
    }

    pub(crate) fn apply_theme(&mut self, ctx: &egui::Context) {
        let Some(key) = self.theme_to_apply(ctx) else {
            return;
        };
        let os_hc = key.2;
        if let Some(p) = self.chosen_palette() {
            theme::set_override(ctx, Some(p));
        } else {
            theme::set_override(ctx, None);
            theme::set_high_contrast(
                ctx,
                matches!(
                    self.settings.theme,
                    ThemeChoice::HighContrast | ThemeChoice::HighContrastLight
                ) || os_hc.is_some(),
            );
            ctx.set_theme(match (self.settings.theme, os_hc) {
                (ThemeChoice::System, Some(egui::Theme::Dark)) => egui::ThemePreference::Dark,
                (ThemeChoice::System, Some(egui::Theme::Light)) => egui::ThemePreference::Light,
                (ThemeChoice::System, None) => egui::ThemePreference::System,
                (ThemeChoice::Light | ThemeChoice::HighContrastLight, _) => {
                    egui::ThemePreference::Light
                }
                (ThemeChoice::Dark | ThemeChoice::HighContrast, _) => egui::ThemePreference::Dark,
            });
        }
        self.applied_theme = Some(key);
        // The window is cleared with the canvas colour (`clear_color`),
        // which wgpu reads after this frame's `ui`: this frame clears with
        // the new theme behind text laid out in the old one. Draw the next
        // frame too, also when no input comes (an edited theme file, the
        // system's contrast setting).
        ctx.request_repaint();
    }

    /// The theme choice to apply, if it differs from the applied one. On
    /// the first frame this reads the chosen user theme's file, not the
    /// themes folder (#501).
    pub(super) fn theme_to_apply(&mut self, ctx: &egui::Context) -> Option<ThemeKey> {
        let os_hc = self.system_high_contrast(ctx);
        let key = (
            self.settings.theme,
            self.settings.color_theme.clone(),
            os_hc,
        );
        if self.applied_theme.as_ref() == Some(&key) {
            return None;
        }
        if self.themes.list.is_empty() {
            self.load_chosen_theme();
        }
        Some(key)
    }

    /// Keep the Windows title bar dark or light as Text³ draws itself
    /// (#341), also under "Match system": winit sets it back to the
    /// system's app mode on every system setting change, and its idea of
    /// that mode need not be the theme egui resolved. Does nothing unless
    /// the drawn theme changed, apart from repainting the caption twice
    /// once the window is shown (which should bring back caption buttons
    /// missing at start on some PCs).
    #[cfg(windows)]
    pub(super) fn keep_title_bar(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let want = (
            theme::title_bar_dark(ctx),
            ctx.options(|o| o.theme_preference) == egui::ThemePreference::System,
        );
        if self.title_bar_dark == Some(want) && !self.caption_pending {
            return;
        }
        let Ok(handle) = frame.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(h) = handle.as_raw() else {
            return;
        };
        let hwnd = h.hwnd.get();
        if self.title_bar_dark != Some(want) {
            if self.title_bar_dark.is_none()
                && let Some(path) = theme::title_bar_report_path(
                    text3_app::migrate::var("DEBUG_TITLEBAR").as_deref(),
                )
            {
                self.debug_title_bar(ctx, frame, path);
            }
            if self.title_bar_dark.is_none()
                && !text3_platform::use_program_icons(hwnd)
                && text3_platform::program_icon_embedded()
            {
                // Once, before the window is shown; the title bar's
                // window procedure keeps them for its DPI (#529). eframe
                // was given no icon because the executable has one: if it
                // could not be loaded, the window gets the PNG instead of
                // none.
                eprintln!("text3: window icon not loaded; using the built-in one");
                ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(crate::png_icon())));
            }
            text3_platform::keep_title_bar_theme(hwnd, want.0, want.1);
            self.title_bar_dark = Some(want);
        }
        if self.caption_pending && ctx.cumulative_frame_nr() == 0 {
            // The caption repaints wait for the window, which is shown
            // once this frame is presented; nothing else need bring the
            // next frame.
            ctx.request_repaint();
        } else if self.caption_pending {
            match text3_platform::repaint_caption(hwnd, std::time::Instant::now()) {
                // Showing or restoring the window brings the next frame.
                text3_platform::CaptionRepaint::Hidden => {}
                text3_platform::CaptionRepaint::More(wait) => ctx.request_repaint_after(wait),
                text3_platform::CaptionRepaint::Done => self.caption_pending = false,
            }
        }
    }

    /// Start the title bar report (#341, `TEXT3_DEBUG_TITLEBAR=1`).
    #[cfg(windows)]
    pub(super) fn debug_title_bar(
        &self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        path: std::path::PathBuf,
    ) {
        let renderer = match frame.wgpu_render_state() {
            Some(rs) => {
                let i = rs.adapter.get_info();
                format!("wgpu {:?} {} ({:?})", i.backend, i.name, i.device_type)
            }
            None => "glow (OpenGL)".to_owned(),
        };
        let note = format!(
            "Text³ {}, renderer {renderer}, theme {:?}, colour theme {:?}, preference {:?}, system theme {:?}",
            env!("CARGO_PKG_VERSION"),
            self.settings.theme,
            self.settings.color_theme,
            ctx.options(|o| o.theme_preference),
            ctx.system_theme(),
        );
        text3_platform::debug_title_bar(path, &note);
    }
}
