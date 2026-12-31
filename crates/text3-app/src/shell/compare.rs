//! Side-by-side comparison of two files (part of #772).

use super::*;

impl Shell {
    /// Show two open files side by side (`text3 --diff LEFT RIGHT`). Does
    /// nothing if either is not open (its load error is already reported).
    pub fn compare_files(&mut self, left: &Path, right: &Path) {
        let same = |a: &Path, b: &Path| {
            a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        let find = |p: &Path| {
            self.ws
                .tabs()
                .iter()
                .find(|t| t.editor.file().is_some_and(|f| same(&f.path, p)))
                .map(|t| t.id)
        };
        let (Some(l), Some(r)) = (find(left), find(right)) else {
            return;
        };
        if l == r {
            return;
        }
        if let Some(i) = self.ws.position(l) {
            self.ws.activate(i);
        }
        self.start_compare(Side::Tab(r));
    }

    /// Compare the active tab with `right` in a comparison tab right after
    /// it (#187); the same pair already compared switches to its tab.
    pub(super) fn start_compare(&mut self, right: Side) {
        let left = self.ws.active().id;
        if let Side::Tab(r) = right
            && let Some((&id, _)) = self
                .compares
                .iter()
                .find(|(_, c)| c.left == left && matches!(c.right, Side::Tab(x) if x == r))
            && let Some(i) = self.ws.position(id)
        {
            self.ws.activate(i);
            return;
        }
        let id = self.ws.add_viewer(Some(self.ws.active_index()));
        self.compares.insert(
            id,
            Compare {
                left,
                right,
                revs: (Revision(u64::MAX), Revision(u64::MAX)),
                diff: Default::default(),
                texts: Default::default(),
                ignore_whitespace: false,
            },
        );
    }

    pub(super) fn tab_text(&self, id: TabId) -> Option<(Revision, String)> {
        let i = self.ws.position(id)?;
        let d = self.ws.tabs()[i].editor.document();
        Some((d.revision(), d.text()))
    }

    /// Draw the comparison if the active tab is its left side. Returns
    /// whether it was drawn.
    pub(super) fn compare_area(&mut self, ui: &mut egui::Ui) -> bool {
        let tab = self.ws.active().id;
        let Some(c) = self.compares.get(&tab) else {
            return false;
        };
        let left = c.left;
        let rev_of = |id: TabId| {
            self.ws
                .position(id)
                .map(|i| self.ws.tabs()[i].editor.document().revision())
        };
        let right_rev = match &c.right {
            Side::Tab(id) => rev_of(*id),
            Side::Text { .. } => Some(Revision(0)),
        };
        let (Some(lrev), Some(rrev)) = (rev_of(left), right_rev) else {
            // A side is closing; its comparison tab closes with it.
            return true;
        };
        // Copy the texts only when a side changed.
        if c.revs != (lrev, rrev) {
            let ltext = self.tab_text(left).map(|t| t.1).unwrap_or_default();
            let rtext = match &c.right {
                Side::Tab(id) => self.tab_text(*id).map(|t| t.1).unwrap_or_default(),
                Side::Text { text, .. } => text.clone(),
            };
            if let Some(c) = self.compares.get_mut(&tab) {
                c.diff = text3_tools::diff::diff_lines_with(&ltext, &rtext, c.ignore_whitespace);
                c.revs = (lrev, rrev);
                c.texts = (std::sync::Arc::new(ltext), std::sync::Arc::new(rtext));
            }
        }
        let Some(c) = self.compares.get(&tab) else {
            return false;
        };
        let (ltext, rtext) = (c.texts.0.clone(), c.texts.1.clone());
        let p = theme::palette(ui.ctx());
        let right_editable = matches!(c.right, Side::Tab(_));
        let mut ignore_ws = c.ignore_whitespace;
        // The names are in the tab and the change count in the status bar
        // (#187); closing is the tab's.
        crate::barwidgets::toolbar(ui, |ui| {
            ui.horizontal(|ui| {
                crate::barwidgets::check_box(
                    ui,
                    &mut ignore_ws,
                    self.t("compare-ignore-whitespace", &[]),
                );
            });
        });
        let labels = crate::diffview::Labels {
            to_left: self.t("compare-to-left", &[]),
            to_right: right_editable.then(|| self.t("compare-to-right", &[])),
        };
        let tab_widths = (
            self.tab_width_of(left),
            match &c.right {
                Side::Tab(id) => self.tab_width_of(*id),
                Side::Text { .. } => self.tab_width_of(left),
            },
        );
        let action = crate::diffview::show(
            ui,
            &c.diff,
            &ltext,
            &rtext,
            p,
            self.settings.font_size,
            tab_widths,
            &labels,
        );
        if let Some(c) = self.compares.get_mut(&tab)
            && c.ignore_whitespace != ignore_ws
        {
            // Recompute on the next frame with the new option.
            c.ignore_whitespace = ignore_ws;
            c.revs = (Revision(u64::MAX), Revision(u64::MAX));
            ui.ctx().request_repaint();
            return true;
        }
        if let Some(a) = action {
            self.apply_hunk(tab, a, &ltext, &rtext);
        }
        true
    }

    /// Copy one hunk across, unless either side changed since the diff was
    /// computed (then the comparison refreshes instead).
    pub(super) fn apply_hunk(
        &mut self,
        tab: TabId,
        a: crate::diffview::ApplyDir,
        ltext: &str,
        rtext: &str,
    ) {
        use crate::diffview::ApplyDir;
        let Some(c) = self.compares.get(&tab) else {
            return;
        };
        let left = c.left;
        let right = match &c.right {
            Side::Tab(id) => Some(*id),
            Side::Text { .. } => None,
        };
        let now = (
            self.tab_text(left).map(|t| t.0),
            match right {
                Some(id) => self.tab_text(id).map(|t| t.0),
                None => Some(Revision(0)),
            },
        );
        if now != (Some(c.revs.0), Some(c.revs.1)) {
            self.status = Some((self.t("compare-stale", &[]), true));
            return;
        }
        let (target, bytes, text, target_text) = match a {
            ApplyDir::ToLeft(h) => {
                let Some(h) = c.diff.hunks.get(h) else { return };
                (
                    left,
                    h.left_bytes.clone(),
                    &rtext[h.right_bytes.clone()],
                    ltext,
                )
            }
            ApplyDir::ToRight(h) => {
                let Some(h) = c.diff.hunks.get(h) else { return };
                let Some(right) = right else { return };
                (
                    right,
                    h.right_bytes.clone(),
                    &ltext[h.left_bytes.clone()],
                    rtext,
                )
            }
        };
        let start = target_text[..bytes.start].chars().count();
        let end = start + target_text[bytes.clone()].chars().count();
        let text = text.to_owned();
        if let Some(i) = self.ws.position(target) {
            let current = self.ws.active_index();
            self.ws.activate(i);
            self.editor_mut().replace_range(start..end, &text);
            self.ws.activate(current);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diffview::ApplyDir;

    fn shell_with_compare(left_text: &str, right_text: &str) -> (Shell, TabId, TabId, TabId) {
        let mut ws = Workspace::new(None);
        let right_i = ws.new_tab();
        let right = ws.tabs()[right_i].id;
        ws.active_mut().editor.replace_range(0..0, right_text);
        let left_i = ws.new_tab();
        let left = ws.tabs()[left_i].id;
        ws.active_mut().editor.replace_range(0..0, left_text);
        let mut shell = Shell::new(
            ws,
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.start_compare(Side::Tab(right));
        let cmp = shell.ws.active().id;
        let (lrev, ltext) = shell.tab_text(left).unwrap();
        let (rrev, rtext) = shell.tab_text(right).unwrap();
        if let Some(c) = shell.compares.get_mut(&cmp) {
            c.diff = text3_tools::diff::diff_lines_with(&ltext, &rtext, c.ignore_whitespace);
            c.revs = (lrev, rrev);
            c.texts = (std::sync::Arc::new(ltext), std::sync::Arc::new(rtext));
        }
        (shell, left, right, cmp)
    }

    #[test]
    fn apply_hunk_refuses_stale_comparison_and_sets_status() {
        let (mut shell, left, right, cmp) = shell_with_compare("a\nb\n", "a\nc\n");
        let (ltext, rtext) = {
            let c = shell.compares.get(&cmp).unwrap();
            (c.texts.0.clone(), c.texts.1.clone())
        };

        let left_pos = shell.ws.position(left).unwrap();
        shell.ws.activate(left_pos);
        shell.editor_mut().replace_range(4..4, "x\n");
        let edited_left = shell.tab_text(left).unwrap().1;
        let orig_right = shell.tab_text(right).unwrap().1;

        shell.apply_hunk(cmp, ApplyDir::ToLeft(0), &ltext, &rtext);

        assert_eq!(shell.tab_text(left).unwrap().1, edited_left);
        assert_eq!(shell.tab_text(right).unwrap().1, orig_right);
        assert_eq!(shell.status, Some((shell.t("compare-stale", &[]), true)));
    }

    #[test]
    fn apply_hunk_copies_change_and_undoes_in_one_step() {
        let (mut shell, left, right, cmp) = shell_with_compare("a\nb\n", "a\nc\n");
        let (ltext, rtext) = {
            let c = shell.compares.get(&cmp).unwrap();
            (c.texts.0.clone(), c.texts.1.clone())
        };

        shell.apply_hunk(cmp, ApplyDir::ToLeft(0), &ltext, &rtext);

        assert_eq!(shell.tab_text(left).unwrap().1, "a\nc\n");
        assert_eq!(shell.tab_text(right).unwrap().1, "a\nc\n");

        let left_pos = shell.ws.position(left).unwrap();
        shell.ws.activate(left_pos);
        shell.dispatch(MenuAction::Undo, &egui::Context::default());
        assert_eq!(shell.tab_text(left).unwrap().1, "a\nb\n");
    }
}
