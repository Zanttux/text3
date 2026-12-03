//! User-defined languages in the shell (#467): reading the languages
//! folder (in the background at start, only if it exists), reading it
//! again when the language menu opens and a file changed or when a
//! `.language` file there is saved, and the errors shown in the language
//! menu's footer and, after a save, in the status bar.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use eframe::egui;
use text3_app::languages::{self, FileError, Loaded, Stamp};
use text3_language::user::ErrorKind;
use text3_language::{Language, UserLanguage};

use super::Shell;
use crate::menu::MenuAction;
use crate::theme;

#[derive(Default)]
pub(super) struct UserLanguages {
    /// Loaded languages, in file name order.
    pub list: Vec<Arc<UserLanguage>>,
    /// The file name of each language.
    files: Vec<String>,
    pub errors: Vec<FileError>,
    stamp: Stamp,
    /// The read started at start-up, until it arrives.
    loading: Option<Receiver<Loaded>>,
    /// The language menu was open last frame.
    pub menu_open: bool,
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
        let Some(dir) = self.languages_dir().filter(|d| d.is_dir()) else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("text3-languages".into())
            .spawn(move || {
                let _ = tx.send(languages::load(&dir));
                ctx.request_repaint();
            });
        if spawned.is_ok() {
            self.user_langs.loading = Some(rx);
        }
    }

    /// Take the start-up read once it has arrived.
    pub(super) fn poll_user_languages(&mut self) {
        let Some(rx) = &self.user_langs.loading else {
            return;
        };
        match rx.try_recv() {
            Ok(loaded) => {
                self.user_langs.loading = None;
                self.apply_user_languages(loaded);
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.user_langs.loading = None,
        }
    }

    /// The language menu opened: read the folder again if a file's size
    /// or modification time changed (or one was added or removed).
    /// Whether it was read.
    pub(super) fn refresh_user_languages(&mut self) -> bool {
        if self.user_langs.loading.is_some() {
            return false;
        }
        let Some(dir) = self.languages_dir() else {
            return false;
        };
        if languages::stamp(&dir) == self.user_langs.stamp {
            return false;
        }
        self.apply_user_languages(languages::load(&dir));
        true
    }

    /// Use a fresh read of the folder. Tabs on automatic detection detect
    /// again; a tab set to a user language gets that language's new rules,
    /// or goes back to automatic detection when it is gone.
    fn apply_user_languages(&mut self, mut loaded: Loaded) {
        languages::keep_unchanged(&mut loaded.languages, &self.user_langs.list);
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
        self.user_langs.list = loaded.languages;
        self.user_langs.files = loaded.files;
        self.user_langs.errors = loaded.errors;
        self.user_langs.stamp = loaded.stamp;
        // Ask again for every tab: unchanged languages and texts come back
        // from the worker at once.
        self.requested.clear();
        self.ctx.request_repaint();
    }

    /// A file was saved at `path`: if it is a `.language` file in the
    /// languages folder, read the folder again and say in the status bar
    /// whether that language loaded.
    pub(super) fn user_language_saved(&mut self, path: &Path) {
        let Some(dir) = self.languages_dir() else {
            return;
        };
        if !languages::is_language_file(&dir, path) {
            return;
        }
        // A start-up read still on its way is older than this file.
        self.user_langs.loading = None;
        self.apply_user_languages(languages::load(&dir));
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(e) = self.user_langs.errors.iter().find(|e| e.file() == file) {
            let error = self.user_language_error(e);
            let msg = self.t("language-error-skipped", &[("error", error.into())]);
            self.status = Some((msg, true));
        } else if let Some(i) = self.user_langs.files.iter().position(|f| *f == file) {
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
        for e in &self.user_langs.errors {
            let text = egui::RichText::new(self.user_language_error(e)).color(warning);
            ui.add(egui::Label::new(text).wrap());
        }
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

    /// Wait for the start-up read.
    fn settle(s: &mut Shell) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while s.user_langs.loading.is_some() {
            assert!(std::time::Instant::now() < deadline, "no result");
            std::thread::sleep(std::time::Duration::from_millis(2));
            s.poll_user_languages();
        }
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
        // Opening the language menu finds nothing new.
        assert!(!s.refresh_user_languages());
        assert!(!cfg.path().join(languages::FOLDER).exists());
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
        assert!(!s.refresh_user_languages());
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
        s.refresh_user_languages();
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
        s.refresh_user_languages();
        s.open(&code);
        let code_tab = s.ws.active().id;
        s.requested
            .insert(code_tab, s.editor().document().revision());
        s.open(&def);
        // Rename the language and save.
        s.editor_mut().replace_range(7..13, "Delphi");
        assert!(s.save());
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
        assert!(s.save());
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
        assert!(
            s.refresh_user_languages(),
            "the first look reads the folder"
        );
        assert!(!s.refresh_user_languages(), "nothing changed");
        let id = s.ws.active().id;
        let pascal = s.user_langs.list[0].clone();
        s.lang_override
            .insert(id, Some(Language::User(pascal.clone())));
        // Edited elsewhere: the override follows the new rules.
        std::fs::write(&def, format!("{PASCAL}types = integer\n")).unwrap();
        assert!(s.refresh_user_languages());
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
        assert!(s.refresh_user_languages());
        assert!(!s.lang_override.contains_key(&id));
        assert!(s.user_langs.list.is_empty());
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
                egui::Panel::bottom("status").show(ui, |ui| shell.status_bar(ui));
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
        // Left to right: Ln/Col, count, language, ...
        let lang = h.shell.focus.last.status[2];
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
