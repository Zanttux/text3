//! Explicit bracket navigation. The visible outline uses a short bounded
//! search; navigation may need to reach across a whole file, so it runs on
//! an immutable rope snapshot off the UI thread.

use super::*;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

const MAX_SCAN_CHARS: usize = 10_000_000;

pub(super) struct Pending {
    tab: TabId,
    revision: Revision,
    selections: text3_core::Selections,
    pane: Option<usize>,
    rx: Receiver<Option<Vec<(usize, usize)>>>,
    cancelled: Arc<AtomicBool>,
    select_inside: bool,
}

impl Shell {
    pub(super) fn start_bracket_jump(&mut self, select_inside: bool, ctx: &egui::Context) {
        if !self.enabled(MenuAction::GoToMatchingBracket) {
            return;
        }
        if let Some(old) = self.bracket_jump.take() {
            old.cancelled.store(true, Ordering::Relaxed);
        }
        let ed = self.editor();
        let rope = ed.document().rope().clone();
        let selections = ed.selections().clone();
        let carets: Vec<_> = selections.iter().map(|s| s.head).collect();
        let (tx, rx) = mpsc::channel();
        let wake = ctx.clone();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        std::thread::spawn(move || {
            let result = text3_core::selection::bracket_pairs(
                &rope,
                &carets,
                MAX_SCAN_CHARS,
                &worker_cancelled,
            );
            let _ = tx.send(result);
            wake.request_repaint();
        });
        self.bracket_jump = Some(Pending {
            tab: self.ws.active().id,
            revision: ed.document().revision(),
            selections,
            pane: self.split.as_ref().map(|split| split.focused().slot),
            rx,
            cancelled,
            select_inside,
        });
        self.focus_active();
    }

    pub(super) fn poll_bracket_jump(&mut self) {
        let Some(pending) = &self.bracket_jump else {
            return;
        };
        let target = match pending.rx.try_recv() {
            Ok(target) => target,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        let Some(pending) = self.bracket_jump.take() else {
            return;
        };
        if self.ws.active().id != pending.tab
            || self.editor().document().revision() != pending.revision
            || self.editor().selections() != &pending.selections
            || self.split.as_ref().map(|split| split.focused().slot) != pending.pane
            || !self.open_floating().is_empty()
            || self.palette.open
        {
            return;
        }
        if let Some(pairs) = target {
            self.editor_mut()
                .apply_bracket_pairs(&pairs, pending.select_inside);
            self.active_view(pending.tab).reveal();
        } else {
            self.status = Some((self.t("bracket-no-match", &[]), false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(text: &str) -> Shell {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.editor_mut().execute(Command::Insert(text.into()));
        shell
    }

    fn finish(shell: &mut Shell) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while shell.bracket_jump.is_some() && std::time::Instant::now() < deadline {
            shell.poll_bracket_jump();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(
            shell.bracket_jump.is_none(),
            "bracket search did not finish"
        );
    }

    #[test]
    fn commands_jump_back_and_select_inside_without_editing() {
        let mut shell = shell("(abc)");
        let ctx = egui::Context::default();
        let before = shell.editor().document().text();
        shell.editor_mut().select(0..0);
        shell.start_bracket_jump(false, &ctx);
        finish(&mut shell);
        assert_eq!(shell.editor().selections().primary().head, 4);
        shell.start_bracket_jump(false, &ctx);
        finish(&mut shell);
        assert_eq!(shell.editor().selections().primary().head, 0);
        shell.start_bracket_jump(true, &ctx);
        finish(&mut shell);
        assert_eq!(shell.editor().selections().primary().range(), 1..4);
        assert_eq!(shell.editor().document().text(), before);
    }

    #[test]
    fn stale_result_and_missing_pair_leave_selection_unchanged() {
        let mut shell = shell("(abc)");
        let ctx = egui::Context::default();
        shell.editor_mut().select(0..0);
        shell.start_bracket_jump(false, &ctx);
        shell.editor_mut().execute(Command::Insert("x".into()));
        let after_edit = shell.editor().selections().primary();
        finish(&mut shell);
        assert_eq!(shell.editor().selections().primary(), after_edit);

        let mut no_pair = self::shell("abc");
        no_pair.editor_mut().select(1..1);
        no_pair.start_bracket_jump(false, &ctx);
        finish(&mut no_pair);
        assert_eq!(no_pair.editor().selections().primary().head, 1);
        assert_eq!(
            no_pair.status.as_ref().map(|s| s.0.as_str()),
            Some("No matching bracket found.")
        );
    }

    #[test]
    fn multi_caret_jump_uses_each_pair() {
        let mut shell = shell("(a)(b)");
        shell
            .editor_mut()
            .execute(Command::SetSelections(vec![(0, 0), (3, 3)]));
        let ctx = egui::Context::default();
        shell.start_bracket_jump(false, &ctx);
        finish(&mut shell);
        let heads: Vec<_> = shell.editor().selections().iter().map(|s| s.head).collect();
        assert_eq!(heads, [2, 5]);
    }
}
