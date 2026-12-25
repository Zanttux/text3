//! Change marks in the gutter, Next/Previous Change and Compare with
//! Committed Version (#466). The marks are made by
//! [`text3_app::gitmarks::Worker`], started only once a shown tab has a
//! file and the setting is on, never on the first frame.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use text3_app::gitmarks::{self, Committed, Job, Outcome, Worker};
use text3_tools::changes::{Change, MarkKind};

use super::*;

#[derive(Default)]
pub(super) struct ChangeState {
    pub(super) worker: Option<Worker>,
    /// The latest result per tab, with the revision it was made from.
    pub(super) results: HashMap<TabId, (Revision, Outcome)>,
    /// The revision, file and `HEAD` generation last sent, per tab.
    sent: HashMap<TabId, (Revision, PathBuf, u64)>,
    /// Bumped when `HEAD` may have moved (a save, the window came back):
    /// every tab is sent again when next shown, and the worker looks at
    /// `HEAD` again for each file it caches.
    generation: u64,
    /// Whether the window had focus last frame.
    focused: Option<bool>,
    /// Next (true) or Previous Change waits for this tab's marks.
    pending: Option<(TabId, bool)>,
    /// Compare with Committed Version waits for this tab's committed
    /// text.
    pub(super) compare_pending: Option<TabId>,
}

impl ChangeState {
    /// A tab's marks to draw: its latest result, also while a newer one
    /// is being made (no flicker).
    pub(super) fn marks(&self, id: TabId) -> Option<Arc<Vec<Change>>> {
        match self.results.get(&id) {
            Some((_, Outcome::Marks(m))) if !m.is_empty() => Some(m.clone()),
            _ => None,
        }
    }

    /// `HEAD` may have moved (after a save): look again for every tab.
    pub(super) fn refresh(&mut self) {
        self.generation += 1;
    }

    /// Whether tab `id` is known to have no committed version.
    pub(super) fn known_none(&self, id: TabId) -> bool {
        matches!(self.results.get(&id), Some((_, Outcome::None)))
    }
}

/// How long the measurement waits after typing for marks to be made.
#[cfg(test)]
pub(super) fn settle_for_bench() -> std::time::Duration {
    gitmarks::SETTLE_AFTER + std::time::Duration::from_millis(20)
}

impl Shell {
    fn changes_worker(&mut self) -> &Worker {
        let ctx = self.ctx.clone();
        self.changes
            .worker
            .get_or_insert_with(|| Worker::start(move || ctx.request_repaint()))
    }

    /// Send tab `id` to be compared if its text or file changed since it
    /// was last sent (or `HEAD` may have moved); `compare` also asks for
    /// its committed text.
    fn send_changes(&mut self, id: TabId, now: bool, compare: bool) -> bool {
        let Some(i) = self.ws.position(id) else {
            return true;
        };
        let tab = &self.ws.tabs()[i];
        if tab.viewer {
            return true;
        }
        let Some(path) = tab.editor.file().map(|f| f.path.clone()) else {
            return true;
        };
        let rev = tab.editor.document().revision();
        let generation = self.changes.generation;
        let same = self
            .changes
            .sent
            .get(&id)
            .is_some_and(|(r, p, g)| *r == rev && *p == path && *g == generation);
        if same && !now {
            return true;
        }
        let compare = compare.then(|| match tab.editor.line_ending() {
            text3_core::LineEnding::CrLf => Some("\r\n"),
            text3_core::LineEnding::Lf => Some("\n"),
            text3_core::LineEnding::Cr => Some("\r"),
            _ => None,
        });
        let job = Job {
            tab: id,
            revision: rev,
            path: path.clone(),
            encoding: tab.editor.encoding(),
            rope: tab.editor.document().rope().clone(),
            generation,
            now,
            compare,
        };
        if !self.changes_worker().submit(job) {
            return false;
        }
        self.changes.sent.insert(id, (rev, path, generation));
        true
    }

    /// Collect finished marks (before the editor draws them) and run a
    /// Next/Previous Change that waited for them.
    pub(super) fn update_changes(&mut self) {
        let done = self
            .changes
            .worker
            .as_ref()
            .map(Worker::poll)
            .unwrap_or_default();
        for d in done {
            if self.ws.position(d.tab).is_none() {
                continue;
            }
            self.changes.results.insert(d.tab, (d.revision, d.outcome));
            if let Some(text) = d.committed
                && self.changes.compare_pending == Some(d.tab)
            {
                self.changes.compare_pending = None;
                // Only into the tab it was asked for.
                if self.ws.active().id == d.tab {
                    self.open_committed(text);
                }
            }
        }
        if self.changes.worker.is_some() {
            let ws = &self.ws;
            self.changes
                .results
                .retain(|id, _| ws.position(*id).is_some());
            self.changes.sent.retain(|id, _| ws.position(*id).is_some());
        }
        if let Some((id, forward)) = self.changes.pending {
            let current = self
                .ws
                .position(id)
                .map(|i| self.ws.tabs()[i].editor.document().revision());
            if current.is_none() || self.ws.active().id != id {
                self.changes.pending = None;
            } else if self.changes.results.get(&id).map(|r| r.0) == current {
                self.changes.pending = None;
                self.step_change(forward);
            }
        }
    }

    /// Send the shown tabs whose text changed, after the editor took this
    /// frame's keys (else the last key's text would wait for a later
    /// frame). Nothing while the setting is off, nothing on the first
    /// frame.
    pub(super) fn send_changes_shown(&mut self, ctx: &egui::Context) {
        if !self.settings.change_marks {
            return;
        }
        let focused = ctx.input(|i| i.focused);
        if self.changes.focused == Some(false) && focused {
            self.changes.generation += 1;
        }
        self.changes.focused = Some(focused);
        if ctx.cumulative_frame_nr() == 0 {
            // Off the first frame: look once start-up has settled.
            if self.ws.active().editor.file().is_some() {
                ctx.request_repaint_after(gitmarks::SETTLE_AFTER);
            }
            return;
        }
        let mut shown = vec![self.ws.active().id];
        if self.focus_mode.is_none() && !self.ws.active().viewer {
            for pane in self.split.iter().flat_map(|s| s.panes()) {
                if !shown.contains(&pane.tab) {
                    shown.push(pane.tab);
                }
            }
        }
        for id in shown {
            self.send_changes(id, false, false);
        }
    }

    /// The active tab's document is over the marks' size limit.
    fn changes_too_large(&self) -> bool {
        let rope = self.editor().document().rope();
        gitmarks::too_large(rope.len_bytes(), rope.len_lines())
    }

    /// Next (`forward`) or Previous Change: at once when the marks are
    /// current, else once they are (made now, also with the setting off).
    pub(super) fn next_change(&mut self, forward: bool) {
        let id = self.ws.active().id;
        if self.editor().file().is_none() {
            self.status = Some((self.t("change-not-committed", &[]), false));
            return;
        }
        if self.changes_too_large() {
            self.status = Some((self.t("change-too-large", &[]), false));
            return;
        }
        let rev = self.editor().document().revision();
        if self.changes.results.get(&id).map(|r| r.0) == Some(rev) {
            self.step_change(forward);
        } else {
            self.changes.pending = Some((id, forward));
            self.send_changes(id, true, false);
        }
    }

    /// Move to the next or previous change with the active tab's current
    /// marks, and say where the caret went.
    fn step_change(&mut self, forward: bool) {
        let id = self.ws.active().id;
        let outcome = match self.changes.results.get(&id) {
            Some((_, o)) => o.clone(),
            None => return,
        };
        let list = match outcome {
            Outcome::None => {
                self.status = Some((self.t("change-not-committed", &[]), false));
                return;
            }
            Outcome::TooLarge => {
                self.status = Some((self.t("change-too-large", &[]), false));
                return;
            }
            Outcome::Marks(list) => list,
        };
        let rope = self.editor().document().rope();
        let line_count = rope.len_lines();
        let from = rope.char_to_line(self.editor().selections().primary().head);
        let Some((k, _wrapped)) = text3_tools::changes::step(&list, line_count, from, forward)
        else {
            self.status = Some((self.t("change-none", &[]), false));
            return;
        };
        let change = &list[k];
        let line = change.line(line_count);
        self.go_to_bookmark(line);
        let index = ("index", ((k + 1) as i64).into());
        let total = ("total", (list.len() as i64).into());
        let msg = match change.kind {
            MarkKind::Deleted if change.lines.start >= line_count => {
                self.t("change-deleted-end", &[index, total])
            }
            MarkKind::Deleted => self.t(
                "change-deleted",
                &[index, total, ("line", ((line + 1) as i64).into())],
            ),
            kind => {
                let id = if kind == MarkKind::Added {
                    "change-added"
                } else {
                    "change-changed"
                };
                let n = change.lines.len();
                self.t(
                    id,
                    &[
                        index,
                        total,
                        ("count", (n as i64).into()),
                        ("first", ((change.lines.start + 1) as i64).into()),
                        ("last", (change.lines.end as i64).into()),
                    ],
                )
            }
        };
        self.status = Some((msg, false));
    }

    /// Tools › Compare › Compare with Committed Version: the existing
    /// comparison with the file's version in `HEAD` on the right, its
    /// line ends matched to the document's. Read on the worker (`HEAD`
    /// looked at again); the tab opens when the text arrives.
    pub(super) fn compare_committed(&mut self) {
        let id = self.ws.active().id;
        if self.editor().file().is_none() {
            return;
        }
        if self.changes_too_large() {
            self.status = Some((self.t("change-too-large", &[]), false));
            return;
        }
        self.changes.generation += 1;
        if self.send_changes(id, true, true) {
            self.changes.compare_pending = Some(id);
        } else {
            // The reader could not start: say so, do not fail silently.
            self.status = Some((self.t("compare-committed-unavailable", &[]), false));
        }
    }

    /// Show the committed text a Compare with Committed Version asked for.
    fn open_committed(&mut self, text: Committed) {
        match text {
            Committed::Text(text) => {
                let label = self.t("compare-committed-label", &[]);
                self.start_compare(Side::Text { label, text });
            }
            Committed::TooLarge => {
                self.status = Some((self.t("change-too-large", &[]), false));
            }
            Committed::None => {
                self.status = Some((self.t("change-not-committed", &[]), false));
            }
        }
    }
}
