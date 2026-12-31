//! Go to Matching Bracket and Select Inside Brackets (#1196). A near pair
//! is found at once, so that the next key acts on the new place; a far one
//! is searched for on a thread, and dropped if the person has moved on.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use text3_core::selection::{BracketPair, BracketStop, bracket_pairs};

use super::*;
use text3_app::editor::BRACKET_LIMIT;

/// Characters looked at in the frame of the command itself: well under a
/// millisecond.
const NEAR: usize = 100_000;

type Found = Result<Vec<BracketPair>, BracketStop>;

/// A search on its way, and where the person was when asking for it.
pub(super) struct Pending {
    revision: Revision,
    selections: text3_core::Selections,
    pane: Option<usize>,
    select_inside: bool,
    rx: Receiver<Found>,
    cancelled: Arc<AtomicBool>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// Whether `event` is the person typing or pointing at something else.
fn moves_on(event: &egui::Event) -> bool {
    use egui::Event as E;
    matches!(
        event,
        E::Key { pressed: true, .. }
            | E::PointerButton { pressed: true, .. }
            | E::Text(_)
            | E::Paste(_)
            | E::Cut
            | E::Ime(_)
    )
}

impl Shell {
    pub(super) fn start_bracket_jump(&mut self, select_inside: bool, ctx: &egui::Context) {
        if !self.enabled(MenuAction::GoToMatchingBracket) {
            return;
        }
        self.bracket_jump = None;
        self.focus_active();
        let ed = self.editor();
        let rope = ed.document().rope().clone();
        let selections = ed.selections().clone();
        let carets: Vec<_> = selections.iter().map(|s| s.head).collect();
        let cancelled = Arc::new(AtomicBool::new(false));
        match bracket_pairs(&rope, &carets, &mut { NEAR }, &cancelled) {
            Err(BracketStop::Limit) => {}
            found => return self.finish_bracket_jump(found, select_inside),
        }
        let (tx, rx) = mpsc::channel();
        let (wake, stop) = (ctx.clone(), Arc::clone(&cancelled));
        std::thread::spawn(move || {
            let found = bracket_pairs(&rope, &carets, &mut { BRACKET_LIMIT }, &stop);
            let _ = tx.send(found);
            wake.request_repaint();
        });
        self.bracket_jump = Some(Pending {
            revision: self.editor().document().revision(),
            selections,
            pane: self.split.as_ref().map(|split| split.focused().slot),
            select_inside,
            rx,
            cancelled,
        });
    }

    /// Once a frame, before this frame's input is handled.
    pub(super) fn poll_bracket_jump(&mut self, ctx: &egui::Context) {
        let Some(pending) = &self.bracket_jump else {
            return;
        };
        if ctx.input(|i| i.events.iter().any(moves_on)) {
            self.bracket_jump = None;
            return;
        }
        let found = match pending.rx.try_recv() {
            Ok(found) => found,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(BracketStop::Limit),
        };
        let Some(pending) = self.bracket_jump.take() else {
            return;
        };
        // Every document has revisions of its own, so this also tells
        // another tab's text apart.
        if self.dialog.is_none()
            && self.editor().document().revision() == pending.revision
            && self.editor().selections() == &pending.selections
            && self.split.as_ref().map(|split| split.focused().slot) == pending.pane
        {
            self.finish_bracket_jump(found, pending.select_inside);
        }
    }

    fn finish_bracket_jump(&mut self, found: Found, select_inside: bool) {
        match found {
            Ok(pairs) => {
                self.editor_mut().apply_bracket_pairs(&pairs, select_inside);
                let id = self.ws.active().id;
                self.active_view(id).reveal();
            }
            Err(_) => self.status = Some((self.t("bracket-no-match", &[]), false)),
        }
    }
}

#[cfg(test)]
#[path = "bracket_tests.rs"]
mod tests;
