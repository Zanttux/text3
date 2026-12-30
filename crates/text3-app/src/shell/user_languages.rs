//! User-defined languages in the shell (#467): reading the languages
//! folder (in the background at start, only if it exists), reading it
//! again when the language menu opens and a file changed or when a
//! `.language` file there is saved, and the errors shown in the language
//! menu's footer and, after a save, in the status bar. The folder is only
//! ever read on a `text3-languages` thread; the result is used on the
//! frame its wake asks for, with no polling meanwhile (#512).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;
use text3_app::languages::{self, FileError, Loaded, Stamp};
use text3_language::user::ErrorKind;
use text3_language::{Lang, Language, UserLanguage, name_order};

use super::Shell;
use crate::menu::MenuAction;
use crate::theme;

#[derive(Default)]
pub(super) struct UserLanguages {
    /// Loaded languages, in file name order (detection order).
    pub list: Vec<Arc<UserLanguage>>,
    /// The languages of the `languages` folder alone, without those of
    /// extension packages (#942), so a package read can merge again.
    own_list: Vec<Arc<UserLanguage>>,
    own_files: Vec<String>,
    /// The same in name order, for the language menu.
    by_name: Vec<Arc<UserLanguage>>,
    /// The file name of each language in `list`.
    files: Vec<String>,
    pub errors: Vec<FileError>,
    stamp: Stamp,
    /// The read in progress: it sends `None` when nothing changed, and
    /// wakes the window after sending. A closed channel without a result
    /// (the thread failed) ends the read too.
    loading: Option<Receiver<Option<Loaded>>>,
    /// Read again once the current read is done (a file was saved
    /// meanwhile).
    again: bool,
    /// The saved file whose result the status bar reports once read.
    report: Option<String>,
    /// The language menu was open last frame.
    pub menu_open: bool,
    /// Counts the reads used, so a list built from the languages can tell
    /// that it is out of date.
    pub generation: u64,
    /// The menu opened and its current language is not yet scrolled into
    /// view (#481).
    pub reveal: bool,
    /// Reads used (tests: nothing is read again when nothing changed).
    #[cfg(test)]
    applied: usize,
}

impl UserLanguages {
    /// A read of the folder is running (tests).
    #[cfg(test)]
    pub(super) fn is_loading(&self) -> bool {
        self.loading.is_some()
    }
}

impl Shell {
    /// The languages folder (`languages` in the settings folder).
    pub(super) fn languages_dir(&self) -> Option<PathBuf> {
        self.settings_dir
            .as_ref()
            .map(|d| d.join(languages::FOLDER))
    }

    /// At start: read the languages folder on a background thread if it
    /// exists. Most users have none, and then nothing more happens.
    pub fn start_user_languages(&mut self, ctx: &egui::Context) {
        self.ctx = ctx.clone();
        if self.languages_dir().is_some_and(|d| d.is_dir()) {
            self.read_user_languages(true);
        }
        self.start_extensions();
    }

    /// Read the folder on a background thread; unless `always`, only if
    /// its stamp differs from the last read's. One read at a time: a
    /// forced read asked for meanwhile follows the current one.
    pub(super) fn read_user_languages(&mut self, always: bool) {
        let Some(dir) = self.languages_dir() else {
            return;
        };
        if self.user_langs.loading.is_some() {
            self.user_langs.again |= always;
            return;
        }
        let known = (!always).then(|| self.user_langs.stamp.clone());
        let ctx = self.ctx.clone();
        let (tx, rx) = channel();
        let spawned = std::thread::Builder::new()
            .name("text3-languages".into())
            .spawn(move || {
                let result = match known {
                    Some(k) if languages::stamp(&dir) == k => None,
                    _ => Some(languages::load(&dir)),
                };
                // Sent before the wake, so the woken frame finds it.
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        self.user_langs.loading = spawned.ok().map(|_| rx);
    }

    /// Use a finished read. While one runs nothing is asked for: the
    /// thread wakes the window when its result is sent.
    pub(super) fn poll_user_languages(&mut self) {
        let Some(rx) = &self.user_langs.loading else {
            return;
        };
        let result = match rx.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            // The thread ended without a result.
            Err(TryRecvError::Disconnected) => None,
        };
        self.user_langs.loading = None;
        if let Some(loaded) = result {
            self.apply_user_languages(loaded);
        }
        if std::mem::take(&mut self.user_langs.again) {
            self.read_user_languages(true);
        } else if let Some(file) = self.user_langs.report.take() {
            self.report_user_language(&file);
        }
    }

    /// The language menu opened: read the folder again if a file's size
    /// or modification time changed (or one was added or removed).
    /// Most users have no folder: then one `is_dir` check and no thread,
    /// unless languages were loaded before (the folder was removed).
    pub(super) fn refresh_user_languages(&mut self) {
        let exists = self.languages_dir().is_some_and(|d| d.is_dir());
        if exists || self.user_langs.stamp != Stamp::default() {
            self.read_user_languages(false);
        }
        self.refresh_extensions();
    }

    /// Use a fresh read of the folder. Tabs on automatic detection detect
    /// again; a tab set to a user language gets that language's new rules,
    /// or goes back to automatic detection when it is gone.
    fn apply_user_languages(&mut self, mut loaded: Loaded) {
        languages::keep_unchanged(&mut loaded.languages, &self.user_langs.list);
        self.user_langs.own_list = loaded.languages.clone();
        self.user_langs.own_files = loaded.files.clone();
        self.merge_extension_languages(&mut loaded);
        let new = &loaded.languages;
        self.lang_override.retain(|_, choice| {
            let Some(Language::User(u)) = choice else {
                return true;
            };
            let name = u.name().to_lowercase();
            match new.iter().find(|n| n.name().to_lowercase() == name) {
                Some(n) => {
                    *choice = Some(Language::User(n.clone()));
                    true
                }
                None => false,
            }
        });
        let mut by_name = loaded.languages.clone();
        by_name.sort_unstable_by(|a, b| name_order(a.name(), b.name()));
        self.user_langs.by_name = by_name;
        self.user_langs.list = loaded.languages;
        self.user_langs.files = loaded.files;
        self.user_langs.errors = loaded.errors;
        self.user_langs.stamp = loaded.stamp;
        self.user_langs.generation += 1;
        #[cfg(test)]
        {
            self.user_langs.applied += 1;
        }
        // Every tab is highlighted again, as `highlight_again` does for
        // one: each keeps its colours and folds until its new ones
        // arrive, a hidden tab is asked when it is next shown, and an
        // unchanged language and text come back from the worker at once.
        self.requested.clear();
        // Word completion's keywords follow the new rules (#494).
        self.words_languages_changed();
        self.ctx.request_repaint();
    }

    /// The package languages changed: merge them with the user's own
    /// again, as after a read of the languages folder.
    pub(super) fn merge_languages_again(&mut self) {
        let loaded = Loaded {
            languages: self.user_langs.own_list.clone(),
            files: self.user_langs.own_files.clone(),
            errors: self.user_langs.errors.clone(),
            stamp: self.user_langs.stamp.clone(),
        };
        self.apply_user_languages(loaded);
    }

    /// Bundled and user languages in one list by name, for the language
    /// menu: both are kept sorted, so this is a merge.
    pub(super) fn languages_by_name(&self) -> Vec<Language> {
        let user = &self.user_langs.by_name;
        let mut out = Vec::with_capacity(Lang::BY_NAME.len() + user.len());
        let (mut b, mut u) = (Lang::BY_NAME.iter().peekable(), user.iter().peekable());
        loop {
            let take_user = match (b.peek(), u.peek()) {
                (Some(l), Some(x)) => name_order(x.name(), l.name()).is_lt(),
                (None, Some(_)) => true,
                (Some(_), None) => false,
                (None, None) => return out,
            };
            if take_user {
                out.extend(u.next().cloned().map(Language::User));
            } else {
                out.extend(b.next().copied().map(Language::Builtin));
            }
        }
    }

    /// A file was saved at `path`: if it is a `.language` file in the
    /// languages folder, read the folder again (in the background) and say
    /// in the status bar whether that language loaded once it is read.
    pub(super) fn user_language_saved(&mut self, path: &Path, report: bool) {
        let Some(dir) = self.languages_dir() else {
            return;
        };
        if !languages::is_language_file(&dir, path) {
            return;
        }
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if report {
            self.user_langs.report = Some(file);
        }
        self.read_user_languages(true);
    }

    /// The status bar after the saved `file` was read: loaded, or why not.
    fn report_user_language(&mut self, file: &str) {
        if let Some(e) = self.user_langs.errors.iter().find(|e| e.file() == file) {
            let error = self.user_language_error(e);
            let msg = self.t("language-error-skipped", &[("error", error.into())]);
            self.status = Some((msg, true));
        } else if let Some(i) = self.user_langs.files.iter().position(|f| f == file) {
            let name = self.user_langs.list[i].name().to_owned();
            self.status = Some((self.t("language-loaded", &[("name", name.into())]), false));
        }
    }

    /// The localized text of a file's error, as the language menu shows
    /// it.
    pub(super) fn user_language_error(&self, e: &FileError) -> String {
        match e {
            FileError::Parse { file, error } => {
                let reason = match &error.kind {
                    ErrorKind::Name => {
                        return self.t("language-error-name", &[("file", file.clone().into())]);
                    }
                    ErrorKind::Format => self.t("language-error-format", &[]),
                    ErrorKind::UnknownKey(k) => {
                        self.t("language-error-key", &[("key", k.clone().into())])
                    }
                    ErrorKind::Value(k) => {
                        self.t("language-error-value", &[("key", k.clone().into())])
                    }
                    ErrorKind::Limit { key, max } => self.t(
                        "language-error-limit",
                        &[("key", key.clone().into()), ("max", (*max as i64).into())],
                    ),
                };
                self.t(
                    "language-error-line",
                    &[
                        ("file", file.clone().into()),
                        ("line", (error.line as i64).into()),
                        ("reason", reason.into()),
                    ],
                )
            }
            FileError::TooLarge { file } => self.t(
                "language-error-size",
                &[
                    ("file", file.clone().into()),
                    ("max", (languages::MAX_KB as i64).into()),
                ],
            ),
            FileError::Encoding { file } => {
                self.t("language-error-encoding", &[("file", file.clone().into())])
            }
            FileError::TooMany { file } => self.t(
                "language-error-too-many",
                &[
                    ("file", file.clone().into()),
                    ("max", (languages::MAX_FILES as i64).into()),
                ],
            ),
            FileError::Read { file, reason } => self.t(
                "language-error-read",
                &[
                    ("file", file.clone().into()),
                    ("reason", reason.clone().into()),
                ],
            ),
        }
    }
}

impl Shell {
    /// Under the language list: Open Languages Folder, then one warning
    /// per file that did not load (wrapped, never elided, so screen
    /// readers get the whole text), as theme errors under Open Themes
    /// Folder.
    pub(super) fn language_menu_footer(&self, ui: &mut egui::Ui, action: &mut Option<MenuAction>) {
        ui.separator();
        let r = ui.button(self.t(MenuAction::OpenLanguagesFolder.label_id(), &[]));
        let r = match self.languages_dir() {
            Some(d) => r.on_hover_text(d.display().to_string()),
            None => r,
        };
        if r.clicked() {
            *action = Some(MenuAction::OpenLanguagesFolder);
            ui.close();
        }
        let warning = theme::palette(ui.ctx()).warning;
        // Wrapped at the menu text width, never cut short.
        // Left-aligned: the menu's justified layout would stretch the
        // spaces of wrapped lines.
        ui.set_max_width(crate::view::MENU_TEXT_MAX_WIDTH);
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let lines = self
                .user_langs
                .errors
                .iter()
                .map(|e| self.user_language_error(e))
                .chain(self.extension_errors(true, false));
            for (i, line) in lines.enumerate() {
                // A little air between errors so wrapped ones stay apart.
                if i > 0 {
                    ui.add_space(2.0);
                }
                let text = egui::RichText::new(line).color(warning);
                ui.add(egui::Label::new(text).wrap());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::MenuAction;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    const PASCAL: &str =
        "name = Pascal\nextensions = pas m\nline_comment = //\nkeywords = begin end\n";

    /// A shell whose settings folder is `cfg`.
    fn shell(cfg: &Path) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(cfg.to_path_buf()),
        )
    }

    fn langs(cfg: &Path) -> PathBuf {
        let d = cfg.join(languages::FOLDER);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn current(s: &Shell) -> Option<String> {
        s.language(s.ws.active().id, s.editor())
            .map(|l| l.name().to_owned())
    }

    /// Wait for the reads in progress (and the ones they start).
    fn settle(s: &mut Shell) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while s.user_langs.loading.is_some() {
            assert!(std::time::Instant::now() < deadline, "no result");
            std::thread::sleep(std::time::Duration::from_millis(2));
            s.poll_user_languages();
        }
    }

    /// The language menu opened and its read finished: whether the folder
    /// was used again.
    fn refresh(s: &mut Shell) -> bool {
        let before = s.user_langs.applied;
        s.refresh_user_languages();
        settle(s);
        s.user_langs.applied > before
    }

    /// Save the active tab and wait for the language read it starts.
    fn save(s: &mut Shell) {
        assert!(s.save());
        settle(s);
    }

    #[test]
    fn without_a_folder_nothing_is_read_and_detection_is_unchanged() {
        let cfg = tempfile::tempdir().unwrap();
        let file = cfg.path().join("view.m");
        std::fs::write(&file, "@interface V\n@end\n").unwrap();
        let mut s = shell(cfg.path());
        s.start_user_languages(&egui::Context::default());
        assert!(s.user_langs.loading.is_none(), "no thread without a folder");
        s.open(&file);
        assert_eq!(current(&s).as_deref(), Some("Objective-C"));
        // Opening the language menu starts no read at all.
        s.refresh_user_languages();
        assert!(s.user_langs.loading.is_none(), "no thread without a folder");
        assert!(!refresh(&mut s));
        assert!(!cfg.path().join(languages::FOLDER).exists());
    }

    /// Runs only the languages step in a frame; whether the frame asked
    /// for another.
    fn poll_frame(s: &mut Shell, ctx: &egui::Context) -> bool {
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| s.poll_user_languages());
        out.textures_delta.clear();
        out.viewport_output
            .values()
            .any(|v| v.repaint_delay != std::time::Duration::MAX)
    }

    /// A folder read wakes the window once, when its result is sent; a
    /// frame while it runs asks for no other (no 16 ms polling, #512),
    /// and a read whose thread ends without a result is over too.
    #[test]
    fn a_folder_read_wakes_the_window_once_without_polling() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let cfg = tempfile::tempdir().unwrap();
        std::fs::write(langs(cfg.path()).join("pascal.language"), PASCAL).unwrap();
        let mut s = shell(cfg.path());
        let ctx = egui::Context::default();
        // egui's first frames ask for more on their own.
        while poll_frame(&mut s, &ctx) {}
        let woken = Arc::new(AtomicUsize::new(0));
        let w = woken.clone();
        ctx.set_request_repaint_callback(move |_| {
            w.fetch_add(1, Ordering::SeqCst);
        });
        s.start_user_languages(&ctx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while woken.load(Ordering::SeqCst) == 0 {
            assert!(std::time::Instant::now() < deadline, "no wake");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(woken.load(Ordering::SeqCst), 1, "one read, one wake");
        // The woken frame uses the result.
        poll_frame(&mut s, &ctx);
        assert!(!s.user_langs.is_loading());
        assert_eq!(s.user_langs.list.len(), 1);
        while poll_frame(&mut s, &ctx) {}

        // A read still running: frames ask for nothing.
        let (tx, rx) = channel::<Option<Loaded>>();
        s.user_langs.loading = Some(rx);
        assert!(
            !poll_frame(&mut s, &ctx),
            "no frame asked for while reading"
        );
        assert!(s.user_langs.is_loading());
        // Its thread ends without a result: the read is over.
        drop(tx);
        assert!(!poll_frame(&mut s, &ctx));
        assert!(!s.user_langs.is_loading());
    }

    #[test]
    fn start_up_reads_in_the_background_and_user_extensions_win() {
        let cfg = tempfile::tempdir().unwrap();
        std::fs::write(langs(cfg.path()).join("pascal.language"), PASCAL).unwrap();
        let file = cfg.path().join("demo.m");
        std::fs::write(&file, "begin end").unwrap();
        let mut s = shell(cfg.path());
        s.open(&file);
        assert_eq!(current(&s).as_deref(), Some("Objective-C"));
        s.start_user_languages(&egui::Context::default());
        settle(&mut s);
        // The user's `m` wins over Objective-C (#467).
        assert_eq!(current(&s).as_deref(), Some("Pascal"));
        assert!(s.user_langs.errors.is_empty());
        // Nothing changed: the menu does not read the folder again.
        assert!(!refresh(&mut s));
    }

    #[test]
    fn toggle_comment_uses_the_first_line_comment() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        std::fs::write(
            dir.join("a.language"),
            "name = Ada-ish\nextensions = ada\nline_comment = -- //",
        )
        .unwrap();
        std::fs::write(dir.join("b.language"), "name = Bare\nextensions = bare").unwrap();
        let ctx = egui::Context::default();
        let mut s = shell(cfg.path());
        assert!(refresh(&mut s));
        let a = cfg.path().join("x.ada");
        std::fs::write(&a, "x := 1;").unwrap();
        s.open(&a);
        s.dispatch(MenuAction::ToggleComment, &ctx);
        assert_eq!(s.editor().document().text(), "-- x := 1;");
        let b = cfg.path().join("x.bare");
        std::fs::write(&b, "y").unwrap();
        s.open(&b);
        s.dispatch(MenuAction::ToggleComment, &ctx);
        assert_eq!(s.editor().document().text(), "y");
        assert_eq!(
            s.status.as_ref().map(|(m, _)| m.as_str()),
            Some("This file type has no line comments.")
        );
    }

    #[test]
    fn saving_a_language_file_reloads_it_and_says_so() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        let def = dir.join("pascal.language");
        std::fs::write(&def, PASCAL).unwrap();
        let code = cfg.path().join("demo.pas");
        std::fs::write(&code, "begin end").unwrap();
        let mut s = shell(cfg.path());
        assert!(refresh(&mut s));
        s.open(&code);
        let code_tab = s.ws.active().id;
        let revision = s.editor().document().revision();
        s.requested
            .insert(code_tab, crate::shell::SyntaxAsk { revision, seq: 1 });
        s.open(&def);
        // Rename the language and save.
        s.editor_mut().replace_range(7..13, "Delphi");
        assert!(s.save());
        // Read in the background: the status bar says so on a later frame.
        assert!(s.user_langs.loading.is_some());
        settle(&mut s);
        assert_eq!(
            s.status.clone(),
            Some(("Language “Delphi” loaded.".to_owned(), false))
        );
        let i = s.ws.position(code_tab).unwrap();
        let name = s
            .language(code_tab, &s.ws.tabs()[i].editor)
            .map(|l| l.name().to_owned());
        assert_eq!(name.as_deref(), Some("Delphi"));
        assert!(
            !s.requested.contains_key(&code_tab),
            "open tabs are highlighted again"
        );
        // A mistake: the status bar says what and that the rest still works.
        let len = s.editor().document().len_chars();
        s.editor_mut().replace_range(len..len, "colour = red\n");
        save(&mut s);
        let (msg, is_error) = s.status.clone().unwrap();
        assert!(is_error);
        assert_eq!(
            msg,
            "pascal.language, line 5: unknown key “colour”. This file was not loaded; other languages still work. Fix it and save again."
        );
        let name = s
            .language(code_tab, &s.ws.tabs()[i].editor)
            .map(|l| l.name().to_owned());
        assert_eq!(name, None, "the file is skipped");
        // Saving any other file changes nothing.
        let other = cfg.path().join("notes.txt");
        std::fs::write(&other, "x").unwrap();
        s.open(&other);
        s.editor_mut().replace_range(0..0, "y");
        assert!(s.save());
        assert!(s.user_langs.loading.is_none(), "no read for other files");
        let saved = s.t("status-saved", &[("name", "notes.txt".into())]);
        assert_eq!(s.status.clone(), Some((saved, false)));
    }

    #[test]
    fn menu_open_picks_up_changes_and_removed_languages_go_back_to_automatic() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        let def = dir.join("pascal.language");
        std::fs::write(&def, PASCAL).unwrap();
        let mut s = shell(cfg.path());
        assert!(refresh(&mut s), "the first look reads the folder");
        assert!(!refresh(&mut s), "nothing changed");
        let id = s.ws.active().id;
        let pascal = s.user_langs.list[0].clone();
        s.lang_override
            .insert(id, Some(Language::User(pascal.clone())));
        // Edited elsewhere: the override follows the new rules.
        std::fs::write(&def, format!("{PASCAL}types = integer\n")).unwrap();
        assert!(refresh(&mut s));
        let Some(Some(Language::User(now))) = s.lang_override.get(&id) else {
            panic!("the choice was dropped");
        };
        assert!(!Arc::ptr_eq(now, &pascal));
        // The old rules are freed once nothing holds them.
        let weak = Arc::downgrade(&pascal);
        drop(pascal);
        assert!(weak.upgrade().is_none(), "reloading leaks nothing");
        // Removed: the tab detects its language again.
        std::fs::remove_file(&def).unwrap();
        assert!(refresh(&mut s));
        assert!(!s.lang_override.contains_key(&id));
        // The whole folder removed after a load: read once more, then idle.
        std::fs::write(&def, PASCAL).unwrap();
        assert!(refresh(&mut s));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(refresh(&mut s), "the removed folder empties the list");
        assert!(s.user_langs.list.is_empty());
        s.refresh_user_languages();
        assert!(s.user_langs.loading.is_none());
        assert!(!s.lang_override.contains_key(&id));
        assert!(s.user_langs.list.is_empty());
    }

    /// A save while a read runs is read again once it ends, and only then
    /// reported.
    #[test]
    fn a_save_during_a_read_is_read_after_it() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        let def = dir.join("pascal.language");
        std::fs::write(&def, "name = Old").unwrap();
        let mut s = shell(cfg.path());
        s.start_user_languages(&egui::Context::default());
        std::fs::write(&def, PASCAL).unwrap();
        s.user_language_saved(&def, true);
        assert!(s.user_langs.again || s.user_langs.loading.is_some());
        settle(&mut s);
        assert_eq!(s.user_langs.list[0].name(), "Pascal");
        assert_eq!(
            s.status.clone(),
            Some(("Language “Pascal” loaded.".to_owned(), false))
        );
    }

    #[test]
    fn errors_read_in_words() {
        let cfg = tempfile::tempdir().unwrap();
        let s = shell(cfg.path());
        let text = |e: FileError| s.user_language_error(&e);
        assert_eq!(
            text(FileError::Encoding {
                file: "a.language".into()
            }),
            "a.language is not UTF-8 text"
        );
        assert_eq!(
            text(FileError::TooMany {
                file: "z.language".into()
            }),
            "z.language was not read: only the first 50 language files are read"
        );
        assert_eq!(
            text(FileError::TooLarge {
                file: "b.language".into()
            }),
            "b.language is larger than 64 KB"
        );
    }

    /// The menu lists bundled and user languages merged by name.
    #[test]
    fn the_menu_list_is_merged_by_name() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        std::fs::write(dir.join("a.language"), "name = zz top").unwrap();
        std::fs::write(dir.join("b.language"), "name = Pascal").unwrap();
        std::fs::write(dir.join("c.language"), "name = Ada").unwrap();
        let mut s = shell(cfg.path());
        assert!(refresh(&mut s));
        let names: Vec<String> = s
            .languages_by_name()
            .iter()
            .map(|l| l.name().to_owned())
            .collect();
        assert_eq!(names.len(), Lang::ALL.len() + 3);
        assert!(
            names.is_sorted_by(|a, b| name_order(a, b).is_lt()),
            "{names:?}"
        );
        assert_eq!(names[0], "Ada");
        assert_eq!(names.last().map(String::as_str), Some("zz top"));
    }

    struct Harness {
        shell: Shell,
        ctx: egui::Context,
        time: f64,
    }

    impl Harness {
        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::accesskit::Role)> {
            self.time += 0.05;
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0, 700.0),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let shell = &mut self.shell;
            let mut out = self.ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.status_panel(ui);
                shell.focus.end_frame(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output
                .accesskit_update
                .map(|u| {
                    u.nodes
                        .into_iter()
                        .filter_map(|(_, n)| {
                            let text = n.label().or(n.value()).map(str::to_owned)?;
                            Some((text, n.role()))
                        })
                        .collect()
                })
                .unwrap_or_default()
        }

        fn click(&mut self, id: egui::Id) -> Vec<(String, egui::accesskit::Role)> {
            let at = self.ctx.read_response(id).unwrap().rect.center();
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.frame(vec![egui::Event::PointerMoved(at)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
            self.frame(Vec::new())
        }
    }

    /// G3: the language menu lists a user language by its name and has
    /// Open Languages Folder and the error of a bad file, readable by a
    /// screen reader.
    #[test]
    fn the_language_menu_shows_user_languages_the_folder_item_and_errors() {
        let cfg = tempfile::tempdir().unwrap();
        let dir = langs(cfg.path());
        std::fs::write(dir.join("pascal.language"), PASCAL).unwrap();
        std::fs::write(
            dir.join("broken.language"),
            "name = Broken\nkeywords = 9x\n",
        )
        .unwrap();
        let mut h = Harness {
            shell: shell(cfg.path()),
            ctx: egui::Context::default(),
            time: 0.0,
        };
        h.ctx.enable_accesskit();
        h.shell.start_user_languages(&h.ctx);
        settle(&mut h.shell);
        h.frame(Vec::new());
        // The language is the last stop, at the right (#549).
        let lang = *h.shell.focus.last.status.last().unwrap();
        let nodes = h.click(lang);
        let has = |text: &str, role| nodes.iter().any(|(t, r)| t == text && *r == role);
        use egui::accesskit::Role;
        assert!(has("Open Languages Folder", Role::Button), "{nodes:?}");
        assert!(
            nodes.iter().any(|(t, _)| t == "Pascal"),
            "the user language is listed: {nodes:?}"
        );
        assert!(
            nodes
                .iter()
                .any(|(t, _)| t
                    == "broken.language, line 2: “keywords” has a value that is not allowed"),
            "{nodes:?}"
        );
        assert!(h.shell.user_langs.menu_open);
    }

    /// Open Languages Folder creates the folder; it is a palette command
    /// (in no menu bar menu, like Unpin Tab).
    #[test]
    fn open_languages_folder_is_a_command() {
        let cfg = tempfile::tempdir().unwrap();
        let s = shell(cfg.path());
        assert!(s.enabled(MenuAction::OpenLanguagesFolder));
        assert_eq!(
            s.t(MenuAction::OpenLanguagesFolder.label_id(), &[]),
            "Open Languages Folder"
        );
        assert!(MenuAction::ALL.contains(&MenuAction::OpenLanguagesFolder));
        let none = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        assert!(!none.enabled(MenuAction::OpenLanguagesFolder));
    }
}
