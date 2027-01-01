//! Quit, hot exit and session end (part of #772).

use super::*;

impl Shell {
    /// Quit. With hot exit on, unsaved tabs are kept for the next start
    /// without asking; any that cannot be kept (and all of them with hot
    /// exit off) are asked about in turn.
    pub(super) fn request_quit(&mut self, ctx: &egui::Context) {
        // A recipe being edited is asked about first (#1030).
        if self.recipe_editor.is_some() {
            self.leave_recipe(super::recipe_editor::Next::Quit, ctx);
            return;
        }
        // A print job still running goes first; quitting goes on after it.
        if self.quit_waits_for_print() {
            return;
        }
        // Quit again while the quit waits for writes (#604).
        if self.quit_wait.is_some() {
            self.quit_again(ctx);
            return;
        }
        // Quitting leaves every tab (#1138). What is refused goes on as
        // without this.
        self.auto_save_all();
        // Keep unsaved tabs on every step of the flow (a tab already on
        // disk at its revision is not written again). The writes are sent
        // and the window keeps drawing while they finish (#604). The
        // session is recorded once per attempt, before the flow starts
        // closing tabs; an attempt that ends without quitting is reset in
        // `ui`.
        // Not while another program waits for the files (#1131): it would
        // go on without the unsaved text, so that is asked about.
        if self.settings.hot_exit && !self.terminal.waited_for {
            let deadline = std::time::Instant::now() + HOT_EXIT_WAIT;
            let pending = self
                .ws
                .hot_exit_start(text3_io::recovery::MAX_TEXT, deadline);
            if pending.is_waiting() {
                self.wait_to_quit(Some(pending), None);
                return;
            }
            self.kept_unsaved(pending.result());
        }
        self.quit_after_hot_exit(ctx);
    }

    /// A quit attempt that neither closed the window nor left a dialog
    /// open or a wait running is over: the next one starts afresh, and
    /// waits for local history again.
    pub(super) fn end_unfinished_quit(&mut self) {
        if self.quit_recorded
            && !self.allow_close
            && self.dialog.is_none()
            && self.quit_wait.is_none()
        {
            self.quit_recorded = false;
            self.hot_exited.clear();
            self.quit_history_done = false;
        }
    }

    /// The quit once hot exit has its result: ask about a tab it could not
    /// keep, wait for local history still being written, or close.
    pub(super) fn quit_after_hot_exit(&mut self, ctx: &egui::Context) {
        if !std::mem::replace(&mut self.quit_recorded, true) {
            self.save_session();
        }
        let ask = self.ws.first_unkept(&self.hot_exited);
        match ask {
            Some(i) => {
                self.stop_waiting_to_quit();
                self.ws.activate(i);
                self.dialog = Some(Dialog::Unsaved(Then::Quit));
            }
            None => {
                // Pending checkpoints are flushed by `on_exit` (after the
                // window is hidden).
                if !self.quit_history_done && self.history_running() {
                    let start = self
                        .quit_wait
                        .as_ref()
                        .map_or_else(std::time::Instant::now, |w| w.since);
                    let deadline =
                        history_exit_deadline(start, std::time::Instant::now(), HISTORY_EXIT_WAIT);
                    self.wait_to_quit(None, Some(deadline));
                    return;
                }
                self.finish_quit(ctx);
            }
        }
    }

    /// Hot exit's result: the tabs kept for the next start. Tabs that
    /// could not be written are left to the quit prompts, and the status
    /// bar says why.
    pub(super) fn kept_unsaved(&mut self, result: text3_app::workspace::HotExit) {
        self.hot_exited = result.kept;
        let name_of = |id: TabId| {
            self.ws
                .position(id)
                .map(|i| self.name_of(&self.ws.tabs()[i].editor))
                .unwrap_or_default()
        };
        let too_large = result
            .failed
            .iter()
            .find(|(_, e)| *e == text3_app::recovery::KeepError::TooLarge);
        let msg = match (too_large, result.failed.first()) {
            (Some((id, _)), _) => Some(self.t(
                "status-hot-exit-too-large",
                &[("name", name_of(*id).into())],
            )),
            (None, Some((_, text3_app::recovery::KeepError::Failed(reason)))) => Some(self.t(
                "status-hot-exit-failed",
                &[("reason", reason.clone().into())],
            )),
            _ => None,
        };
        if let Some(msg) = msg {
            self.status = Some((msg, true));
        }
    }

    /// Show a native file dialog: `show` gets a new one and runs it. The
    /// only place a file dialog is made (a test checks), so every one is
    /// preceded by [`Self::before_native_dialog`].
    pub(super) fn native_dialog<T>(
        &mut self,
        show: impl FnOnce(rfd::FileDialog) -> Option<T>,
    ) -> Option<T> {
        self.before_native_dialog();
        #[cfg(target_os = "linux")]
        {
            self.file_dialog_probe = None;
        }
        #[allow(unused_mut)]
        let mut dialog = rfd::FileDialog::new();
        // Above the window and modal to it (#1238): a dialog of its own
        // could end up behind it, and a click on the window, which does
        // not answer meanwhile, had the desktop offer to force it to quit.
        #[cfg(target_os = "linux")]
        if let Some(window) = self.file_dialog_parent.as_ref().and_then(|w| w.upgrade()) {
            dialog = dialog.set_parent(&*window);
        }
        let chosen = show(dialog);
        #[cfg(target_os = "linux")]
        if chosen.is_none() {
            self.probe_file_dialog_backend();
        }
        chosen
    }

    /// Call just before a blocking native dialog (a file or folder panel,
    /// the print dialog): its modal loop draws no frames, so checkpoints
    /// stop for as long as it is open (#606). Unsaved changes not yet
    /// written are queued now, without waiting, and the session is
    /// recorded, so a crash, sign-out or restart meanwhile loses nothing.
    /// The session is left alone within a quit attempt (the one recorded
    /// at its start stays) and while other instances run (the session
    /// file is shared; each records it when it quits).
    pub(super) fn before_native_dialog(&mut self) {
        self.ws.checkpoint_now();
        if !self.quit_recorded && self.ws.other_instances() == 0 {
            self.save_session();
        }
    }

    /// Write the session file, with the tabs hot exit kept and the window.
    pub(super) fn save_session(&self) {
        let Some(f) = &self.session_file else { return };
        let mut session = self.ws.session_with(self.split.as_ref(), &self.hot_exited);
        session.window = self.window.tracker.saved();
        if let Err(e) = session.save(f) {
            eprintln!("text3: could not save session: {e}");
        }
    }

    /// The process is ending without the quit flow having finished (the
    /// system is logging out or shutting down, or the app was quit from
    /// outside, e.g. the Dock): nothing can be asked any more. Every
    /// unsaved tab is written to the recovery folder, so it comes back at
    /// the next start; with hot exit on, the session records them too.
    pub(super) fn exiting(&mut self) {
        // Nothing frozen stays on screen while this waits (#604, #616).
        // The handle is still good: eframe calls `on_exit` before it drops
        // its windows (and with them winit's X11 or Wayland connection),
        // and the Windows session end (`end_session`) does not hide.
        text3_platform::hide_window(self.native_window.unwrap_or_default());
        // A file saved in the last frame still reaches the system's
        // recent documents (#722): handed over now, waited for only
        // after the unsaved text is kept.
        self.hand_over_system_recent();
        let history_wait = if self.quit_history_done {
            std::time::Duration::ZERO
        } else {
            HISTORY_EXIT_WAIT
        };
        self.exit_by(history_wait, None);
        Self::wait_system_recent(std::time::Instant::now() + system_recent::EXIT_WAIT);
        // Other instances may restore what is left once this one is gone.
        drop(self.owner.take());
    }

    /// Every unsaved tab is kept for the next start, and no recipe is being
    /// edited (#1030), which is not kept.
    pub(super) fn may_close_unasked(&self) -> bool {
        !self.recipe_editor_dirty() && self.ws.first_unkept(&self.hot_exited).is_none()
    }

    /// The Windows session is ending (#603). `close_app` is the Restart
    /// Manager's request (`ENDSESSION_CLOSEAPP`, an installer replacing
    /// Text³), after which the process goes on running; otherwise the
    /// session is logging off, restarting or shutting down and Windows
    /// ends the process once this returns, without `on_exit`. `block` is
    /// given the reason Windows shows while this waits.
    pub fn end_session(&mut self, close_app: bool, block: &dyn Fn(&str)) {
        // Handed over now; waited for only with time left after the
        // unsaved text is kept, within the same bound (#722).
        self.hand_over_system_recent();
        let plan = session_end(close_app, self.settings.hot_exit);
        if plan != SessionEnd::Close {
            block(&self.tr("end-session-saving"));
            let until = std::time::Instant::now() + END_SESSION_WAIT;
            self.exit_by(END_SESSION_WAIT, Some(until));
            Self::wait_system_recent(until);
        }
        match plan {
            SessionEnd::Exit => drop(self.owner.take()),
            // Kept; the owner file goes when the process does (`on_exit`),
            // so no other instance takes this one's texts meanwhile. A tab
            // hot exit could not keep (a write error, too large, no
            // recovery folder, out of time) is asked about as on any quit.
            SessionEnd::KeepThenClose => {
                if self.may_close_unasked() {
                    self.allow_close = true;
                }
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
                self.ctx.request_repaint();
            }
            // The usual quit, which asks about unsaved tabs.
            SessionEnd::Close => {
                self.ctx.send_viewport_cmd(ViewportCommand::Close);
                self.ctx.request_repaint();
            }
        }
    }

    /// [`Self::exiting`] without letting go of the recovery folder: every
    /// unsaved tab written, the session, pending checkpoints and local
    /// history (waited for as [`history_exit_deadline`] says for
    /// `history_wait`). With `until`, no wait goes past it, not even the
    /// least time local history gets. Whether every history record reached
    /// disk.
    pub(super) fn exit_by(
        &mut self,
        history_wait: std::time::Duration,
        until: Option<std::time::Instant>,
    ) -> bool {
        // A zoom that had not settled yet (#1193).
        if self.zoom.unsaved {
            self.save_settings();
        }
        let start = std::time::Instant::now();
        let mut hot_exit_deadline = start + HOT_EXIT_WAIT;
        if let Some(until) = until {
            hot_exit_deadline = hot_exit_deadline.min(until);
        }
        // Also after a finished quit flow, as a backstop: tabs already on
        // disk at their revision are not written again.
        let result = self
            .ws
            .hot_exit_by(text3_io::recovery::MAX_TEXT, hot_exit_deadline);
        for (id, e) in &result.failed {
            eprintln!("text3: unsaved tab {id} could not be kept: {e:?}");
        }
        if !self.allow_close {
            self.hot_exited = if self.settings.hot_exit {
                result.kept
            } else {
                Vec::new()
            };
            self.save_session();
        }
        self.ws.flush_by(until);
        let mut history_deadline =
            history_exit_deadline(start, std::time::Instant::now(), history_wait);
        if let Some(until) = until {
            history_deadline = history_deadline.min(until);
        }
        let history_done = self.wait_for_history(history_deadline);
        if !history_done {
            eprintln!("text3: local history was still being written at exit");
        }
        history_done
    }

    /// Hold the recovery folder's owner lock until the app exits.
    pub fn set_owner_lock(&mut self, lock: Option<text3_io::recovery::OwnerLock>) {
        self.owner = lock;
    }

    /// Tell the user about restored tabs whose file changed on disk or is
    /// gone. A changed file opens the external-change dialog for its tab:
    /// the recovered text stays in the tab and the file is not touched
    /// until the user chooses.
    pub fn show_restore_notes(&mut self) {
        let mut messages = Vec::new();
        for (id, state) in self.ws.take_restore_notes() {
            let Some(i) = self.ws.position(id) else {
                continue;
            };
            let name = self.name_of(&self.ws.tabs()[i].editor);
            match state {
                // Said after the look for a save cut short (#1245).
                Restored::ChangedOnDisk if self.hold_for_cut_saves(id) => {}
                Restored::ChangedOnDisk => {
                    messages.push(self.t("status-restored-changed", &[("name", name.into())]));
                    if self.dialog.is_none() {
                        self.ws.activate(i);
                        self.dialog = Some(Dialog::Conflict);
                    }
                }
                Restored::Missing => {
                    messages.push(self.t("status-restored-missing", &[("name", name.into())]))
                }
                Restored::Applied => {}
            }
        }
        if !messages.is_empty() {
            self.status = Some((messages.join(" "), true));
        }
    }

    /// Scroll each tab to its restored selection when it is first shown.
    pub fn reveal_restored_carets(&mut self) {
        let ids: Vec<TabId> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| t.editor.selections().primary().head > 0)
            .map(|t| t.id)
            .collect();
        for id in ids {
            self.views.entry(id).or_default().reveal();
        }
    }
}
