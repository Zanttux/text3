//! Quit without freezing the window (#604, G1 design on the issue).
//!
//! A quit through Text³'s own flow (File › Quit, Cmd/Ctrl+Q, the close
//! button, Alt+F4) used to wait for hot exit's writes and the local
//! history copy of a just-saved file with the window frozen, up to 10 s
//! each on a slow disk (Windows marks such a window Not Responding after
//! about 5 s). Now hot exit's writes are sent and the window keeps
//! drawing; each frame collects what has finished, and the window closes
//! when nothing is left or the deadlines pass:
//!
//! - after [`SHOW_AFTER`] the status bar says what Text³ waits for (no
//!   flash for a short wait);
//! - the tabs are read-only (an edit after hot exit took the text would
//!   be lost) and Quit is the only command (Copy and Select All too:
//!   selecting and copying still work);
//! - Quit again quits at once while only local history is pending (the
//!   file itself is saved; the next save records a copy again), but never
//!   abandons a hot-exit write: that is the user's unsaved text (G4). Its
//!   deadline then hands an unkept tab to the usual question.
//!
//! A print job's wait (`print.rs`) comes before this one in the same
//! `request_quit` chain, so one message shows at a time. Quits from
//! outside the app (Dock, log-off, SIGTERM) skip this flow: `on_exit`
//! hides the window first and then waits within the same deadlines.

use std::time::{Duration, Instant};

use eframe::egui::{self, ViewportCommand};
use text3_app::workspace::PendingHotExit;

use super::Shell;
use crate::menu::MenuAction;

/// A wait shorter than this shows no message (UX rule 8: no flash).
pub(super) const SHOW_AFTER: Duration = Duration::from_millis(300);
/// How often a waiting quit looks again.
const POLL: Duration = Duration::from_millis(16);

/// A quit that waits for writes to finish.
#[derive(Debug)]
pub(super) struct QuitWait {
    /// When the quit began.
    pub since: Instant,
    /// Hot exit's writes still out (the user's unsaved text).
    pub hot_exit: Option<PendingHotExit>,
    /// Waiting for local history until then (after hot exit).
    pub history: Option<Instant>,
    /// The status message shown, once shown.
    pub shown: Option<String>,
}

/// What a quit still waits for, in the order the status bar names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WaitsFor {
    Unsaved,
    History,
}

impl QuitWait {
    pub(super) fn waits_for(&self) -> Option<WaitsFor> {
        if self.hot_exit.is_some() {
            Some(WaitsFor::Unsaved)
        } else if self.history.is_some() {
            Some(WaitsFor::History)
        } else {
            None
        }
    }
}

/// Whether a second Quit quits at once: only while just local history is
/// pending, never while hot exit still writes unsaved text.
pub(super) fn quit_again_quits(waits: Option<WaitsFor>) -> bool {
    waits != Some(WaitsFor::Unsaved)
}

/// The commands a waiting quit still takes: Quit, and those that only
/// select or copy.
pub(super) fn allowed_while_quitting(action: MenuAction) -> bool {
    matches!(
        action,
        MenuAction::Quit | MenuAction::Copy | MenuAction::SelectAll
    )
}

impl Shell {
    /// Begin waiting (or wait for something else now): the tabs become
    /// read-only and frames keep coming.
    pub(super) fn wait_to_quit(
        &mut self,
        hot_exit: Option<PendingHotExit>,
        history: Option<Instant>,
    ) {
        match &mut self.quit_wait {
            Some(w) => {
                w.hot_exit = hot_exit;
                w.history = history;
            }
            None => {
                self.quit_wait = Some(QuitWait {
                    since: Instant::now(),
                    hot_exit,
                    history,
                    shown: None,
                });
                self.ws.set_read_only(true);
            }
        }
        self.ctx.request_repaint();
    }

    /// Stop waiting without quitting (a tab must be asked about): the
    /// tabs are editable again and the message goes.
    pub(super) fn stop_waiting_to_quit(&mut self) {
        if let Some(w) = self.quit_wait.take() {
            self.ws.set_read_only(false);
            if w.shown.is_some() && self.status.as_ref().map(|(m, _)| m) == w.shown.as_ref() {
                self.status = None;
            }
        }
    }

    /// Close the window now; the rest happens in `on_exit`, which finds
    /// the writes done. The tabs stay read-only.
    pub(super) fn close_to_quit(&mut self, ctx: &egui::Context) {
        self.quit_wait = None;
        self.allow_close = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Quit chosen again while the quit waits.
    pub(super) fn quit_again(&mut self, ctx: &egui::Context) {
        let waits = self.quit_wait.as_ref().and_then(QuitWait::waits_for);
        if quit_again_quits(waits) {
            // The history copy is cut off; on_exit does not wait for it.
            self.quit_history_done = true;
            self.close_to_quit(ctx);
        }
    }

    /// Whether local-history threads are still writing.
    pub(super) fn history_running(&self) -> bool {
        self.history_job.as_ref().is_some_and(|j| !j.is_finished())
            || self.purge_job.as_ref().is_some_and(|j| !j.is_finished())
    }

    /// Each frame: collect finished writes, go on with the quit when
    /// nothing is left or a deadline passed, and say what it waits for
    /// once that takes longer than [`SHOW_AFTER`].
    pub(super) fn poll_quit_wait(&mut self, ctx: &egui::Context) {
        let Some(mut w) = self.quit_wait.take() else {
            return;
        };
        let now = Instant::now();
        if let Some(pending) = &mut w.hot_exit {
            if self.ws.hot_exit_poll(pending, now) {
                let result = w.hot_exit.take().map(PendingHotExit::result);
                self.quit_wait = Some(w);
                if let Some(result) = result {
                    self.kept_unsaved(result);
                }
                // Asks about a tab, waits for history, or closes.
                self.quit_after_hot_exit(ctx);
                return;
            }
        } else if let Some(deadline) = w.history {
            if !self.history_running() || now >= deadline {
                self.quit_history_done = true;
                self.quit_wait = Some(w);
                self.close_to_quit(ctx);
                return;
            }
        } else {
            self.quit_wait = Some(w);
            self.stop_waiting_to_quit();
            return;
        }
        if now.saturating_duration_since(w.since) >= SHOW_AFTER {
            let msg = match w.waits_for() {
                Some(WaitsFor::Unsaved) => self.t("quit-waiting-unsaved", &[]),
                _ => {
                    let name = self
                        .history_name
                        .clone()
                        .unwrap_or_else(|| self.display_name());
                    self.t("quit-waiting-history", &[("name", name.into())])
                }
            };
            if w.shown.as_ref() != Some(&msg) {
                self.status = Some((msg.clone(), false));
                w.shown = Some(msg);
            }
        } else {
            ctx.request_repaint_after(SHOW_AFTER.saturating_sub(now - w.since));
        }
        self.quit_wait = Some(w);
        ctx.request_repaint_after(POLL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::Command;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;
    use text3_io::recovery::RecoveryStore;

    /// A shell with hot exit on and one unsaved tab kept in `store`.
    fn shell(store: &RecoveryStore) -> Shell {
        let mut s = Shell::new(
            Workspace::new(Some(store.clone())),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.editor_mut().execute(Command::Insert("not saved".into()));
        s
    }

    /// Make the wait look older than it is.
    fn age(s: &mut Shell, by: Duration) {
        let w = s.quit_wait.as_mut().expect("waiting");
        w.since -= by;
    }

    /// The status bar's AccessKit nodes include `text`.
    fn status_bar_reads(s: &mut Shell, text: &str) -> bool {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1600.0, 300.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::Panel::bottom("status").show(ui, |ui| s.status_bar(ui));
        });
        out.textures_delta.clear();
        out.platform_output
            .accesskit_update
            .into_iter()
            .flat_map(|u| u.nodes)
            .any(|(_, n)| {
                n.label().is_some_and(|l| l.contains(text))
                    || n.value().is_some_and(|v| v.contains(text))
            })
    }

    #[test]
    fn second_quit_and_allowed_commands() {
        assert!(quit_again_quits(None));
        assert!(quit_again_quits(Some(WaitsFor::History)));
        assert!(
            !quit_again_quits(Some(WaitsFor::Unsaved)),
            "never drops unsaved text"
        );
        for a in [MenuAction::Quit, MenuAction::Copy, MenuAction::SelectAll] {
            assert!(allowed_while_quitting(a));
        }
        for a in [
            MenuAction::Save,
            MenuAction::Undo,
            MenuAction::Paste,
            MenuAction::New,
        ] {
            assert!(!allowed_while_quitting(a));
        }
    }

    /// A slow hot-exit write: the window keeps drawing, the tabs take no
    /// edits and only Quit, Copy and Select All are enabled; the message
    /// comes after 300 ms and AccessKit reads it; Quit again does not
    /// drop the write; the window closes once it is on disk.
    #[test]
    fn slow_hot_exit_keeps_drawing_then_closes() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut s = shell(&store);
        let held = s.ws.stall_recovery();
        let ctx = s.ctx.clone();
        s.request_quit(&ctx);
        assert_eq!(
            s.quit_wait.as_ref().and_then(QuitWait::waits_for),
            Some(WaitsFor::Unsaved)
        );
        assert!(!s.allow_close);

        // Read-only: typing and Undo change nothing.
        s.editor_mut().execute(Command::Insert("x".into()));
        s.dispatch(MenuAction::Undo, &ctx);
        assert_eq!(s.editor().document().text(), "not saved");
        assert!(!s.enabled(MenuAction::Save));
        assert!(!s.enabled(MenuAction::Undo));
        assert!(s.enabled(MenuAction::Quit));
        assert!(s.enabled(MenuAction::SelectAll));

        // No message before 300 ms, then one.
        s.poll_quit_wait(&ctx);
        assert!(s.status.is_none(), "no flash");
        age(&mut s, SHOW_AFTER);
        s.poll_quit_wait(&ctx);
        let msg = s.tr("quit-waiting-unsaved");
        assert_eq!(s.status.as_ref().map(|(m, _)| m), Some(&msg));
        assert!(status_bar_reads(&mut s, &msg));

        // Quit again: the write is not abandoned.
        s.request_quit(&ctx);
        assert!(s.quit_wait.is_some() && !s.allow_close);

        drop(held);
        let deadline = Instant::now() + Duration::from_secs(10);
        while !s.allow_close {
            assert!(Instant::now() < deadline, "never closed");
            s.poll_quit_wait(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        let kept: Vec<_> = store
            .list()
            .unwrap()
            .into_iter()
            .map(|e| e.unwrap().snapshot.text)
            .collect();
        assert_eq!(kept, ["not saved"]);
    }

    /// A write still out at its deadline is not kept: the tab is asked
    /// about as on any quit, and it is editable again.
    #[test]
    fn hot_exit_deadline_asks_about_the_tab() {
        let dir = tempfile::tempdir().unwrap();
        let store = RecoveryStore::open(dir.path().join("r")).unwrap();
        let mut s = shell(&store);
        let _held = s.ws.stall_recovery();
        let ctx = s.ctx.clone();
        let past =
            s.ws.hot_exit_start(text3_io::recovery::MAX_TEXT, Instant::now());
        s.wait_to_quit(Some(past), None);
        s.poll_quit_wait(&ctx);
        assert!(s.quit_wait.is_none());
        assert!(s.dialog.is_some(), "asked about the tab");
        assert!(!s.allow_close);
        s.editor_mut().execute(Command::Insert("x".into()));
        assert_ne!(s.editor().document().text(), "not saved", "editable again");
    }

    /// Only local history pending: the message names the file and says
    /// Quit again quits; it does, and the exit then does not wait for it.
    #[test]
    fn history_only_second_quit_quits_now() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let (release, wait) = std::sync::mpsc::channel::<()>();
        s.history_job = Some(std::thread::spawn(move || {
            let _ = wait.recv();
        }));
        s.history_name = Some("notes.txt".into());
        let ctx = s.ctx.clone();
        s.request_quit(&ctx);
        assert_eq!(
            s.quit_wait.as_ref().and_then(QuitWait::waits_for),
            Some(WaitsFor::History)
        );
        age(&mut s, SHOW_AFTER);
        s.poll_quit_wait(&ctx);
        let msg = s
            .status
            .as_ref()
            .map(|(m, _)| m.clone())
            .unwrap_or_default();
        assert!(
            msg.contains("notes.txt") && msg.contains("Quit again"),
            "{msg}"
        );
        s.request_quit(&ctx);
        assert!(s.allow_close && s.quit_history_done);
        let start = Instant::now();
        s.exiting();
        assert!(start.elapsed() < Duration::from_secs(1), "no second wait");
        drop(release);
        drop(dir);
    }

    /// Local history that finishes closes the window by itself.
    #[test]
    fn history_wait_ends_when_the_copy_is_written() {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let (release, wait) = std::sync::mpsc::channel::<()>();
        s.history_job = Some(std::thread::spawn(move || {
            let _ = wait.recv();
        }));
        let ctx = s.ctx.clone();
        s.request_quit(&ctx);
        assert!(s.quit_wait.is_some());
        drop(release);
        let deadline = Instant::now() + Duration::from_secs(10);
        while !s.allow_close {
            assert!(Instant::now() < deadline, "never closed");
            s.poll_quit_wait(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.quit_history_done);
    }
}
