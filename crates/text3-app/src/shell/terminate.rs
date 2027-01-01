//! SIGTERM and SIGHUP (#616): a quit from outside, as when the session
//! ends. `text3_platform::on_terminate` notes the signal and asks for a
//! frame; that frame hides the window and closes it without asking, and
//! `on_exit` then does the usual exit work (hot exit, session, local
//! history) with nothing frozen on screen. A second signal ends the
//! process at once.

use eframe::egui::{self, ViewportCommand};

use super::Shell;

impl Shell {
    /// Each frame (also while the window is hidden): quit if a signal
    /// asked for it.
    pub(super) fn poll_terminate(&mut self, ctx: &egui::Context) {
        // Held input is applied first (#1267); the next frame gets it all.
        let requested = text3_platform::terminate_requested();
        if requested && self.input_order.holding() {
            ctx.request_repaint();
            return;
        }
        self.terminate_if(requested, ctx);
    }

    /// [`Self::poll_terminate`] with the signal's flag given.
    fn terminate_if(&mut self, requested: bool, ctx: &egui::Context) {
        if requested && !self.terminating {
            self.quit_from_outside(ctx);
        }
    }

    /// Hide the window, then close it without asking; `on_exit` keeps
    /// what is unsaved and records the session (so `allow_close`, which
    /// means the quit flow already did, stays unset). winit cannot hide a
    /// Wayland window (`Visible(false)` does nothing there); `on_exit`
    /// unmaps it before it waits (`text3_platform::hide_window`).
    pub(super) fn quit_from_outside(&mut self, ctx: &egui::Context) {
        self.terminating = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    fn commands() -> (bool, Vec<ViewportCommand>) {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            s.quit_from_outside(ui.ctx());
        });
        out.textures_delta.clear();
        let sent = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|v| v.commands.clone())
            .unwrap_or_default()
            .into_iter()
            // egui adds its own (the theme).
            .filter(|c| {
                matches!(
                    c,
                    ViewportCommand::Visible(_)
                        | ViewportCommand::Minimized(_)
                        | ViewportCommand::Close
                )
            })
            .collect();
        (s.terminating && !s.allow_close, sent)
    }

    /// The window is hidden before it is closed, and closing asks
    /// nothing (the close is not cancelled, and on_exit still records
    /// the session). Nothing is minimized: on Wayland `on_exit` unmaps
    /// the window instead (#616).
    #[test]
    fn hides_then_closes_without_asking() {
        let (closing, sent) = commands();
        assert!(closing);
        assert_eq!(
            sent,
            [ViewportCommand::Visible(false), ViewportCommand::Close]
        );
    }

    /// A signal while a tab has unsaved changes and hot exit is off: the
    /// close goes through, nothing is asked, and the close is never
    /// cancelled (the `ui` guard), so on_exit keeps the text.
    #[test]
    fn a_signal_closes_without_asking_even_with_hot_exit_off() {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings {
                hot_exit: false,
                ..Settings::default()
            },
            None,
        );
        s.editor_mut()
            .execute(text3_app::Command::Insert("not saved".into()));
        let ctx = egui::Context::default();
        let mut frame = eframe::Frame::_new_kittest();
        let mut run = |s: &mut Shell, close: bool| {
            let mut input = egui::RawInput::default();
            if close {
                input
                    .viewports
                    .entry(egui::ViewportId::ROOT)
                    .or_default()
                    .events
                    .push(egui::ViewportEvent::Close);
            }
            let mut out = ctx.run_ui(input, |ui| {
                use eframe::App as _;
                s.logic(&ui.ctx().clone(), &mut frame);
                s.ui(ui, &mut frame);
            });
            out.textures_delta.clear();
            out.viewport_output
                .get(&egui::ViewportId::ROOT)
                .map(|v| v.commands.clone())
                .unwrap_or_default()
        };
        // No signal: nothing happens.
        s.terminate_if(false, &ctx);
        assert!(!s.terminating);
        // The signal's frame asks to close; the next frame gets the close.
        s.terminate_if(true, &ctx);
        assert!(s.terminating);
        let sent = run(&mut s, true);
        assert!(!sent.contains(&ViewportCommand::CancelClose), "{sent:?}");
        assert!(s.dialog.is_none(), "nothing asked");
        assert!(!s.allow_close, "on_exit still records the session");
    }
}
