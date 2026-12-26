//! Change marks in the gutter, Next/Previous Change and Compare with
//! Committed Version (#466). The marks are made by
//! [`text3_app::gitmarks::Worker`], started only once a shown tab has a
//! file and the setting is on, never on the first frame.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use text3_app::gitmarks::{self, Committed, Job, Outcome, StageResult, Worker};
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
    /// A change command waits for this tab's marks.
    pending: Option<(TabId, Pending)>,
    /// The committed text a Discard Change waits for, with the tab and
    /// revision it was read for.
    discard_base: Option<(TabId, Revision, Committed)>,
    /// The Stage Change running, if any.
    staging: Option<Staging>,
    /// Compare with Committed Version waits for this tab's committed
    /// text.
    pub(super) compare_pending: Option<TabId>,
}

/// A Stage Change running on its own thread.
struct Staging {
    index: usize,
    total: usize,
    /// The document had unsaved edits: the staged text is the editor's.
    unsaved: bool,
    rx: std::sync::mpsc::Receiver<StageResult>,
}

/// What a waiting change command does with the marks when they arrive.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pending {
    /// Next (true) or Previous Change.
    Step(bool),
    Stage,
    Discard,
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
            if let Some(text) = d.committed {
                if self.changes.compare_pending == Some(d.tab) {
                    self.changes.compare_pending = None;
                    // Only into the tab it was asked for.
                    if self.ws.active().id == d.tab {
                        self.open_committed(text);
                    }
                } else if self.changes.pending == Some((d.tab, Pending::Discard)) {
                    self.changes.discard_base = Some((d.tab, d.revision, text));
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
        if let Some((id, kind)) = self.changes.pending {
            let current = self
                .ws
                .position(id)
                .map(|i| self.ws.tabs()[i].editor.document().revision());
            if current.is_none() || self.ws.active().id != id {
                self.changes.pending = None;
            } else if self.changes.results.get(&id).map(|r| r.0) == current {
                let base_ready = self
                    .changes
                    .discard_base
                    .as_ref()
                    .is_some_and(|(t, r, _)| *t == id && Some(*r) == current);
                if kind != Pending::Discard || base_ready {
                    self.changes.pending = None;
                    match kind {
                        Pending::Step(forward) => self.step_change(forward),
                        Pending::Stage => self.stage_change_now(id),
                        Pending::Discard => self.discard_change_now(id),
                    }
                }
            }
        }
        self.finish_staging();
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
            self.changes.pending = Some((id, Pending::Step(forward)));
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

impl Shell {
    /// Stage Change (`stage`) or Discard Change for the change at the
    /// caret (#929): the marks and, for Discard, the committed text are
    /// made fresh first (`HEAD` looked at again), then the command runs.
    pub(super) fn change_command(&mut self, stage: bool) {
        let id = self.ws.active().id;
        if self.editor().file().is_none() {
            self.status = Some((self.t("change-not-committed", &[]), false));
            return;
        }
        if self.changes_too_large() {
            self.status = Some((self.t("change-too-large", &[]), false));
            return;
        }
        if stage
            && !matches!(
                self.editor().encoding(),
                text3_io::TextEncoding::Utf8 | text3_io::TextEncoding::Utf8Bom
            )
        {
            self.status = Some((self.t("change-err-encoding", &[]), true));
            return;
        }
        if stage {
            if text3_app::MAC_STORE {
                return;
            }
            if text3_io::gitindex::known() == Some(false) {
                self.status = Some((self.t("change-err-no-git", &[]), true));
                return;
            }
        }
        if self.changes.staging.is_some() {
            return;
        }
        self.changes.generation += 1;
        self.changes.pending = Some((
            id,
            if stage {
                Pending::Stage
            } else {
                Pending::Discard
            },
        ));
        self.changes.discard_base = None;
        if !self.send_changes(id, true, !stage) {
            self.changes.pending = None;
            self.status = Some((self.t("change-err-no-git", &[]), true));
        }
    }

    /// Whether Stage and Discard Change apply at the caret: a file with a
    /// committed version, within the size limit, with a change there.
    pub(super) fn change_command_enabled(&self, stage: bool) -> bool {
        if stage {
            if text3_app::MAC_STORE {
                return false;
            }
            // Look for `git` once, off this thread and after the first
            // frame (menus and the palette are only asked then).
            let ctx = self.ctx.clone();
            text3_io::gitindex::probe_in_background(move || ctx.request_repaint());
            if text3_io::gitindex::known() == Some(false) {
                return false;
            }
        }
        let id = self.ws.active().id;
        if self.changes_too_large() {
            return false;
        }
        match self.changes.results.get(&id) {
            Some((_, Outcome::Marks(list))) => {
                let rope = self.editor().document().rope();
                let line = rope.char_to_line(self.editor().selections().primary().head);
                text3_tools::changes::at_line(list, rope.len_lines(), line).is_some()
            }
            Some(_) => false,
            None => true,
        }
    }

    /// The change at the caret in tab `id`'s current marks, with its
    /// number and the count.
    fn change_at_caret(&mut self, id: TabId) -> Option<(Change, usize, usize)> {
        let list = match self.changes.results.get(&id) {
            Some((_, Outcome::Marks(list))) => list.clone(),
            Some((_, Outcome::TooLarge)) => {
                self.status = Some((self.t("change-too-large", &[]), false));
                return None;
            }
            _ => {
                self.status = Some((self.t("change-not-committed", &[]), false));
                return None;
            }
        };
        let rope = self.editor().document().rope();
        let line = rope.char_to_line(self.editor().selections().primary().head);
        let Some(k) = text3_tools::changes::at_line(&list, rope.len_lines(), line) else {
            self.status = Some((self.t("change-none-here", &[]), false));
            return None;
        };
        Some((list[k].clone(), k + 1, list.len()))
    }

    fn stage_change_now(&mut self, id: TabId) {
        let Some((change, index, total)) = self.change_at_caret(id) else {
            return;
        };
        let Some(path) = self.editor().file().map(|f| f.path.clone()) else {
            return;
        };
        let ctx = self.ctx.clone();
        let rx = gitmarks::stage_in_background(
            path,
            self.editor().encoding(),
            self.editor().document().rope().clone(),
            change,
            move || ctx.request_repaint(),
        );
        let unsaved = self.editor().document().is_dirty();
        self.changes.staging = Some(Staging {
            index,
            total,
            unsaved,
            rx,
        });
    }

    /// Show what a finished staging did.
    fn finish_staging(&mut self) {
        let Some(st) = &self.changes.staging else {
            return;
        };
        let (index, total, unsaved) = (st.index, st.total, st.unsaved);
        let result = match st.rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => StageResult::Failed("stopped".into()),
        };
        self.changes.staging = None;
        let n = ("index", (index as i64).into());
        let t = ("total", (total as i64).into());
        let (msg, error) = match result {
            StageResult::Staged => {
                let id = if unsaved {
                    "change-staged-unsaved"
                } else {
                    "change-staged"
                };
                (self.t(id, &[n, t]), false)
            }
            StageResult::Already => (self.t("change-already-staged", &[n]), false),
            StageResult::NotCommitted => (self.t("change-not-committed", &[]), false),
            StageResult::Encoding => (self.t("change-err-encoding", &[]), true),
            StageResult::NoGit => (self.t("change-err-no-git", &[]), true),
            StageResult::Locked => (self.t("change-err-locked", &[]), true),
            StageResult::Conflict => (self.t("change-err-conflict", &[]), true),
            StageResult::TooLarge => (self.t("change-too-large", &[]), false),
            StageResult::Failed(reason) => (
                self.t("change-err-failed", &[("reason", reason.into())]),
                true,
            ),
        };
        self.status = Some((msg, error));
    }

    /// Replace the change at the caret with the committed lines, as one
    /// ordinary edit (Undo brings it back). The file is not written.
    fn discard_change_now(&mut self, id: TabId) {
        let Some((change, index, total)) = self.change_at_caret(id) else {
            return;
        };
        let base = match self.changes.discard_base.take() {
            Some((t, _, Committed::Text(text))) if t == id => text,
            _ => {
                self.status = Some((self.t("change-not-committed", &[]), false));
                return;
            }
        };
        let brk = match self.editor().line_ending() {
            text3_core::LineEnding::CrLf => "\r\n",
            text3_core::LineEnding::Cr => "\r",
            _ => "\n",
        };
        let base_lines = text3_tools::changes::lines(&base);
        let rope = self.editor().document().rope().clone();
        let s = change.lines.start;
        let sep_before = if s > 0 && s < rope.len_lines() + 1 {
            let line = rope.line(s - 1).to_string();
            let content = text3_tools::changes::lines(&line)
                .first()
                .map_or(0, |l| l.chars().count());
            line.chars().skip(content).collect()
        } else {
            String::new()
        };
        let (range, text) = text3_tools::changes::discard_edit(
            &change,
            &base_lines,
            rope.len_lines(),
            rope.len_chars(),
            |l| rope.line_to_char(l),
            &sep_before,
            brk,
        );
        self.editor_mut().replace_range(range, &text);
        let last = self
            .editor()
            .document()
            .rope()
            .len_lines()
            .saturating_sub(1);
        self.go_to_bookmark(s.min(last));
        let msg = self.t(
            "change-discarded",
            &[
                ("index", (index as i64).into()),
                ("total", (total as i64).into()),
            ],
        );
        self.status = Some((msg, false));
    }
}
