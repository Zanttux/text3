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
        if self.terminating || !text3_platform::terminate_requested() {
            return;
        }
        self.quit_from_outside(ctx);
    }

    /// Hide the window, then close it without asking; `on_exit` keeps
    /// what is unsaved and records the session (so `allow_close`, which
    /// means the quit flow already did, stays unset). Wayland has no
    /// hiding: the window is minimized, if the compositor lets it.
    pub(super) fn quit_from_outside(&mut self, ctx: &egui::Context) {
        self.terminating = true;
        ctx.send_viewport_cmd(if self.wayland {
            ViewportCommand::Minimized(true)
        } else {
            ViewportCommand::Visible(false)
        });
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    fn commands(wayland: bool) -> (bool, Vec<ViewportCommand>) {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        s.wayland = wayland;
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
    /// the session); on Wayland it is minimized instead.
    #[test]
    fn hides_then_closes_without_asking() {
        let (closing, sent) = commands(false);
        assert!(closing);
        assert_eq!(
            sent,
            [ViewportCommand::Visible(false), ViewportCommand::Close]
        );
        let (_, sent) = commands(true);
        assert_eq!(
            sent,
            [ViewportCommand::Minimized(true), ViewportCommand::Close]
        );
    }
}
