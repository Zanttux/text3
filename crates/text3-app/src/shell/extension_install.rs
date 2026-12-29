//! Tools › Extensions › Install (#943): the chosen folder or `.zip` is
//! checked and copied on a background thread (`text3_app::extinstall`),
//! then one confirmation shows what the copy holds and its SHA-256. The
//! copy is moved into place only when Install or Replace is chosen.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use text3_app::extinstall::{self, Error, Installed, Prepared, Source};
use text3_app::zipread::{MAX_ENTRIES, MAX_TOTAL, Refused};

use super::*;
use crate::extensions::{self, Info, Reason, What};

pub(super) enum Install {
    Preparing(Receiver<Result<Prepared<Info>, Error<Reason>>>, Source),
    /// Waiting for the answer in [`Dialog::ConfirmExtension`].
    Ready(Box<Prepared<Info>>),
}

/// The confirmation's text. `hash` marks a line of hex digits.
pub(super) struct Confirmation {
    pub title: String,
    pub lines: Vec<(String, bool)>,
    pub button: String,
}

/// 64 hex digits in groups of 8.
fn grouped(hash: &extinstall::Hash) -> String {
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
                    p.meta.old_version = extensions::version_in(folder);
                }
                let _ = tx.send(prepared);
                ctx.request_repaint();
            });
        match spawned {
            Ok(_) => self.install = Some(Install::Preparing(rx, source)),
            Err(_) => self.install_failed(self.t("extension-error-write", &[])),
        }
    }

    pub(super) fn poll_install(&mut self) {
        if let Some(Install::Preparing(rx, source)) = &self.install {
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err(Error::Write),
            };
            let source = source.clone();
            self.install = None;
            match result {
                Ok(p) if p.installed == Installed::Same => {
                    self.status = Some((self.t("extension-same", &[]), false));
                }
                Ok(p) => self.install = Some(Install::Ready(Box::new(p))),
                Err(e) => {
                    let reason = self.install_reason(&e, &source);
                    self.install_failed(reason);
                }
            }
            self.ctx.request_repaint();
        }
        // After any other dialog is answered.
        if matches!(self.install, Some(Install::Ready(_))) && self.dialog.is_none() {
            self.dialog = Some(Dialog::ConfirmExtension);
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
                Refused::TooMany => limit(MAX_ENTRIES, What::Files),
                Refused::TooBig if matches!(source, Source::Folder(_)) => {
                    limit(MAX_TOTAL / 1024 / 1024, What::Mb)
                }
                Refused::TooBig => self.t("extension-error-archive-size", &[]),
            },
            Error::NoManifest => self.extension_reason(&Reason::Manifest),
            Error::BadId => self.extension_reason(&Reason::BadId),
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
        let name = ("name", m.name.clone().into());
        let version = |id: &str, v: &str| self.t(id, &[("version", v.to_owned().into())]);
        let mut lines = Vec::new();
        let mut line = |text: String| lines.push((text, false));
        if !replace {
            line(version("extension-install-version", &m.version));
        }
        if !m.author.is_empty() {
            line(self.t(
                "extension-install-author",
                &[("author", m.author.clone().into())],
            ));
        }
        if !m.description.is_empty() {
            line(m.description.clone());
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
        line(self.t("extension-install-data-only", &[]));
        let new_hash = (grouped(&p.hash), true);
        if let Installed::Other { hash, .. } = &p.installed {
            match (hash, &info.old_version) {
                (Some(hash), Some(old)) => {
                    lines.push((version("extension-replace-installed", old), false));
                    lines.push((grouped(hash), true));
                }
                _ => lines.push((self.t("extension-replace-unreadable", &[]), false)),
            }
            lines.push((version("extension-replace-new", &m.version), false));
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

    /// Install or Replace was chosen.
    pub(super) fn finish_install(&mut self) {
        let Some(Install::Ready(p)) = self.install.take() else {
            return;
        };
        let name = p.meta.manifest.name.clone();
        match extinstall::commit(*p) {
            Ok(()) => {
                let line = self.t("extension-installed", &[("name", name.into())]);
                self.status = Some((line, false));
            }
            Err(_) => self.install_failed(self.t("extension-error-write", &[])),
        }
        // Languages, themes and the recipe list.
        self.read_extensions(true);
        self.recipe_list = None;
        self.recipe_listing = None;
    }
}

#[cfg(test)]
#[path = "extension_install_tests.rs"]
mod tests;
