//! Extension packages in the shell (#942, ADR 0007): languages, themes and
//! recipes; commands (#1209) are only named.
//! The first frame makes one `metadata()` call on `extensions/` (inside
//! `start_user_languages`); only if the folder exists a `text3-extensions`
//! thread lists and reads it, and the result is used on the frame its wake
//! asks for. The folder is read again when the language menu or Settings ›
//! Appearance opens and a file changed. Nothing is polled. Languages merge
//! into the language list (the user's own and bundled ones win a clash),
//! themes into the theme list after the user's themes.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui;
use text3_app::extinstall::{MAX_MODULE, MODULE};

use crate::extensions::{self, ExtError, Loaded, Options, PackageLanguage, Reason, Stamp, What};
use crate::themes::ThemeEntry;

use super::Shell;

/// Error lines shown at most, then "and N more".
const MAX_LINES: usize = 32;

/// The interface language and the lines made for it.
type Lines = (String, Vec<(u8, String)>, [usize; 3]);

#[derive(Default)]
pub(super) struct Extensions {
    pub themes: Vec<ThemeEntry>,
    pub languages: Vec<PackageLanguage>,
    /// Packages with a valid manifest, those turned off too.
    pub packages: Vec<extensions::Package>,
    pub broken: Vec<extensions::Broken>,
    /// Settings › Extensions is shown.
    pub page: bool,
    /// The package whose row gets the keyboard after Remove (`None` in it:
    /// the first button).
    pub focus: Option<Option<String>>,
    pub errors: Vec<ExtError>,
    /// Languages left out because the user's own already had the name.
    pub clashes: Vec<ExtError>,
    stamp: Stamp,
    /// The localized lines, with where each belongs (0 whole package, 1
    /// language, 2 theme), made once per read and language; the footers
    /// draw them every frame.
    lines: std::cell::RefCell<Option<Lines>>,
    /// The read in progress: `None` is sent when nothing changed.
    loading: Option<Receiver<Option<Loaded>>>,
    again: bool,
}

impl Extensions {
    /// A read of the folder is running.
    pub(super) fn is_loading(&self) -> bool {
        self.loading.is_some()
    }
}

impl Shell {
    /// The extensions folder (`extensions` in the settings folder).
    pub(super) fn extensions_dir(&self) -> Option<PathBuf> {
        self.settings_dir
            .as_ref()
            .map(|d| d.join(extensions::FOLDER))
    }

    /// At start: one `metadata()` call. Only a folder that exists is read,
    /// on a background thread.
    pub(super) fn start_extensions(&mut self) {
        if !self.settings.extensions_off.all
            && self.settings_dir.as_deref().is_some_and(extensions::exists)
        {
            self.read_extensions(true);
        }
    }

    /// The language menu or Settings › Appearance opened: read again if
    /// something changed (or the folder is gone and packages were loaded).
    pub(super) fn refresh_extensions(&mut self) {
        if self.settings.extensions_off.all && !self.ext.page {
            return;
        }
        let exists = self.settings_dir.as_deref().is_some_and(extensions::exists);
        if exists || self.ext.stamp != Stamp::default() {
            self.read_extensions(false);
        }
    }

    pub(super) fn read_extensions(&mut self, always: bool) {
        let Some(dir) = self.extensions_dir() else {
            return;
        };
        if self.ext.loading.is_some() {
            self.ext.again |= always;
            return;
        }
        let known = (!always).then(|| self.ext.stamp.clone());
        let options = Options {
            off: self.settings.extensions_off.clone(),
            hash: self.ext.page,
        };
        let ctx: egui::Context = self.ctx.clone();
        let (tx, rx) = channel();
        let spawned = std::thread::Builder::new()
            .name("text3-extensions".into())
            .spawn(move || {
                let scan = extensions::scan(&dir);
                let result = match known {
                    Some(k) if scan.stamp() == &k => None,
                    _ => Some(extensions::read(scan, &options)),
                };
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        self.ext.loading = spawned.ok().map(|_| rx);
    }

    /// Use a finished read; nothing is polled while one runs.
    pub(super) fn poll_extensions(&mut self) {
        let Some(rx) = &self.ext.loading else {
            return;
        };
        let result = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => None,
        };
        self.ext.loading = None;
        // Asked again meanwhile, as when a package was turned off: what
        // this read found is out of date.
        if let Some(loaded) = result.filter(|_| !self.ext.again) {
            self.apply_extensions(loaded);
        }
        if std::mem::take(&mut self.ext.again) {
            self.read_extensions(true);
        }
    }

    fn apply_extensions(&mut self, mut loaded: Loaded) {
        // Unchanged languages keep their `Arc`, so open tabs are not
        // highlighted again.
        let mut langs: Vec<_> = loaded
            .languages
            .iter()
            .map(|l| l.language.clone())
            .collect();
        let old: Vec<_> = self
            .ext
            .languages
            .iter()
            .map(|l| l.language.clone())
            .collect();
        text3_app::languages::keep_unchanged(&mut langs, &old);
        for (p, l) in loaded.languages.iter_mut().zip(langs) {
            p.language = l;
        }
        let same_languages = loaded.languages.len() == self.ext.languages.len()
            && loaded
                .languages
                .iter()
                .zip(&self.ext.languages)
                .all(|(a, b)| std::sync::Arc::ptr_eq(&a.language, &b.language));
        let before = self.chosen_entry().map(|t| t.palette);
        self.ext.languages = loaded.languages;
        self.ext.themes = loaded.themes;
        self.ext.packages = loaded.packages;
        self.ext.broken = loaded.broken;
        self.ext.errors = loaded.errors;
        self.ext.stamp = loaded.stamp;
        *self.ext.lines.borrow_mut() = None;
        if !self.themes.list.is_empty() {
            self.themes.list.retain(|t| !t.id.starts_with("ext:"));
            let themes = self.ext.themes.clone();
            self.themes.list.extend(themes);
            if before != self.chosen_entry().map(|t| t.palette) {
                self.applied_theme = None;
            }
        }
        if !same_languages {
            self.merge_languages_again();
        }
        self.ctx.request_repaint();
    }

    /// Append the package languages to a fresh read of the user's own
    /// (`loaded`): a name already used by a bundled or user language
    /// stays with that one, and the package's is reported.
    pub(super) fn merge_extension_languages(&mut self, loaded: &mut text3_app::languages::Loaded) {
        self.ext.clashes.clear();
        *self.ext.lines.borrow_mut() = None;
        for p in &self.ext.languages {
            let name = p.language.name().to_lowercase();
            if loaded
                .languages
                .iter()
                .any(|l| l.name().to_lowercase() == name)
            {
                self.ext
                    .clashes
                    .push(extensions::clash(&p.package, p.language.name()));
                continue;
            }
            loaded.languages.push(p.language.clone());
            loaded.files.push(format!("{}/{}", p.package, p.file));
        }
    }

    /// The localized lines for the errors of packages: `package: reason`,
    /// the first [`MAX_LINES`] and one "and N more" line. `languages` and
    /// `themes` choose which file errors a surface shows; errors about a
    /// whole package are in both. Made once per read and interface
    /// language, not per frame.
    pub(super) fn extension_errors(&self, languages: bool, themes: bool) -> Vec<String> {
        let locale = self.l10n.locale();
        let mut cache = self.ext.lines.borrow_mut();
        if cache.as_ref().is_none_or(|(l, ..)| *l != locale) {
            // At most MAX_LINES of a place can be shown: only those are
            // localized, the rest is counted.
            let mut counts = [0; 3];
            let mut lines = Vec::new();
            for e in self.ext.errors.iter().chain(&self.ext.clashes) {
                if self.settings.extensions_off.has(&e.package) {
                    continue;
                }
                let place: u8 = match e.reason {
                    Reason::Language(_) | Reason::Clash { .. } | Reason::Claimed { .. } => 1,
                    Reason::Theme(_) => 2,
                    _ => 0,
                };
                let n = &mut counts[usize::from(place)];
                *n += 1;
                if *n <= MAX_LINES {
                    lines.push((place, self.extension_error(e)));
                }
            }
            *cache = Some((locale, lines, counts));
        }
        let Some((_, lines, counts)) = cache.as_ref() else {
            return Vec::new();
        };
        let on = [languages || themes, languages, themes];
        let mut shown: Vec<&(u8, String)> = lines
            .iter()
            .filter(|(place, _)| on[usize::from(*place)])
            .collect();
        let total: usize = counts
            .iter()
            .zip(on)
            .filter(|(_, on)| *on)
            .map(|(n, _)| n)
            .sum();
        let more = total.saturating_sub(MAX_LINES);
        shown.truncate(MAX_LINES);
        let mut out: Vec<String> = shown.into_iter().map(|(_, t)| t.clone()).collect();
        if more > 0 {
            out.push(self.t("extension-error-more", &[("count", (more as i64).into())]));
        }
        out
    }

    fn extension_error(&self, e: &ExtError) -> String {
        self.t(
            "extension-error-package",
            &[
                (
                    "package",
                    text3_app::recipes::clean_label(&e.package).into(),
                ),
                ("reason", self.extension_reason(&e.reason).into()),
            ],
        )
    }

    /// Why a package, or one of its files, is not used.
    pub(super) fn extension_reason(&self, reason: &Reason) -> String {
        // Folder and file names are the package's: no control or
        // bidirectional characters in a line shown.
        let clean = |s: &str| text3_app::recipes::clean_label(s);
        let file = |f: &String| ("file", clean(f).into());
        match reason {
            Reason::Manifest => self.t("extension-error-manifest", &[]),
            Reason::BadId => self.t("extension-error-id", &[]),
            Reason::Api => self.t("extension-error-api", &[]),
            Reason::Commands => self.t("extension-error-commands", &[file(&MODULE.to_owned())]),
            Reason::Module => self.t(
                "extension-error-module",
                &[
                    file(&MODULE.to_owned()),
                    ("max", ((MAX_MODULE / 1024 / 1024) as i64).into()),
                ],
            ),
            Reason::NotWasm => self.t("extension-error-wasm", &[file(&MODULE.to_owned())]),
            Reason::Code { file: f } => self.t("extension-error-entry", &[file(f)]),
            Reason::Limit { max, what } => {
                let what = match what {
                    What::Packages => self.t("extension-what-packages", &[]),
                    What::Files => self.t("extension-what-files", &[]),
                    What::RecipeMb => self.t("extension-what-recipe-mb", &[]),
                    What::Mb => self.t("extension-what-mb", &[]),
                };
                self.t(
                    "extension-error-limit",
                    &[("max", (*max as i64).into()), ("what", what.into())],
                )
            }
            Reason::Link { file: f } => self.t("extension-error-link", &[file(f)]),
            Reason::Language(fe) => self.user_language_error(fe),
            Reason::Theme(te) => self.theme_error(te),
            Reason::Recipe { file: f } => self.t(
                "extension-error-recipe",
                &[file(f), ("max", (extensions::MAX_FILE_KB as i64).into())],
            ),
            Reason::Claimed { name } => {
                self.t("extension-error-claimed", &[("name", clean(name).into())])
            }
            Reason::Clash { name } => {
                self.t("extension-error-clash", &[("name", clean(name).into())])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::MenuAction;
    use std::path::Path;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    fn shell(cfg: &Path, chosen: Option<&str>) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings {
                color_theme: chosen.map(str::to_owned),
                ..Settings::default()
            },
            Some(cfg.to_path_buf()),
        )
    }

    fn settle(s: &mut Shell) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while s.ext.is_loading() || s.user_langs.is_loading() {
            assert!(std::time::Instant::now() < end, "no result");
            std::thread::sleep(std::time::Duration::from_millis(2));
            s.poll_extensions();
            s.poll_user_languages();
        }
    }

    fn package(cfg: &Path) {
        let d = cfg.join("extensions/demo");
        std::fs::create_dir_all(d.join("languages")).unwrap();
        std::fs::create_dir_all(d.join("themes")).unwrap();
        std::fs::write(
            d.join("package.toml"),
            "format = 1\nname = Demo\nversion = 1\n",
        )
        .unwrap();
        std::fs::write(
            d.join("languages/z.language"),
            "name = Zed\nextensions = zed\n",
        )
        .unwrap();
        std::fs::write(d.join("languages/p.language"), "name = Pascal\n").unwrap();
        std::fs::write(
            d.join("themes/night.theme"),
            "name = Night\ncanvas = #001122\n",
        )
        .unwrap();
    }

    #[test]
    fn no_folder_means_no_thread_and_no_entries() {
        let cfg = tempfile::tempdir().unwrap();
        let mut s = shell(cfg.path(), None);
        s.start_user_languages(&egui::Context::default());
        assert!(!s.ext.is_loading());
        s.refresh_extensions();
        assert!(!s.ext.is_loading(), "not even on a menu open");
        assert!(s.ext.packages.is_empty() && s.extension_errors(true, true).is_empty());
    }

    #[test]
    fn packages_merge_into_languages_and_themes_and_user_names_win() {
        let cfg = tempfile::tempdir().unwrap();
        package(cfg.path());
        let own = cfg.path().join("languages");
        std::fs::create_dir_all(&own).unwrap();
        std::fs::write(
            own.join("pascal.language"),
            "name = Pascal\nextensions = pas\n",
        )
        .unwrap();
        let mut s = shell(cfg.path(), None);
        s.load_chosen_theme();
        s.start_user_languages(&egui::Context::default());
        settle(&mut s);
        let names: Vec<_> = s
            .languages_by_name()
            .iter()
            .map(|l| l.name().to_owned())
            .collect();
        assert!(names.contains(&"Zed".to_owned()), "{names:?}");
        assert_eq!(names.iter().filter(|n| *n == "Pascal").count(), 1);
        let ids: Vec<_> = s.themes.list.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.last(), Some(&"ext:demo/night"));
        let lines = s.extension_errors(true, true);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].starts_with("demo: "), "{lines:?}");
        assert!(s.t("extensions-open-folder", &[]).contains("Extensions"));
        assert!(s.enabled(MenuAction::OpenExtensionsFolder));
    }

    #[test]
    fn a_chosen_package_theme_is_there_before_the_folder_is_read() {
        let cfg = tempfile::tempdir().unwrap();
        package(cfg.path());
        let mut s = shell(cfg.path(), Some("ext:demo/night"));
        s.load_chosen_theme();
        assert!(s.chosen_palette().is_some(), "first frame has the colours");
        s.start_user_languages(&egui::Context::default());
        settle(&mut s);
        assert!(s.chosen_palette().is_some());
    }

    /// #966: a package's theme is checked for contrast like a user theme.
    #[test]
    fn a_faint_package_theme_has_a_contrast_line() {
        let cfg = tempfile::tempdir().unwrap();
        package(cfg.path());
        std::fs::write(
            cfg.path().join("extensions/demo/themes/faint.theme"),
            "name = Faint\ncanvas = #101010\ntext = #333333\n",
        )
        .unwrap();
        for (id, faint) in [("ext:demo/faint", true), ("ext:demo/night", false)] {
            let mut s = shell(cfg.path(), Some(id));
            s.load_chosen_theme();
            assert_eq!(s.theme_contrast_note(), None, "not before the first frame");
            s.start_user_languages(&egui::Context::default());
            settle(&mut s);
            assert_eq!(s.theme_contrast_note().is_some(), faint, "{id}");
            s.reload_themes();
            assert_eq!(s.theme_contrast_note().is_some(), faint, "{id}: read again");
        }
    }

    #[test]
    fn a_changed_folder_is_read_again_and_an_unchanged_one_is_not() {
        let cfg = tempfile::tempdir().unwrap();
        package(cfg.path());
        let mut s = shell(cfg.path(), None);
        s.start_user_languages(&egui::Context::default());
        settle(&mut s);
        let first = s.ext.languages[0].language.clone();
        s.refresh_extensions();
        settle(&mut s);
        assert!(std::sync::Arc::ptr_eq(&first, &s.ext.languages[0].language));
        std::fs::write(
            cfg.path().join("extensions/demo/languages/q.language"),
            "name = Quux\n",
        )
        .unwrap();
        s.refresh_extensions();
        settle(&mut s);
        assert!(s.languages_by_name().iter().any(|l| l.name() == "Quux"));
        std::fs::remove_dir_all(cfg.path().join("extensions")).unwrap();
        s.refresh_extensions();
        settle(&mut s);
        assert!(!s.languages_by_name().iter().any(|l| l.name() == "Quux"));
        assert!(s.ext.themes.is_empty());
    }

    #[test]
    fn error_lines_are_capped_and_made_once() {
        let cfg = tempfile::tempdir().unwrap();
        let d = cfg.path().join("extensions/demo");
        std::fs::create_dir_all(d.join("languages")).unwrap();
        std::fs::write(
            d.join("package.toml"),
            "format = 1\nname = D\nversion = 1\n",
        )
        .unwrap();
        for i in 0..50 {
            std::fs::write(d.join(format!("languages/b{i:02}.language")), "bogus = 1\n").unwrap();
        }
        let mut s = shell(cfg.path(), None);
        s.start_user_languages(&egui::Context::default());
        settle(&mut s);
        let lines = s.extension_errors(true, false);
        assert_eq!(lines.len(), 33);
        assert!(lines[32].contains("18"), "{}", lines[32]);
        assert_eq!(s.extension_errors(false, true).len(), 0);
        assert!(s.ext.lines.borrow().is_some(), "kept for the next frame");
        assert_eq!(s.extension_errors(true, false), lines);
    }
}
