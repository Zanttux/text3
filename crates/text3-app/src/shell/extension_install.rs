//! Tools › Extensions › Install (#943): the chosen folder or `.zip` is
//! checked and copied on a background thread (`text3_app::extinstall`),
//! then one confirmation shows what the copy holds and its SHA-256. The
//! copy is moved into place only when Install or Replace is chosen. That,
//! and removing a copy, run off the UI thread too.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use text3_app::extinstall::{self, CommitError, Error, Installed, Prepared, Source};
use text3_app::zipread::{MAX_ENTRIES, MAX_TOTAL, Refused};

use super::*;
use crate::extensions::{self, Info, Manifest, Reason, What};

/// The copy to confirm, or `None` when it is what is installed already.
type Checked = Result<Option<Box<Prepared<Info>>>, Error<Reason>>;

pub(super) enum Install {
    Preparing(Receiver<Checked>, Source),
    /// Waiting for the answer in [`Dialog::ConfirmExtension`].
    Ready(Box<Prepared<Info>>),
    /// Being moved into place: the package's name.
    Committing(Receiver<Result<(), CommitError>>, String),
}

/// The confirmation's text (also for importing settings). `hash` marks a line of hex digits.
#[derive(Clone)]
pub(super) struct Confirmation {
    pub title: String,
    pub lines: Vec<(String, bool)>,
    pub button: String,
}

/// Text of the package's own, on one line and not too long. The blank
/// Braille pattern is no white space, but looks like it.
pub(super) fn package_text(s: &str) -> String {
    package_text_within(s, text3_app::recipes::LABEL_MAX)
}

fn package_text_within(s: &str, max: usize) -> String {
    text3_app::recipes::clean_label_within(&s.replace('\u{2800}', " "), max)
}

/// 64 hex digits in groups of 8.
pub(super) fn grouped(hash: &extinstall::Hash) -> String {
    hash.chunks(4)
        .map(|c| c.iter().map(|b| format!("{b:02x}")).collect::<String>())
        .collect::<Vec<_>>()
        .join(" ")
}

impl Shell {
    pub(super) fn choose_extension(&mut self, folder: bool) {
        let filter = self.t("extensions-file-filter", &[]);
        let chosen = self.native_dialog(|d| {
            if folder {
                d.pick_folder().map(Source::Folder)
            } else {
                d.add_filter(filter, &["zip"])
                    .pick_file()
                    .map(Source::Archive)
            }
        });
        if let Some(source) = chosen {
            self.start_install(source);
        }
    }

    /// Check and copy `source` off the UI thread. One at a time.
    pub(super) fn start_install(&mut self, source: Source) {
        let Some(config) = self.settings_dir.clone() else {
            return;
        };
        if self.install.is_some() {
            return;
        }
        let ctx = self.ctx.clone();
        let (tx, rx) = channel();
        let from = source.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-install".into())
            .spawn(move || {
                let mut prepared = extinstall::prepare(&config, &from, extensions::check_copy);
                if let Ok(p) = &mut prepared
                    && let Installed::Other {
                        folder,
                        hash: Some(_),
                    } = &p.installed
                {
                    p.meta.old_version = extensions::version_in(folder).map(|v| package_text(&v));
                }
                let checked = prepared.map(|p| {
                    // Nothing to ask: the copy goes here, off the UI thread.
                    (p.installed != Installed::Same).then(|| Box::new(p))
                });
                let _ = tx.send(checked);
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => {
                self.install = Some(Install::Preparing(rx, source));
                self.status = Some((self.t("extension-preparing", &[]), false));
            }
            Err(_) => self.install_failed(self.t("extension-error-write", &[])),
        }
    }

    pub(super) fn poll_install(&mut self) {
        match &self.install {
            Some(Install::Preparing(rx, source)) => {
                let result = match rx.try_recv() {
                    Ok(r) => r,
                    Err(TryRecvError::Empty) => return,
                    Err(TryRecvError::Disconnected) => Err(Error::Write),
                };
                let source = source.clone();
                self.install = None;
                let checking = self.t("extension-preparing", &[]);
                if self.status.as_ref().is_some_and(|(s, _)| *s == checking) {
                    self.status = None;
                }
                match result {
                    Ok(None) => self.status = Some((self.t("extension-same", &[]), false)),
                    Ok(Some(p)) => self.install = Some(Install::Ready(p)),
                    Err(e) => {
                        let reason = self.install_reason(&e, &source);
                        self.install_failed(reason);
                    }
                }
                self.ctx.request_repaint();
            }
            Some(Install::Committing(rx, name)) => {
                let result = match rx.try_recv() {
                    Ok(result) => result,
                    Err(TryRecvError::Empty) => return,
                    Err(TryRecvError::Disconnected) => {
                        Err(CommitError::Write(std::io::ErrorKind::Other.into()))
                    }
                };
                let name = name.clone();
                self.install = None;
                self.installed(&result, name);
            }
            _ => {}
        }
        // After any other dialog is answered.
        if matches!(self.install, Some(Install::Ready(_))) && self.dialog.is_none() {
            self.dialog = Some(Dialog::ConfirmExtension);
            // Its default button takes the focus, also right after another.
            self.ctx
                .data_mut(|d| d.remove::<bool>(dialogs::focus_key()));
            self.ctx.request_repaint();
        }
    }

    fn install_failed(&mut self, reason: String) {
        let line = self.t("extension-install-failed", &[("reason", reason.into())]);
        self.status = Some((line, true));
    }

    fn install_reason(&self, e: &Error<Reason>, source: &Source) -> String {
        let clean = |s: &str| ("file", text3_app::recipes::clean_label(s).into());
        let limit = |max: usize, what: What| self.extension_reason(&Reason::Limit { max, what });
        match e {
            Error::Refused(refused) => match refused {
                Refused::Damaged if matches!(source, Source::Folder(_)) => {
                    self.t("extension-error-read", &[])
                }
                Refused::Damaged => self.t("extension-error-archive", &[]),
                Refused::Entry(f) => self.t("extension-error-entry", &[clean(f)]),
                Refused::Link(f) => self.t("extension-error-link", &[clean(f)]),
                Refused::Duplicate(f) => self.t("extension-error-duplicate", &[clean(f)]),
                Refused::Apart(_) => self.extension_reason(&Reason::Module),
                Refused::TooMany => limit(MAX_ENTRIES, What::Files),
                Refused::TooBig if matches!(source, Source::Folder(_)) => {
                    limit(MAX_TOTAL / 1024 / 1024, What::Mb)
                }
                Refused::TooBig => self.t("extension-error-archive-size", &[]),
            },
            Error::NoManifest => self.extension_reason(&Reason::Manifest),
            Error::BadId => self.extension_reason(&Reason::BadId),
            Error::BadFileName => self.t("extension-error-file-id", &[]),
            Error::TooManyPackages => limit(extinstall::MAX_PACKAGES, What::Packages),
            Error::Write => self.t("extension-error-write", &[]),
            Error::Invalid(reason) => self.extension_reason(reason),
        }
    }

    pub(super) fn extension_confirmation(&self) -> Option<Confirmation> {
        let Some(Install::Ready(p)) = &self.install else {
            return None;
        };
        let info = &p.meta;
        let m = &info.manifest;
        let replace = p.installed != Installed::Nothing;
        let name = ("name", package_text(&m.name).into());
        let new_version = package_text(&m.version);
        let author = package_text(&m.author);
        let description = package_text_within(&m.description, extensions::MAX_DESCRIPTION);
        let version = |id: &str, v: &str| self.t(id, &[("version", v.to_owned().into())]);
        let mut lines = Vec::new();
        let mut line = |text: String| lines.push((text, false));
        if !replace {
            line(version("extension-install-version", &new_version));
        }
        if !author.is_empty() {
            line(self.t("extension-install-author", &[("author", author.into())]));
        }
        if !description.is_empty() {
            // Labelled: it must not read as a line of the app's own.
            line(self.t(
                "extension-install-description",
                &[("description", description.into())],
            ));
        }
        let count = |n: usize| (n as i64).into();
        line(self.t(
            "extension-install-contents",
            &[
                ("languages", count(info.languages)),
                ("themes", count(info.themes)),
                ("recipes", count(info.recipes)),
            ],
        ));
        match self.code_lines(m) {
            Some(code) => code.into_iter().for_each(line),
            None => line(self.t("extension-install-data-only", &[])),
        }
        let new_hash = (grouped(&p.hash), true);
        if let Installed::Other { hash, .. } = &p.installed {
            match (hash, &info.old_version) {
                (Some(hash), Some(old)) => {
                    lines.push((version("extension-replace-installed", old), false));
                    lines.push((grouped(hash), true));
                }
                _ => lines.push((self.t("extension-replace-unreadable", &[]), false)),
            }
            lines.push((version("extension-replace-new", &new_version), false));
            lines.push(new_hash);
            lines.push((self.t("extension-replace-note", &[]), false));
        } else {
            lines.push((self.t("extension-install-hash", &[]), false));
            lines.push(new_hash);
        }
        let (title, button) = if replace {
            ("extension-replace-title", "extension-replace-confirm")
        } else {
            ("extension-install-title", "extension-install-confirm")
        };
        Some(Confirmation {
            title: self.t(title, &[name]),
            lines,
            button: self.t(button, &[]),
        })
    }

    /// For a package with text commands (#1209), in place of the line that
    /// says it holds only data: what their code gets, or that this build
    /// does not run it, and their names.
    pub(super) fn code_lines(&self, m: &Manifest) -> Option<[String; 2]> {
        let names: Vec<String> = m
            .commands
            .iter()
            .map(|(_, name)| {
                let name = package_text(name).into();
                self.t("extension-command-name", &[("name", name)])
            })
            .collect();
        (!names.is_empty()).then(|| {
            #[cfg(feature = "extension-code")]
            let code = {
                let count = ("count", (names.len() as i64).into());
                self.t("extension-install-code", &[count])
            };
            #[cfg(not(feature = "extension-code"))]
            let code = self.t("extension-code-unavailable", &[]);
            [
                code,
                self.t(
                    "extension-install-commands",
                    &[("names", names.join(", ").into())],
                ),
            ]
        })
    }

    /// Cancel: the copy is removed.
    pub(super) fn cancel_install(&mut self) {
        if matches!(self.install, Some(Install::Ready(_)))
            && let Some(Install::Ready(p)) = self.install.take()
        {
            // Without a thread the closure, and the copy, are dropped here.
            let _ = std::thread::Builder::new()
                .name("text3-install".into())
                .spawn(move || drop(p));
        }
    }

    /// Install or Replace was chosen.
    pub(super) fn finish_install(&mut self) {
        if !matches!(self.install, Some(Install::Ready(_))) {
            return;
        }
        let Some(Install::Ready(p)) = self.install.take() else {
            return;
        };
        let name = package_text(&p.meta.manifest.name);
        #[cfg(feature = "extension-code")]
        self.forget_strikes(&p.id);
        // Turned off earlier and then deleted by hand: a new one is on.
        if p.installed == Installed::Nothing && self.settings.extensions_off.ids.remove(&p.id) {
            self.save_settings();
        }
        let ctx = self.ctx.clone();
        let (tx, rx) = channel();
        let spawned = std::thread::Builder::new()
            .name("text3-install".into())
            .spawn(move || {
                let _ = tx.send(extinstall::commit(*p));
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => self.install = Some(Install::Committing(rx, name)),
            Err(e) => self.installed(&Err(CommitError::Write(e)), name),
        }
    }

    fn installed(&mut self, result: &Result<(), CommitError>, name: String) {
        match result {
            Ok(()) => {
                let line = self.t("extension-installed", &[("name", name.into())]);
                self.status = Some((line, false));
            }
            Err(CommitError::Changed) => {
                self.install_failed(self.t("extension-error-changed", &[]));
            }
            Err(CommitError::Write(_)) => {
                self.install_failed(self.t("extension-error-write", &[]));
            }
        }
        // Languages, themes and the recipe list.
        self.extensions_changed();
    }
}

#[cfg(test)]
#[path = "extension_install_tests.rs"]
mod tests;
