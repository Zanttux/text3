//! Saving, opening, reopening, reverting and replacing across files (part of #772).

use super::*;

impl Shell {
    pub(super) fn save(&mut self) -> bool {
        let outcome = self.editor_mut().save();
        self.handle_save(outcome)
    }

    pub(super) fn save_as(&mut self) -> bool {
        let name = self.display_name();
        let dir = self
            .editor()
            .file()
            .and_then(|f| f.path.parent().map(Path::to_path_buf));
        let chosen = self.native_dialog(|d| {
            let d = d.set_file_name(name);
            match dir {
                Some(dir) => d.set_directory(dir),
                None => d,
            }
            .save_file()
        });
        match chosen {
            Some(path) => self.save_as_path(&path),
            None => false,
        }
    }

    /// Save the active tab as `path`. A new name can mean another
    /// language (untitled to `.pas`, `.txt` to `.rs`): the tab is then
    /// highlighted and its keywords taken again at once, not at the next
    /// edit (#505).
    pub(super) fn save_as_path(&mut self, path: &Path) -> bool {
        let id = self.ws.active().id;
        let before = self.language(id, self.editor());
        let outcome = self.editor_mut().save_as(path);
        let saved = matches!(outcome, SaveOutcome::Saved);
        let done = self.handle_save(outcome);
        if saved && self.language(id, self.editor()) != before {
            self.highlight_again(id);
            self.words.resend(id);
        }
        done
    }

    pub(super) fn handle_save(&mut self, outcome: SaveOutcome) -> bool {
        let name = self.display_name();
        match outcome {
            SaveOutcome::Saved => {
                self.record_history(self.ws.active_index(), false);
                self.cut_saved(self.ws.active_index());
                // A commit may have happened since: read HEAD again.
                self.changes.refresh();
                let path = self.editor().file().map(|f| f.path.clone());
                if let Some(path) = &path {
                    self.note_recent(path);
                }
                self.status = Some((self.t("status-saved", &[("name", name.into())]), false));
                // A `.language` file: load it and say how that went.
                if let Some(path) = &path {
                    self.user_language_saved(path, true);
                    self.theme_file_saved(path, true);
                }
                return true;
            }
            SaveOutcome::NeedsPath => return self.save_as(),
            SaveOutcome::Conflict => {
                self.cut_own_conflict();
                self.dialog = Some(Dialog::Conflict);
            }
            SaveOutcome::ReadOnly => self.dialog = Some(Dialog::ReadOnly),
            SaveOutcome::Failed(e) => {
                // Common causes get a plain explanation; the rest keep the
                // system's message. Either way nothing was overwritten.
                let kind = match &e {
                    text3_io::SaveError::Io { source, .. } => Some(source.kind()),
                    _ => None,
                };
                let msg = match kind {
                    Some(std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded) => {
                        self.t("error-save-disk-full", &[("name", name.into())])
                    }
                    Some(std::io::ErrorKind::PermissionDenied) => {
                        self.t("error-save-permission", &[("name", name.into())])
                    }
                    Some(std::io::ErrorKind::ReadOnlyFilesystem) => {
                        self.t("error-save-read-only-volume", &[("name", name.into())])
                    }
                    _ => {
                        let reason = match &e {
                            text3_io::SaveError::Io { source, .. } => source.to_string(),
                            other => other.to_string(),
                        };
                        self.t(
                            "error-save",
                            &[("name", name.into()), ("reason", reason.into())],
                        )
                    }
                };
                self.dialog = Some(Dialog::Error(msg));
            }
        }
        false
    }

    pub(super) fn open_dialog(&mut self) {
        let Some(paths) = self.native_dialog(|d| d.pick_files()) else {
            return;
        };
        for p in paths {
            self.open(&p);
        }
    }

    /// Files at least this large open in the log viewer instead of an
    /// editor tab (editing loads the whole file into memory).
    const LARGE_FILE: u64 = 256 * 1024 * 1024;

    pub(super) fn open_log(&mut self, path: &Path, ctx: &egui::Context) {
        // Already open: switch to its tab, where it is.
        let same = |a: &Path| {
            a == path || matches!((a.canonicalize(), path.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        if let Some((&id, _)) = self.logs.iter().find(|(_, l)| same(&l.path))
            && let Some(i) = self.ws.position(id)
        {
            self.ws.activate(i);
            self.status = None;
            return;
        }
        match crate::logview::LogView::open(path, ctx) {
            Ok(v) => {
                let id = self.ws.add_viewer(None);
                self.logs.insert(id, v);
                self.status = None;
            }
            Err(e) => {
                self.dialog = Some(Dialog::Error(describe_load_error(
                    &self.l10n,
                    path,
                    &LoadError::Io {
                        path: path.to_owned(),
                        source: e,
                    },
                )))
            }
        }
    }

    /// Whether `path` is big enough to open in the log viewer.
    pub fn is_large(path: &Path) -> bool {
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() >= Self::LARGE_FILE)
    }

    /// Open a large file in the log viewer and say why.
    pub fn open_large(&mut self, path: &Path, ctx: &egui::Context) {
        self.open_log(path, ctx);
        if self.active_log().is_some() {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.status = Some((self.t("log-opened-large", &[("name", name.into())]), false));
        }
    }

    pub(super) fn open(&mut self, path: &Path) {
        if Self::is_large(path) {
            let ctx = self.ctx.clone();
            self.open_large(path, &ctx);
            return;
        }
        match self.ws.open(path) {
            Ok(_) => {
                self.note_recent(path);
                self.status = None;
                self.focus_active();
            }
            // Not valid UTF-8/UTF-16: let the user pick an encoding instead
            // of failing.
            Err(LoadError::Decode { .. }) => self.start_reopen(path),
            Err(e) => self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, path, &e))),
        }
    }

    /// A file that is not UTF-8: open UTF-16 without a BOM directly (it
    /// round-trips exactly), otherwise ask, suggesting a guessed encoding.
    pub(super) fn start_reopen(&mut self, path: &std::path::Path) {
        use std::io::Read;
        const GUESS_LIMIT: u64 = 16 * 1024 * 1024;
        let mut bytes = Vec::new();
        let read = text3_io::open_loadable(path)
            .and_then(|f| f.take(GUESS_LIMIT + 1).read_to_end(&mut bytes));
        if let Err(e) = read {
            self.dialog = Some(Dialog::Error(e.to_string()));
            return;
        }
        // Larger files: guess from the start; opening still checks that
        // the whole file decodes and round-trips exactly.
        let suggested = if bytes.len() as u64 <= GUESS_LIMIT {
            text3_io::guess(&bytes)
        } else {
            text3_io::guess_head(&bytes[..64 * 1024])
        };
        if let Some(enc) = suggested.filter(|e| text3_io::is_confident(*e))
            && self.reopen_as(path, enc).is_ok()
        {
            let msg = self.t("encoding-detected", &[("encoding", enc.name().into())]);
            self.status = Some((msg, false));
            self.focus_active();
            return;
        }
        let choices = encoding_choices(true);
        // Windows-1252, the most common legacy case, unless guessed.
        let default = choices
            .iter()
            .position(|e| *e == TextEncoding::Legacy(text3_io::LEGACY[0]))
            .unwrap_or(0);
        let selected = suggested
            .and_then(|s| choices.iter().position(|e| *e == s))
            .unwrap_or(default);
        bytes.truncate(64 * 1024);
        self.encoding_pick = Some(EncodingPick::Reopen {
            path: path.to_owned(),
            head: bytes,
            selected,
            error: None,
            suggested,
        });
    }

    /// Replace the folder search matches in the files of its results: in
    /// the tab for open files (undoable, not saved), on disk otherwise.
    pub(super) fn replace_in_files(&mut self, ctx: &egui::Context) {
        // It writes files: not while a quit waits (#604).
        if self.quit_wait.is_some() {
            return;
        }
        // The matcher of the shown results, not the query as edited since.
        let Some(matcher) = self.folder.hits_matcher() else {
            return;
        };
        let with = self.folder.replace.clone();
        let history = self.history.clone().filter(|_| self.settings.local_history);
        let same = |a: &Path, b: &Path| {
            a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
        };
        let (mut count, mut files, mut in_tabs) = (0usize, 0usize, 0usize);
        let mut failed: Vec<String> = Vec::new();
        for path in self.folder.hit_files() {
            let tab = self
                .ws
                .tabs()
                .iter()
                .position(|t| t.editor.file().is_some_and(|f| same(&f.path, &path)));
            let n = if let Some(i) = tab {
                let n = self
                    .ws
                    .tab_mut(i)
                    .map_or(0, |t| t.editor.replace_all(&matcher, &with));
                if n > 0 {
                    in_tabs += 1;
                }
                n
            } else {
                match text3_app::replacefiles::replace_in_file(
                    &path,
                    &matcher,
                    &with,
                    history.as_ref(),
                ) {
                    Ok(n) => n,
                    Err(e) => {
                        failed.push(format!("{}: {e}", path.display()));
                        0
                    }
                }
            };
            if n > 0 {
                count += n;
                files += 1;
            }
        }
        let mut msg = self.t(
            "replace-files-done",
            &[
                ("count", (count as i64).into()),
                ("files", (files as i64).into()),
                ("open", (in_tabs as i64).into()),
            ],
        );
        if let Some(first) = failed.first() {
            msg.push(' ');
            msg.push_str(&self.t(
                "replace-files-failed",
                &[
                    ("failed", (failed.len() as i64).into()),
                    ("first", first.clone().into()),
                ],
            ));
        }
        self.status = Some((msg, !failed.is_empty()));
        // Show what is left.
        self.folder.start(ctx);
    }

    /// Take the active file's text from disk again, as one undo step.
    pub(super) fn revert(&mut self) {
        let Some(file) = self.editor().file() else {
            return;
        };
        let (path, encoding) = (file.path.clone(), file.encoding);
        let old = self.editor().document().rope().clone();
        match text3_app::diskcheck::read_again(&path, encoding, &old) {
            Ok(reload) => {
                if self.apply_reload(self.ws.active_index(), reload) {
                    let msg = self.t("revert-done", &[("name", self.display_name().into())]);
                    self.status = Some((msg, false));
                }
                self.focus_active();
            }
            Err(e) => self.dialog = Some(Dialog::Error(describe_load_error(&self.l10n, &path, &e))),
        }
    }

    /// Save every modified tab that has a file, stopping at the first one
    /// that needs the user (conflict, error).
    pub(super) fn save_all(&mut self) {
        let current = self.ws.active_index();
        let dirty: Vec<TabId> = self
            .ws
            .tabs()
            .iter()
            .filter(|t| t.editor.document().is_dirty() && t.editor.file().is_some())
            .map(|t| t.id)
            .collect();
        let mut saved = 0i64;
        for id in dirty {
            let Some(i) = self.ws.position(id) else {
                continue;
            };
            self.ws.activate(i);
            if !self.save() {
                return; // its dialog or error is now showing for this tab
            }
            saved += 1;
        }
        self.ws.activate(current);
        self.status = Some((
            self.t("status-saved-all", &[("count", saved.into())]),
            false,
        ));
    }
}

#[cfg(all(test, unix))]
mod special_file_tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn reopen_refuses_fifo_promptly_and_opens_regular_file() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("pipe");
        assert!(
            std::process::Command::new("/usr/bin/mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut shell = Shell::new(
                Workspace::new(None),
                Localizer::new(&["en-US"]).unwrap(),
                Vec::new(),
                0,
                None,
                Settings::default(),
                None,
            );
            shell.start_reopen(&fifo);
            let _ = tx.send(matches!(shell.dialog, Some(Dialog::Error(_))));
        });
        assert!(
            rx.recv_timeout(Duration::from_secs(5))
                .expect("start_reopen waited on a FIFO")
        );

        let regular = dir.path().join("legacy.txt");
        std::fs::write(&regular, b"caf\xe9\n").unwrap();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.start_reopen(&regular);
        assert!(shell.dialog.is_none());
        match shell.encoding_pick.as_ref() {
            Some(EncodingPick::Reopen { head, .. }) => assert_eq!(head, b"caf\xe9\n"),
            None => assert_eq!(shell.editor().file().unwrap().path, regular),
            _ => panic!("expected a reopen choice or an opened file"),
        }
    }
}
