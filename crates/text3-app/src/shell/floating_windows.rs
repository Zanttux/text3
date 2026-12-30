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

    /// Remember what in a floating window has the keyboard (#1116). While
    /// the palette, a menu or a dialog has it, and until it is back, what
    /// had it before stays.
    pub(super) fn note_floating_home(&mut self, ctx: &egui::Context, menu_was_open: bool) {
        let focused = ctx.memory(|m| m.focused());
        if self.menu_open || menu_was_open {
            self.home_due |= !self.menu_open && self.floating_home.is_some();
        } else if !self.home_due
            && !self.palette.open
            && self.dialog.is_none()
            && let Some(focused) = focused
            // The palette's field, for a frame after it closed.
            && Some(focused) != self.palette.field
        {
            self.floating_home = self.floating_now.map(|kind| (kind, focused));
        }
    }

    /// The palette or a dialog closed: the keyboard goes back to the
    /// floating window it was in, else to the document.
    pub(super) fn leave_overlay(&mut self) {
        let open = self.open_floating();
        if self.floating_home.is_some_and(|(k, _)| open.contains(&k)) {
            self.home_due = true;
            self.ctx.request_repaint();
        } else {
            self.floating_home = None;
            self.focus_active();
        }
    }

    /// Give the keyboard back to the floating window it was in, unless a
    /// command took it elsewhere. egui takes no focus below a modal until a
    /// frame without it has passed; until then the keyboard is nowhere
    /// (#1105).
    pub(super) fn return_home(&mut self, ctx: &egui::Context) {
        if !self.home_due || self.palette.open || self.dialog.is_some() || self.menu_open {
            return;
        }
        if ctx.memory(|m| m.top_modal_layer().is_some()) {
            ctx.request_repaint();
            return;
        }
        self.home_due = false;
        let free = ctx
            .memory(|m| m.focused())
            .is_none_or(|f| Some(f) == self.palette.field);
        if let Some((kind, id)) = self.floating_home
            && free
            && self.open_floating().contains(&kind)
        {
            ctx.memory_mut(|m| m.request_focus(id));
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
            (Floating::RecipeEditor, self.recipe_editor_open()),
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
        if kind == Floating::RecipeEditor {
            // Asks first when there are changes.
            let ctx = self.ctx.clone();
            self.leave_recipe(super::recipe_editor::Next::Close, &ctx);
            return;
        }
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
            Floating::RecipeEditor => self.hide_recipe_editor(),
            Floating::DefaultApps => {
                if let Some(state) = self.default_apps.take() {
                    self.setup_answered(&state);
                }
            }
        }
    }
}
