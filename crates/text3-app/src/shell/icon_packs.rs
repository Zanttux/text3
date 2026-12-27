//! Icon packs in the shell (#937): the chosen pack's one file is read
//! before the first frame (nothing when none is chosen); the `icons`
//! folder is listed on a `text3-icon-packs` thread when Settings ›
//! Appearance is shown.

use std::sync::mpsc::{Receiver, TryRecvError};

use crate::iconpack::{self, PackError, Why};

use super::Shell;

/// What Settings says about the chosen pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Note {
    /// The file could not be used at all.
    Error(PackError),
    /// Icons left out: how many, and the first one's line and reason.
    Skipped { count: usize, line: usize, why: Why },
}

#[derive(Default)]
pub(super) struct IconPacks {
    /// Pack folders found in the `icons` folder.
    pub list: Vec<String>,
    /// A problem with the chosen pack.
    pub note: Option<Note>,
    /// The choice the active pack was read for.
    applied: Option<Option<String>>,
    loading: Option<Receiver<Vec<String>>>,
    shown: bool,
}

impl Shell {
    /// Read the chosen pack when the choice changed (the first frame
    /// included) and make it the one the chrome draws with. A broken pack
    /// shows a note in Settings and leaves the built-in icons.
    pub(super) fn apply_icon_pack(&mut self) {
        if self.icon_packs.applied.as_ref() == Some(&self.settings.icon_pack) {
            return;
        }
        self.icon_packs.applied = Some(self.settings.icon_pack.clone());
        self.icon_packs.note = None;
        let loaded = match (&self.settings.icon_pack, &self.settings_dir) {
            (Some(name), Some(dir)) => Some(iconpack::load(dir, name)),
            (Some(_), None) => Some(Err(PackError::Read("no settings folder".into()))),
            _ => None,
        };
        let pack = match loaded {
            Some(Ok(pack)) => {
                self.icon_packs.note = pack.skipped.first().map(|first| Note::Skipped {
                    count: pack.skipped.len(),
                    line: first.line,
                    why: first.why,
                });
                Some(pack)
            }
            Some(Err(e)) => {
                self.icon_packs.note = Some(Note::Error(e));
                None
            }
            None => None,
        };
        iconpack::set_active(pack);
        self.ctx.request_repaint();
    }

    /// Settings › Appearance is shown this frame (or not): list the
    /// `icons` folder when it is shown anew.
    pub(super) fn icon_packs_shown(&mut self, shown: bool) {
        if shown
            && !self.icon_packs.shown
            && self.icon_packs.loading.is_none()
            && let Some(dir) = self.settings_dir.clone()
        {
            {
                let ctx = self.ctx.clone();
                let (tx, rx) = std::sync::mpsc::channel();
                let spawned = std::thread::Builder::new()
                    .name("text3-icon-packs".into())
                    .spawn(move || {
                        let _ = tx.send(iconpack::list(&dir));
                        ctx.request_repaint();
                    });
                if spawned.is_ok() {
                    self.icon_packs.loading = Some(rx);
                }
            }
        }
        self.icon_packs.shown = shown;
    }

    /// Use a finished listing, if any.
    pub(super) fn poll_icon_packs(&mut self) {
        let Some(rx) = &self.icon_packs.loading else {
            return;
        };
        match rx.try_recv() {
            Ok(list) => self.icon_packs.list = list,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {}
        }
        self.icon_packs.loading = None;
    }

    /// The localized text of the note under the Icons row.
    pub(super) fn icon_pack_note(&self) -> Option<String> {
        let name = self.settings.icon_pack.clone().unwrap_or_default();
        let name = ("name", name.into());
        Some(match self.icon_packs.note.as_ref()? {
            Note::Error(PackError::TooLarge) => self.t(
                "icon-pack-error-size",
                &[name, ("max", (iconpack::MAX_KB as i64).into())],
            ),
            Note::Error(PackError::Encoding) => self.t("icon-pack-error-encoding", &[name]),
            Note::Error(PackError::Read(reason)) => self.t(
                "icon-pack-error-read",
                &[name, ("reason", reason.clone().into())],
            ),
            Note::Skipped { count, line, why } => {
                let reason = match why {
                    Why::Syntax => "icon-pack-why-syntax",
                    Why::Range => "icon-pack-why-range",
                    Why::TooBig => "icon-pack-why-size",
                    Why::Duplicate => "icon-pack-why-duplicate",
                    Why::TooMany => "icon-pack-why-many",
                };
                let reason = self.t(reason, &[]);
                self.t(
                    "icon-pack-skipped",
                    &[
                        name,
                        ("count", (*count as i64).into()),
                        ("line", (*line as i64).into()),
                        ("reason", reason.into()),
                    ],
                )
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::Note;
    use crate::iconpack::{self, PackError, Why};
    use crate::icons::{self, Icon};

    fn shell_in(dir: &std::path::Path, pack: Option<&str>) -> Shell {
        let settings = Settings {
            icon_pack: pack.map(str::to_owned),
            ..Settings::default()
        };
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            Some(dir.to_path_buf()),
        )
    }

    fn write(dir: &std::path::Path, pack: &str, text: &str) {
        std::fs::create_dir_all(dir.join("icons").join(pack)).unwrap();
        std::fs::write(dir.join("icons").join(pack).join(iconpack::FILE), text).unwrap();
    }

    /// The chosen pack is read when applied, a broken one leaves the
    /// built-in icons with a note, and no choice reads nothing. One test:
    /// the active pack is process-wide.
    #[test]
    fn the_chosen_pack_is_applied_and_a_broken_one_falls_back() {
        let d = tempfile::tempdir().unwrap();
        write(
            d.path(),
            "good",
            "[tab.new]\nline 2 8 14 8\n[file.open]\nline 1 1 99 5\n",
        );
        write(d.path(), "huge", &"#".repeat(70 * 1024));
        let built_in = icons::PLUS;

        let mut s = shell_in(d.path(), Some("good"));
        s.apply_icon_pack();
        assert_ne!(
            icons::pack_glyph("tab.new", built_in),
            Icon::Builtin(built_in)
        );
        assert_eq!(
            icons::pack_glyph("tab.pin", icons::PIN),
            Icon::Builtin(icons::PIN),
            "an icon the pack lacks"
        );
        assert!(matches!(
            s.icon_packs.note,
            Some(Note::Skipped {
                count: 1,
                line: 4,
                why: Why::Range
            })
        ));
        assert!(s.icon_pack_note().unwrap().contains("line 4"));

        s.settings.icon_pack = Some("huge".into());
        s.apply_icon_pack();
        assert_eq!(
            icons::pack_glyph("tab.new", built_in),
            Icon::Builtin(built_in)
        );
        assert!(matches!(
            s.icon_packs.note,
            Some(Note::Error(PackError::TooLarge))
        ));
        assert!(s.icon_pack_note().unwrap().contains("64 KB"));

        s.settings.icon_pack = Some("missing".into());
        s.apply_icon_pack();
        assert!(matches!(
            s.icon_packs.note,
            Some(Note::Error(PackError::Read(_)))
        ));

        s.settings.icon_pack = Some("good".into());
        s.apply_icon_pack();
        s.settings.icon_pack = None;
        s.apply_icon_pack();
        assert_eq!(
            icons::pack_glyph("tab.new", built_in),
            Icon::Builtin(built_in)
        );
        assert!(s.icon_packs.note.is_none());
    }

    #[test]
    fn the_choice_survives_a_save() {
        let s = Settings {
            icon_pack: Some("outline-lite".into()),
            ..Settings::default()
        };
        let back = Settings::decode(&s.encode()).unwrap();
        assert_eq!(back.icon_pack.as_deref(), Some("outline-lite"));
        assert_eq!(
            Settings::decode(&Settings::default().encode())
                .unwrap()
                .icon_pack,
            None
        );
    }
}
