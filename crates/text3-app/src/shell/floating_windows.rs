//! The floating windows: which are open, one at a time, closing them (part of #772).

use super::*;

impl Shell {
    /// Remember which floating window has keyboard focus this frame: Close
    /// Tab then closes it instead of a tab (#192).
    pub(super) fn note_floating(&mut self, kind: Floating, shown: crate::floating::Shown) {
        if shown.focused {
            self.floating_now = Some(kind);
        }
    }

    /// The floating windows open now.
    pub(super) fn open_floating(&self) -> Vec<Floating> {
        [
            (Floating::Settings, self.settings_open),
            (Floating::Encoding, self.encoding_pick.is_some()),
            (Floating::History, self.history_open),
            (Floating::About, self.about_open),
            (Floating::ReplacePreview, self.replace_preview.is_some()),
            (Floating::DefaultApps, self.default_apps.is_some()),
            (Floating::Support, self.support_open),
        ]
        .into_iter()
        .filter_map(|(k, open)| open.then_some(k))
        .collect()
    }

    /// One floating window at a time (#192), so Escape and Close Tab act on
    /// the one in front: a window that just opened closes the others.
    pub(super) fn one_floating_window(&mut self) {
        let now = self.open_floating();
        if now.len() > 1
            && let Some(&newest) = now.iter().find(|k| !self.floating_open.contains(k))
        {
            for k in now.iter().copied().filter(|k| *k != newest) {
                self.shut_floating(k);
            }
        }
        self.floating_open = self.open_floating();
    }

    /// Close a floating window (Close Tab while it has focus) and go back
    /// to the editor.
    pub(super) fn close_floating(&mut self, kind: Floating) {
        self.shut_floating(kind);
        self.focus_active();
    }

    pub(super) fn shut_floating(&mut self, kind: Floating) {
        match kind {
            Floating::Settings => self.settings_open = false,
            Floating::Encoding => {
                self.encoding_pick = None;
                self.ctx
                    .data_mut(|d| d.remove::<bool>(egui::Id::unique("text3-encoding-shown")));
            }
            Floating::History => self.history_open = false,
            Floating::About => self.about_open = false,
            Floating::ReplacePreview => self.replace_preview = None,
            Floating::Support => self.support_answered(),
            Floating::DefaultApps => {
                if let Some(state) = self.default_apps.take() {
                    self.setup_answered(&state);
                }
            }
        }
    }
}
