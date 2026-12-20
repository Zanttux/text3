//! Update checks (part of #772).

use super::*;

impl Shell {
    /// Ask GitHub for the latest release in the background. `manual`
    /// checks report every outcome; automatic ones only a new version.
    pub(super) fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        if self.update.is_some() {
            return;
        }
        let channel = self.check_channel();
        let build = self.build;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-update".into())
            .spawn(move || {
                let _ = tx.send(text3_app::update::check(
                    env!("CARGO_PKG_VERSION"),
                    channel,
                    build,
                ));
                ctx.request_repaint();
            });
        if spawned.is_ok() {
            self.update = Some((rx, manual));
            if manual {
                self.status = Some((self.t("update-checking", &[]), false));
            }
        }
    }

    /// The channel a check asks about: the chosen one, or for a manual
    /// check with automatic checks off, the one this build came from.
    pub(super) fn check_channel(&self) -> UpdateChannel {
        match self.settings.update_channel {
            UpdateChannel::Off => self.default_channel(),
            c => c,
        }
    }

    /// The channel turning update checks on picks: nightly builds keep to
    /// nightlies, so they are never offered an older stable release.
    pub(super) fn default_channel(&self) -> UpdateChannel {
        if self.build.is_some_and(|b| b.nightly) {
            UpdateChannel::Nightly
        } else {
            UpdateChannel::Stable
        }
    }

    pub(super) fn poll_update(&mut self) {
        let Some((rx, manual)) = &self.update else {
            return;
        };
        let Ok(result) = rx.try_recv() else { return };
        let manual = *manual;
        self.update = None;
        self.update_found(result, manual);
    }

    /// Report a finished check. Asked for: a dialog for a newer build and
    /// a status message otherwise. Automatic: only a newer build, as a
    /// status-bar notice instead of a dialog (#295).
    pub(super) fn update_found(&mut self, result: Result<UpdateStatus, UpdateError>, manual: bool) {
        let found = match &result {
            Ok(UpdateStatus::Available(r)) => Some(FoundUpdate::Release(
                format!(
                    "{}.{}.{}",
                    r.version.major, r.version.minor, r.version.patch
                ),
                r.page.clone(),
            )),
            Ok(UpdateStatus::NightlyAvailable(n)) => {
                Some(FoundUpdate::Nightly(n.date(), n.page.clone()))
            }
            _ => None,
        };
        if let Some(found) = found {
            if manual {
                self.update_notice = None;
                self.dialog = Some(Dialog::Update(found));
            } else {
                self.update_notice = Some(found);
            }
            return;
        }
        match result {
            Ok(UpdateStatus::UpToDate) if manual => {
                let msg = self.t(
                    "update-up-to-date",
                    &[("version", env!("CARGO_PKG_VERSION").into())],
                );
                self.status = Some((msg, false));
            }
            Ok(UpdateStatus::NoReleases) if manual => {
                self.status = Some((self.t("update-no-releases", &[]), false));
            }
            Err(e) if manual => {
                let reason = match e {
                    UpdateError::Network(m) => m,
                    UpdateError::Invalid => self.t("update-invalid", &[]),
                };
                self.status = Some((self.t("update-failed", &[("reason", reason.into())]), true));
            }
            _ => {}
        }
    }

    /// Run the daily automatic check if the user enabled it.
    pub fn auto_update_check(&mut self, ctx: &egui::Context) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        if !text3_app::STORE
            && self.settings.update_channel != UpdateChannel::Off
            && now.saturating_sub(self.settings.last_update_check) >= 24 * 3600
        {
            self.settings.last_update_check = now;
            self.save_settings();
            self.start_update_check(ctx, false);
        }
    }
}
