//! Vim mode's `/` and `?` search and `:` command line (#960). Search hooks
//! into the Find bar's own matches (so highlights, the count and the
//! screen-reader announcements are Find's); the `:` line maps onto
//! existing commands. Nothing here runs while Vim mode is off: the prompt
//! only exists after a Normal-mode key opened it.

use super::*;
use text3_core::vim::{Mode, NO_MATCH, Notice, Prompt, Request};
use text3_core::vim_line::{Ex, match_from, operator_match, parse_ex};

/// The open prompt: a real text field above the status bar.
pub(super) struct VimPrompt {
    kind: Prompt,
    text: String,
    tab: TabId,
    /// Where the caret was, and the search starts from.
    origin: usize,
    /// The selection it opened on (anchor, head); Esc and a miss go back.
    restore: (usize, usize),
    /// The text it was in: an operator's search does not act on another.
    revision: text3_core::Revision,
    /// The pane slot of the view whose operator or Visual selection asked
    /// for this search; `None` for a plain search or a command line.
    operator: Option<usize>,
    /// That search extends a Visual selection.
    visual: bool,
    /// The selection the prompt itself last left.
    selection: (usize, usize),
    /// The text field, once drawn.
    field: Option<egui::Id>,
    /// The Find bar as it was, restored by Esc.
    find_was_open: bool,
    find_pattern: String,
    /// The text last handed to Find.
    applied: Option<String>,
    /// A background search is running: jump when it is done.
    jump_due: bool,
    focus: bool,
    announcer: crate::barwidgets::Announcer,
}

enum Outcome {
    Keep,
    Accept,
    Cancel,
}

impl Shell {
    /// What the Vim layer asked of the shell this frame.
    pub(super) fn vim_request(&mut self, req: Request) {
        match req {
            Request::Prompt(kind) => {
                let tab = self.ws.active().id;
                // A search opened here is not for an operator elsewhere.
                let slot = self.vim_slot();
                for (other, view) in self.vim_views() {
                    if other != (slot, tab) {
                        view.vim_cancel_search();
                    }
                }
                let operator = self.vim_search_count().map(|_| slot);
                let visual = self.vim_visual();
                let origin = self.vim_search_origin();
                let caret = self.editor().selections().primary();
                let selection = (caret.anchor, caret.head);
                self.vim_prompt = Some(VimPrompt {
                    kind,
                    text: String::new(),
                    tab,
                    origin,
                    restore: selection,
                    operator,
                    visual,
                    selection,
                    field: None,
                    revision: self.editor().document().revision(),
                    find_was_open: self.find.open,
                    find_pattern: self.find.query.pattern.clone(),
                    applied: None,
                    jump_due: false,
                    focus: true,
                    announcer: Default::default(),
                });
            }
            Request::Step { backward, count } => {
                let operator = self.vim_search_count().is_some();
                if self.find.query.pattern.is_empty() {
                    self.vim_answer(NO_MATCH);
                    let said = self.t("vim-no-search", &[]);
                    self.vim_say_miss(said);
                    return;
                }
                self.find.open = true;
                let tab = self.ws.active().id;
                self.find.refresh(tab, &self.ws.active().editor, &self.ctx);
                let from = self.vim_search_origin();
                if operator {
                    self.vim_operate(from, backward, count);
                } else {
                    self.vim_land(from, backward, count);
                }
            }
        }
    }

    /// Say why keys do nothing while the focused view ignores them, and
    /// take the words away once it no longer does (#1276).
    pub(super) fn vim_deaf_status(&mut self, was_deaf: bool) {
        // Nothing to do, or to pay, while Vim mode is off.
        if !self.settings.vim_keys && !was_deaf {
            return;
        }
        let deaf = self.vim_deaf();
        if !deaf && self.status.is_none() {
            return;
        }
        let press = self.t("vim-press-esc", &[]);
        let said = self
            .status
            .as_ref()
            .is_some_and(|(s, _)| s.ends_with(&press));
        if !deaf {
            if said {
                self.status = None;
            }
        } else if !said && (!was_deaf || self.status.is_none()) {
            self.status = Some((press, true));
        }
    }

    /// Say what became of a macro (#1290).
    pub(super) fn vim_notice(&mut self, notice: Notice) {
        let (id, name) = match notice {
            Notice::NotKept(c) => ("vim-macro-not-kept", c),
            Notice::Missing('@') => ("vim-macro-none-yet", '@'),
            Notice::Missing(c) => ("vim-macro-missing", c),
            Notice::Ended => ("vim-macro-ended", ' '),
        };
        let said = self.t(id, &[("name", name.to_string().into())]);
        self.status = Some((said, true));
    }

    fn vim_deaf(&mut self) -> bool {
        let id = self.ws.active().id;
        self.active_view(id).vim_deaf()
    }

    /// Say why a search did nothing, and that keys are now ignored if so.
    fn vim_say_miss(&mut self, mut said: String) {
        if self.vim_deaf() {
            said = format!("{said} \u{b7} {}", self.t("vim-press-esc", &[]));
        }
        self.status = Some((said, true));
    }

    /// Whether Vim keys wait for the rest of a command, or are ignored:
    /// Esc ends that first.
    pub(super) fn vim_pending(&mut self) -> bool {
        let id = self.ws.active().id;
        let state = self.active_view(id).vim_state();
        state.is_some_and(|(_, pending)| !pending.is_empty())
    }

    /// Whether the focused view's Vim layer is in Insert mode.
    pub(super) fn vim_inserting(&mut self) -> bool {
        let id = self.ws.active().id;
        let state = self.active_view(id).vim_state();
        state.is_some_and(|(mode, _)| mode == text3_core::vim::Mode::Insert)
    }

    fn vim_visual(&mut self) -> bool {
        let id = self.ws.active().id;
        let state = self.active_view(id).vim_state();
        state.is_some_and(|(mode, _)| matches!(mode, Mode::Visual | Mode::VisualLine))
    }

    /// Where a search starts: the caret, or the character under Visual
    /// mode's block caret, as a forward selection's head is one past it.
    fn vim_search_origin(&mut self) -> usize {
        let caret = self.editor().selections().primary();
        if caret.head > caret.anchor && self.vim_visual() {
            let rope = self.editor().document().rope();
            text3_core::vim::last_char(rope, caret.anchor, caret.head)
        } else {
            caret.head
        }
    }

    fn vim_search_count(&mut self) -> Option<usize> {
        let id = self.ws.active().id;
        self.active_view(id).vim_search_count()
    }

    pub(super) fn vim_slot(&self) -> usize {
        self.split.as_ref().map_or(0, |s| s.focused().slot)
    }

    /// Every view with its pane slot and tab.
    fn vim_views(&mut self) -> impl Iterator<Item = ((usize, TabId), &mut EditorView)> {
        let first = self.views.iter_mut().map(|(&id, v)| ((0, id), v));
        first.chain(self.pane_views.iter_mut().map(|(&key, v)| (key, v)))
    }

    /// Drop the operator that waits for a search in tab `tab`.
    fn vim_cancel_search(&mut self, tab: TabId) {
        for ((_, id), view) in self.vim_views() {
            if id == tab {
                view.vim_cancel_search();
            }
        }
    }

    /// An operator is given up once it could act somewhere else than where
    /// it was typed: the caret or the text was changed by other means,
    /// another pane has the focus, or the view gave the operator up. A
    /// plain prompt has none to lose.
    fn vim_operator_lost(&mut self, prompt: &VimPrompt) -> bool {
        let Some(slot) = prompt.operator else {
            return false;
        };
        let caret = self.editor().selections().primary();
        slot != self.vim_slot()
            || self.editor().document().revision() != prompt.revision
            || (caret.anchor, caret.head) != prompt.selection
            || self.vim_search_count().is_none()
    }

    /// Give that operator up. While the keyboard is in the prompt it stays
    /// open as a plain search: what is still typed is a pattern, and in the
    /// editor it would run as commands. Otherwise the prompt is over, and
    /// the caret goes back if only the prompt had moved it; Find stays, as
    /// the user may have typed in it. Returns whether the prompt stays.
    fn vim_drop_operator(&mut self, prompt: &mut VimPrompt, ctx: &egui::Context) -> bool {
        self.vim_cancel_search(prompt.tab);
        prompt.operator = None;
        let caret = self.editor().selections().primary();
        let moved = (caret.anchor, caret.head) != prompt.selection;
        if moved {
            prompt.origin = caret.head;
            prompt.restore = (caret.head, caret.head);
        }
        let len = self.editor().document().rope().len_chars();
        prompt.origin = prompt.origin.min(len);
        prompt.restore = (prompt.restore.0.min(len), prompt.restore.1.min(len));
        ctx.request_repaint();
        if prompt.field.is_none() || ctx.memory(|m| m.focused()) == prompt.field {
            return true;
        }
        if !moved {
            let (anchor, head) = prompt.restore;
            self.editor_mut().set_selection(anchor, head);
        }
        false
    }

    /// The pending operator up to the `count`th match from `from` (#1269).
    /// Searched here and now: Find's list of a large document may still be
    /// the previous search's, and a wrong match would change text.
    fn vim_operate(&mut self, from: usize, backward: bool, count: usize) {
        // A Visual selection stays: the match moves its head.
        if !self.vim_visual() {
            self.editor_mut().set_selection(from, from);
        }
        let rope = self.editor().document().rope();
        let to = self
            .find
            .matcher()
            .and_then(|m| operator_match(&m.find_all(rope), from, backward, count));
        // The layer is told of a miss too: after `c` the text typed next
        // must not run as commands.
        self.vim_answer(to.unwrap_or(NO_MATCH));
        if to.is_some() {
            let id = self.ws.active().id;
            self.active_view(id).reveal();
        } else {
            let pattern = self.find.query.pattern.clone();
            let said = self.t("vim-not-found", &[("pattern", pattern.into())]);
            self.vim_say_miss(said);
        }
    }

    /// The match, or [`NO_MATCH`], for the search the focused view waits on.
    fn vim_answer(&mut self, to: usize) {
        let id = self.ws.active().id;
        let slot = self.vim_slot();
        let view = if slot == 0 {
            self.views.entry(id).or_default()
        } else {
            self.pane_views.entry((slot, id)).or_default()
        };
        if let Some(req) = view.vim_search_to(&mut self.ws.active_mut().editor, to) {
            self.vim_request(req);
        }
    }

    /// Put the caret on the `count`th match from `from`; say which one it
    /// is, or that there is none (read out by screen readers as a status).
    fn vim_land(&mut self, from: usize, backward: bool, count: usize) -> bool {
        let ranges = &self.find.matches.ranges;
        let Some(i) = match_from(ranges, from, backward, count) else {
            let pattern = self.find.query.pattern.clone();
            self.status = Some((
                self.t("vim-not-found", &[("pattern", pattern.into())]),
                true,
            ));
            return false;
        };
        let (start, total) = (ranges[i].start, ranges.len());
        self.editor_mut().set_selection(start, start);
        let id = self.ws.active().id;
        self.active_view(id).reveal();
        let args = [
            ("current", (i as i64 + 1).into()),
            ("total", (total as i64).into()),
        ];
        self.status = Some((self.t("find-count-current", &args), false));
        true
    }

    /// Draw the prompt above the status bar and act on its keys.
    pub(super) fn vim_prompt_ui(&mut self, ui: &mut egui::Ui) {
        let Some(mut prompt) = self.vim_prompt.take() else {
            return;
        };
        if prompt.tab != self.ws.active().id || self.dialog.is_some() {
            self.vim_close_prompt(&prompt, false);
            return;
        }
        let ctx = ui.ctx().clone();
        if self.vim_operator_lost(&prompt) && !self.vim_drop_operator(&mut prompt, &ctx) {
            return;
        }
        let search = matches!(prompt.kind, Prompt::Search { .. });
        let (glyph, name) = match prompt.kind {
            Prompt::Search { backward: false } => ("/", "vim-label-search"),
            Prompt::Search { backward: true } => ("?", "vim-label-search-back"),
            Prompt::Command | Prompt::Ignored => (":", "vim-label-command"),
        };
        let name = self.t(name, &[]);
        // A search started in a background thread lands when it is done.
        if search && prompt.jump_due && !self.find.searching() {
            prompt.jump_due = false;
            self.vim_incremental_jump(&mut prompt);
        }
        let mut outcome = Outcome::Keep;
        let mut edited = false;
        let mut status = String::new();
        if search && prompt.applied.is_some() {
            status = self.vim_search_status(&prompt);
        }
        let p = theme::palette(&ctx);
        egui::Panel::bottom("vim-prompt")
            .frame(
                egui::Frame::NONE
                    .fill(p.surface)
                    .inner_margin(egui::Margin::symmetric(4, 2)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(glyph).monospace());
                    let id = ui.make_persistent_id("text3-vim-prompt");
                    prompt.field = Some(id);
                    // Before the field reads this frame's events: they may
                    // already hold what was typed after `/` (#1267).
                    if std::mem::take(&mut prompt.focus) {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    let field = egui::TextEdit::singleline(&mut prompt.text)
                        .id(id)
                        .font(egui::TextStyle::Monospace)
                        .frame(egui::Frame::NONE)
                        .desired_width(crate::barwidgets::field_width(ui));
                    let r = ui.add(field);
                    crate::barwidgets::name_field(ui, &r, &name);
                    edited = r.changed();
                    let (enter, esc) = ui.input(|i| {
                        (
                            i.key_pressed(egui::Key::Enter),
                            i.key_pressed(egui::Key::Escape),
                        )
                    });
                    // The key is used up here: a dialog this very command
                    // opens (`:q` on unsaved changes) must not take the
                    // same Enter as its default button.
                    let none = egui::Modifiers::NONE;
                    if esc && (r.has_focus() || r.lost_focus()) {
                        ui.input_mut(|i| i.consume_key(none, egui::Key::Escape));
                        outcome = Outcome::Cancel;
                    } else if enter && r.lost_focus() {
                        ui.input_mut(|i| i.consume_key(none, egui::Key::Enter));
                        outcome = Outcome::Accept;
                    }
                    if search {
                        ui.label(egui::RichText::new(&status).color(p.muted));
                        prompt
                            .announcer
                            .show(ui, egui::Id::unique("text3-vim-search"), &status);
                    }
                });
            });
        if edited && search {
            self.vim_apply_text(&mut prompt, &ctx);
        }
        match outcome {
            Outcome::Keep => self.vim_prompt = Some(prompt),
            Outcome::Cancel => self.vim_close_prompt(&prompt, true),
            Outcome::Accept => self.vim_accept(prompt, &ctx),
        }
    }

    /// "3 of 12", "No results": Find's own words for the live result.
    fn vim_search_status(&self, prompt: &VimPrompt) -> String {
        if prompt.text.is_empty() || self.find.searching() {
            return String::new();
        }
        let n = self.find.matches.ranges.len() as i64;
        if n == 0 {
            return self.t("find-no-results", &[]);
        }
        self.t("find-count", &[("total", n.into())])
    }

    /// Hand the typed text to Find (matches and highlights follow) and
    /// show the first match from where the search began.
    fn vim_apply_text(&mut self, prompt: &mut VimPrompt, ctx: &egui::Context) {
        self.find.query.pattern.clone_from(&prompt.text);
        self.find.open = true;
        prompt.applied = Some(prompt.text.clone());
        let tab = self.ws.active().id;
        self.find.refresh(tab, &self.ws.active().editor, ctx);
        if self.find.searching() {
            prompt.jump_due = true;
            ctx.request_repaint();
        } else {
            self.vim_incremental_jump(prompt);
        }
    }

    fn vim_incremental_jump(&mut self, prompt: &mut VimPrompt) {
        let Prompt::Search { backward } = prompt.kind else {
            return;
        };
        // A Visual selection is extended when the search is accepted; Find
        // highlights the matches meanwhile.
        if prompt.visual && prompt.operator.is_some() {
            return;
        }
        let at = match_from(&self.find.matches.ranges, prompt.origin, backward, 1)
            .map_or(prompt.origin, |i| self.find.matches.ranges[i].start);
        self.editor_mut().set_selection(at, at);
        prompt.selection = (at, at);
        let id = self.ws.active().id;
        self.active_view(id).reveal();
    }

    /// Close the prompt; `restore`: put Find and the caret back (Esc).
    fn vim_close_prompt(&mut self, prompt: &VimPrompt, restore: bool) {
        // An operator waiting for this search goes with it.
        self.vim_cancel_search(prompt.tab);
        if restore {
            let (anchor, head) = prompt.restore;
            self.editor_mut().set_selection(anchor, head);
            self.find.query.pattern.clone_from(&prompt.find_pattern);
            self.find.open = prompt.find_was_open;
        }
        self.focus_active();
    }

    fn vim_accept(&mut self, mut prompt: VimPrompt, ctx: &egui::Context) {
        match prompt.kind {
            Prompt::Search { backward } => {
                if prompt.text.is_empty() {
                    if prompt.operator.is_some()
                        && let Some(count) = self.vim_search_count()
                    {
                        return self.vim_search_again(&prompt, backward, count, ctx);
                    }
                    return self.vim_close_prompt(&prompt, true);
                }
                // The prompt's own text: Find's field may say another.
                self.vim_apply_text(&mut prompt, ctx);
                self.focus_active();
                // `vim_operator_lost` has just checked the pane and caret.
                if prompt.operator.is_some()
                    && let Some(count) = self.vim_search_count()
                {
                    self.vim_operate(prompt.origin, backward, count);
                } else if !self.vim_land(prompt.origin, backward, 1) {
                    let (anchor, head) = prompt.restore;
                    self.editor_mut().set_selection(anchor, head);
                }
            }
            Prompt::Command => {
                self.focus_active();
                let ex = parse_ex(&prompt.text);
                self.vim_ex(ex, ctx);
            }
            // Not run: say so, or `:w` would seem to have saved.
            Prompt::Ignored => {
                self.focus_active();
                if !prompt.text.is_empty() {
                    let text = format!(":{}", prompt.text);
                    self.status =
                        Some((self.t("vim-not-a-command", &[("text", text.into())]), true));
                }
            }
        }
    }

    /// An empty pattern for a waiting operator or Visual selection: the
    /// last search again, as in Vim.
    fn vim_search_again(
        &mut self,
        prompt: &VimPrompt,
        backward: bool,
        count: usize,
        ctx: &egui::Context,
    ) {
        self.focus_active();
        self.find.query.pattern.clone_from(&prompt.find_pattern);
        if prompt.find_pattern.is_empty() {
            self.find.open = prompt.find_was_open;
            self.vim_answer(NO_MATCH);
            let said = self.t("vim-no-search", &[]);
            self.vim_say_miss(said);
            return;
        }
        self.find.open = true;
        let tab = self.ws.active().id;
        self.find.refresh(tab, &self.ws.active().editor, ctx);
        self.vim_operate(prompt.origin, backward, count);
    }

    /// Run a command line: each command is an existing command, so unsaved
    /// changes are asked about exactly as for Close Tab.
    fn vim_ex(&mut self, ex: Ex, ctx: &egui::Context) {
        match ex {
            Ex::Write => {
                self.save();
            }
            Ex::Quit => self.dispatch(MenuAction::CloseTab, ctx),
            Ex::WriteQuit => {
                // Only a save that went through closes; a Save As dialog
                // that was dismissed leaves the tab as it is.
                if self.save() {
                    self.dispatch(MenuAction::CloseTab, ctx);
                }
            }
            Ex::Edit(None) => self.dispatch(MenuAction::Open, ctx),
            Ex::Edit(Some(path)) => {
                let mut path = std::path::PathBuf::from(path);
                if path.is_relative()
                    && let Some(dir) = self.editor().file().and_then(|f| f.path.parent())
                {
                    path = dir.join(path);
                }
                self.open(&path);
            }
            Ex::Line(n) => {
                self.go_to_line_column(n.saturating_sub(1), 0);
                let id = self.ws.active().id;
                self.active_view(id).reveal();
            }
            Ex::Unknown(text) => {
                self.status = Some((self.t("vim-not-a-command", &[("text", text.into())]), true));
            }
        }
    }
}
