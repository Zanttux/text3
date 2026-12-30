//! Language choice and syntax highlight requests (part of #772).

use super::*;

impl Shell {
    /// Language of a tab: the user's choice, else the file name (a user
    /// language's file names and extensions first, #467), else the first
    /// line of the text.
    pub(super) fn language(&self, id: TabId, ed: &Editor) -> Option<Language> {
        if let Some(choice) = self.lang_override.get(&id) {
            return choice.clone();
        }
        self.detected_language(ed)
    }

    /// The language automatic detection gives a tab.
    pub(super) fn detected_language(&self, ed: &Editor) -> Option<Language> {
        let path = ed.file().map(|f| f.path.as_path());
        if let Some(u) = path.and_then(|p| text3_language::user::detect(&self.user_langs.list, p)) {
            return Some(Language::User(u.clone()));
        }
        path.and_then(Lang::from_path)
            .or_else(|| {
                let rope = ed.document().rope();
                let end = rope.len_chars().min(512);
                Lang::from_content(&rope.slice(..end).to_string())
            })
            .map(Language::Builtin)
    }

    /// Ask for highlighting of the tab in every shown pane (the active tab
    /// without a split) if its text changed, and collect finished results.
    /// The worker wakes the window with each result, so no frames are
    /// asked for while a tab waits (#512).
    pub(super) fn update_syntax(&mut self, ctx: &egui::Context) {
        let done = self
            .syntax
            .as_mut()
            .map(SyntaxWorker::poll)
            .unwrap_or_default();
        for h in done {
            self.take_highlight(h);
        }
        // The active tab and, while the split is shown, the other panes'
        // tabs: a pane that never had focus, as after a restored split, is
        // coloured too (#426). Each tab is requested once per revision, so
        // typing in one pane costs the others nothing. The worker takes
        // the requests in no particular order.
        let mut shown = [self.ws.active().id; MAX_PANES + 1];
        let mut count = 1;
        let split_shown = self.focus_mode.is_none() && !self.ws.active().viewer;
        for pane in self
            .split
            .iter()
            .filter(|_| split_shown)
            .flat_map(|s| s.panes())
        {
            if !shown[..count].contains(&pane.tab) {
                shown[count] = pane.tab;
                count += 1;
            }
        }
        for &id in &shown[..count] {
            self.request_syntax(ctx, id);
        }
        // Their analyses stay with the worker whatever their size (#570);
        // after the requests, which start the worker if needed.
        if let Some(worker) = &mut self.syntax {
            worker.set_shown(&shown[..count]);
        }
    }

    /// Ask for highlighting of tab `id` if its text changed since the last
    /// request, starting the worker (woken frames come from `ctx`) if
    /// needed. Whether it is waiting for spans of its current text: never
    /// without a language, above [`MAX_BYTES`] or once the worker has
    /// stopped, which stay plain.
    pub(super) fn request_syntax(&mut self, ctx: &egui::Context, id: TabId) -> bool {
        let Some(i) = self.ws.position(id) else {
            return false;
        };
        let tab = &self.ws.tabs()[i];
        let rev = tab.editor.document().revision();
        let too_big = tab.editor.document().rope().len_bytes() > MAX_BYTES;
        let stopped = self.syntax.as_ref().is_some_and(SyntaxWorker::stopped);
        let lang = if too_big || stopped {
            None
        } else {
            self.language(id, &tab.editor)
        };
        let asked = self.requested.get(&id).copied();
        let latest = match (lang, asked) {
            (None, _) => None,
            (Some(_), Some(a)) if a.revision == rev => Some(a.seq),
            (Some(lang), _) => {
                let rope = self.ws.tabs()[i].editor.document().rope().clone();
                // The result whose spans the tab holds, and whether it
                // holds that result's folds too (#821).
                let have = self
                    .spans
                    .contains_key(&id)
                    .then(|| self.span_ids.get(&id).map(|s| s.0))
                    .flatten()
                    .map(|r| (r, self.ws.tabs()[i].editor.syntax_folds_held()));
                let worker = self.syntax.get_or_insert_with(|| {
                    let ctx = ctx.clone();
                    SyntaxWorker::start(move || ctx.request_repaint())
                });
                // `None`: the worker has stopped (above `MAX_BYTES`
                // is not asked for).
                let seq = worker.submit_from(id, rev, lang, rope, have);
                if let Some(seq) = seq {
                    self.requested.insert(id, SyntaxAsk { revision: rev, seq });
                }
                seq
            }
        };
        let Some(latest) = latest else {
            // Plain: without a syntax tree, folding goes by indentation.
            if let Some(t) = self.ws.tab_mut(i) {
                t.editor.clear_syntax_folds();
            }
            self.spans.remove(&id);
            self.span_ids.remove(&id);
            // Asked again from scratch if the tab gains a language at
            // this revision (saved as `.txt`, then as `.rs`).
            self.requested.remove(&id);
            return false;
        };
        // Waiting until the latest request's result is in (the spans
        // shown meanwhile are older ones); the worker wakes the window.
        !self.spans.get(&id).is_some_and(|(s, _)| *s == latest)
    }

    /// Use a finished highlight while its tab has a request out. A tab
    /// highlighted again ([`Self::highlight_again`]) has none until the
    /// next frame sends one, and that frame reads the finished results
    /// first: those queued for the old language are dropped (#509). The
    /// worker sends results in the order it makes them, so any later one
    /// is soon replaced by the latest request's.
    /// A result that changes the spans of an earlier one
    /// ([`text3_app::syntax::SpanPatch`], #821) applies to those spans
    /// only; else it is dropped and the tab asked again, for all of them.
    pub(super) fn take_highlight(&mut self, h: Highlighted) {
        if !self.requested.contains_key(&h.tab) {
            return;
        }
        if let Some(patch) = h.patch {
            let base = self.span_ids.get(&h.tab).map(|s| s.0) == Some(patch.base);
            let held = self.spans.get_mut(&h.tab).filter(|_| base);
            let applied = held.is_some_and(|(seq, spans)| {
                let done = patch.apply(spans, h.spans);
                if done {
                    *seq = h.seq;
                }
                done
            });
            if !applied {
                // Not the spans it changes (each result is taken in
                // order, so only after a dropped one): asked again, and
                // the worker sends all of them; the older ones stay shown
                // meanwhile.
                self.span_ids.remove(&h.tab);
                self.requested.remove(&h.tab);
                return;
            }
        } else {
            self.spans.insert(h.tab, (h.seq, h.spans));
        }
        self.span_ids.insert(h.tab, (h.id, h.revision));
        let Some(t) = self.ws.position(h.tab).and_then(|i| self.ws.tab_mut(i)) else {
            return;
        };
        if !h.folds_same {
            t.editor.set_syntax_folds(h.revision, h.folds);
        } else if !t.editor.syntax_folds_unchanged(h.revision) {
            // The folds it leaves out are not those held: asked again
            // with the spans as they are, for the folds alone.
            self.requested.remove(&h.tab);
        }
    }

    /// Highlight tab `id` again on the next frame although its text is the
    /// same: its language, or the language's rules, changed. The old spans
    /// and syntax folds stay until the new ones arrive (no plain frame, no
    /// folds jumping open); results already queued for the old language
    /// are dropped, and the worker wakes the window when the new result
    /// is in.
    pub(super) fn highlight_again(&mut self, id: TabId) {
        self.requested.remove(&id);
    }
}
