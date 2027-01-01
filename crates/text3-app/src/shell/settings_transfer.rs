//! Tools › Export Settings… and Import Settings… (#1139): the system's
//! dialogs, one confirmation that tells what an import changes, and using
//! the new settings. The file itself is `text3_app::settings_file`.

use text3_app::settings_file::{
    self, ApplyError, Bundle, ExportError, Kind, Plan, PlanError, ReadError,
};
use text3_app::zipread::{MAX_ENTRIES, MAX_TOTAL, Refused};

use super::extension_install::{Confirmation, package_text};
use super::*;
use crate::extensions::{Reason, What};

/// Changed settings named in the confirmation; the rest are counted.
const NAMED: usize = 10;

/// Longest value shown (a toolbar names its items).
const VALUE_MAX: usize = 120;

/// The file to confirm.
pub(super) struct Import {
    new: Bundle,
    pub text: Confirmation,
}

impl Shell {
    pub(super) fn export_settings(&mut self) {
        let filter = self.t("settings-file-filter", &[]);
        let chosen = self.native_dialog(|d| {
            d.add_filter(filter, &["zip"])
                .set_file_name(settings_file::FILE_NAME)
                .save_file()
        });
        if let Some(path) = chosen {
            self.export_settings_to(&path);
        }
    }

    pub(super) fn export_settings_to(&mut self, path: &Path) {
        let result = self.present().and_then(|now| {
            let zip = now.to_zip().map_err(|r| self.refused_reason(&r))?;
            let backups = self.ws.save_backups();
            text3_io::export(path, &zip, backups.as_deref()).map_err(|e| e.to_string())?;
            Ok(now.has_macros())
        });
        self.status = Some(match result {
            Ok(true) => (self.t("settings-exported-macros", &[]), false),
            Ok(false) => (self.t("settings-exported", &[]), false),
            Err(why) => (
                self.t("settings-export-failed", &[("reason", why.into())]),
                true,
            ),
        });
    }

    /// The present settings and files, or why they cannot be had.
    fn present(&self) -> Result<Bundle, String> {
        let dir = self
            .settings_dir
            .as_deref()
            .ok_or_else(|| self.t("settings-theme-import-no-folder", &[]))?;
        Bundle::collect(dir, &self.settings).map_err(|e| match e {
            ExportError::Refused(r) => self.refused_reason(&r),
            ExportError::Read(path, e) if e.kind() == std::io::ErrorKind::InvalidData => {
                let why = self.t("extension-error-read", &[]);
                format!("{}: {why}", path.display())
            }
            ExportError::Read(path, e) => format!("{}: {e}", path.display()),
        })
    }

    fn refused_reason(&self, r: &Refused) -> String {
        let file = |id: &str, f: &str| self.t(id, &[("file", package_text(f).into())]);
        let limit = |max: usize, what: What| self.extension_reason(&Reason::Limit { max, what });
        match r {
            Refused::Damaged => self.t("settings-import-other", &[]),
            Refused::Entry(f) => file("extension-error-entry", f),
            Refused::Link(f) => file("extension-error-link", f),
            Refused::Duplicate(f) => file("extension-error-duplicate", f),
            Refused::TooMany => limit(MAX_ENTRIES, What::Files),
            Refused::TooBig | Refused::Apart(_) => limit(MAX_TOTAL / 1024 / 1024, What::Mb),
        }
    }

    pub(super) fn import_settings(&mut self) {
        let filter = self.t("settings-file-filter", &[]);
        let chosen = self.native_dialog(|d| d.add_filter(filter, &["zip"]).pick_file());
        if let Some(path) = chosen {
            self.import_settings_from(&path);
        }
    }

    /// Read `path` and ask, or say why not.
    pub(super) fn import_settings_from(&mut self, path: &Path) {
        match self.prepare_import(path) {
            Ok(Some(import)) => {
                self.settings_import = Some(Box::new(import));
                self.dialog = Some(Dialog::ImportSettings);
                self.ctx
                    .data_mut(|d| d.remove::<bool>(dialogs::focus_key()));
            }
            Ok(None) => self.status = Some((self.t("settings-import-same", &[]), false)),
            Err(why) => self.import_failed(why),
        }
    }

    fn import_failed(&mut self, why: String) {
        let line = self.t("settings-import-failed", &[("reason", why.into())]);
        self.status = Some((line, true));
    }

    fn plan(&self, new: &Bundle, now: &Bundle) -> Result<Plan, String> {
        let dir = self.settings_dir.as_deref().unwrap_or(Path::new(""));
        Plan::new(new, now, &self.settings, dir).map_err(|e| match e {
            PlanError::TooManyMacros => self.t("settings-import-macros-full", &[]),
            PlanError::Refused(r) => self.refused_reason(&r),
        })
    }

    /// `None`: nothing would change.
    fn prepare_import(&self, path: &Path) -> Result<Option<Import>, String> {
        let zip = settings_file::read_file(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| self.refused_reason(&Refused::TooBig))?;
        let new = Bundle::read(&zip).map_err(|e| match e {
            ReadError::Refused(r) => self.refused_reason(&r),
            ReadError::Other => self.t("settings-import-other", &[]),
            ReadError::Newer => self.t("settings-import-newer", &[]),
        })?;
        let plan = self.plan(&new, &self.present()?)?;
        if plan.is_empty(&self.settings) {
            return Ok(None);
        }
        let text = self.import_confirmation(&plan);
        Ok(Some(Import { new, text }))
    }

    fn import_confirmation(&self, plan: &Plan) -> Confirmation {
        let mut lines = Vec::new();
        let count = |id: &str, n: usize| self.t(id, &[("count", (n as i64).into())]);
        let changes = self.changed_settings(&plan.settings);
        if !changes.is_empty() {
            lines.push(count("settings-import-changes", changes.len()));
            let more = changes.len().saturating_sub(NAMED);
            lines.extend(changes.into_iter().take(NAMED));
            if more > 0 {
                lines.push(count("settings-import-more", more));
            }
        }
        let (old, new) = (&self.settings.keymap.custom, &plan.settings.keymap.custom);
        let keys: std::collections::BTreeSet<_> = old.keys().chain(new.keys()).collect();
        let keys = keys.iter().filter(|k| old.get(**k) != new.get(**k)).count();
        if keys > 0 {
            lines.push(count("settings-import-shortcuts", keys));
        }
        for (kind, added, replaced) in &plan.counts {
            let id = match kind {
                Kind::Themes => "settings-import-themes",
                Kind::Languages => "settings-import-languages",
                Kind::Recipes => "settings-import-recipes",
                Kind::Macros => "settings-import-macros",
            };
            let numbers = [
                ("added", (*added as i64).into()),
                ("replaced", (*replaced as i64).into()),
            ];
            lines.push(self.t(id, &numbers));
        }
        lines.push(self.t("settings-import-note", &[]));
        if let Some(dir) = &self.settings_dir {
            let path = settings_file::backup_path(dir).display().to_string();
            lines.push(self.t("settings-import-backup", &[("file", path.into())]));
        }
        Confirmation {
            title: self.t("settings-import-title", &[]),
            lines: lines.into_iter().map(|l| (l, false)).collect(),
            button: self.t("settings-import-button", &[]),
        }
    }

    /// "Name: old → new" for each setting that `new` changes.
    pub(super) fn changed_settings(&self, new: &Settings) -> Vec<String> {
        let (old, new) = (
            self.setting_values(&self.settings),
            self.setting_values(new),
        );
        old.into_iter()
            .zip(new)
            .filter(|((_, old), (_, new))| old != new)
            .map(|((name, old), (_, new))| {
                let short = |v: &str| text3_app::recipes::clean_label_within(v, VALUE_MAX);
                let args = [
                    ("name", self.t(name, &[]).into()),
                    ("old", short(&old).into()),
                    ("new", short(&new).into()),
                ];
                self.t("settings-import-change", &args)
            })
            .collect()
    }

    /// Every setting that travels, by the name it has in Settings, and its
    /// value in words. Shortcuts of one's own are counted elsewhere.
    pub(super) fn setting_values(&self, s: &Settings) -> Vec<(&'static str, String)> {
        use text3_app::toolbar::Display;
        // Every field by name: a new one does not compile here before it
        // is told below, or is this computer's own (`Settings::keep_own`).
        let Settings {
            font_size,
            tab_width,
            insert_spaces,
            theme,
            restore_session,
            hot_exit,
            locale,
            keymap,
            update_channel,
            local_history,
            word_wrap,
            minimap,
            invisibles,
            indent_guides,
            color_swatches,
            column_guide,
            guide_column,
            vim_keys,
            change_marks,
            suggest_words,
            close_pairs,
            search_ignored,
            auto_save,
            mark_word,
            editor_font,
            color_theme,
            show_counts,
            show_example_recipes,
            tab_scroll_arrows,
            spelling_language,
            toolbar_visible,
            toolbar_items,
            toolbar_appearance,
            print,
            last_update_check: _,
            icon_pack: _,
            default_apps_asked: _,
            updates_asked: _,
            support_note_seen_version: _,
            support_note_off: _,
            project_folder: _,
            sidebar_open: _,
            extensions_off: _,
            goto_moved_notice: _,
        } = s;
        let t = |id: &str| self.t(id, &[]);
        let onoff = |on: bool| {
            t(if on {
                "settings-value-on"
            } else {
                "settings-value-off"
            })
        };
        let theme_l = match color_theme.as_deref() {
            Some(id) => match self.themes.list.iter().find(|t| t.id == id) {
                Some(t) => package_text(&t.name),
                None => package_text(id.strip_prefix("user:").unwrap_or(id)),
            },
            None => t(match theme {
                ThemeChoice::System => "settings-theme-system",
                ThemeChoice::Light => "settings-theme-light",
                ThemeChoice::Dark => "settings-theme-dark",
                ThemeChoice::HighContrast => "settings-theme-high-contrast",
                ThemeChoice::HighContrastLight => "settings-theme-high-contrast-light",
            }),
        };
        let language = match locale.as_deref() {
            None => t("settings-language-system"),
            Some(tag) => text3_i18n::LANGUAGES
                .iter()
                .find(|(l, _)| *l == tag)
                .map_or_else(|| package_text(tag), |(_, name)| (*name).to_owned()),
        };
        let toolbar = {
            let a = toolbar_appearance;
            let display = match a.display {
                Display::Icons => "toolbar-icons-only",
                Display::IconsAndText => "toolbar-icons-text",
                Display::Text => "toolbar-text-only",
            };
            let size = if a.large {
                "toolbar-icon-large"
            } else {
                "toolbar-icon-small"
            };
            format!("{}, {}", t(display), t(size))
        };
        let items = match toolbar_items {
            None => t("settings-icons-default"),
            Some(items) => items
                .iter()
                .map(|id| match MenuAction::from_id(id) {
                    Some(a) => t(a.label_id()),
                    None => package_text(id),
                })
                .collect::<Vec<_>>()
                .join(", "),
        };
        let mut icons = toolbar_appearance
            .icons
            .iter()
            .map(|(a, i)| package_text(&format!("{a}: {i}")))
            .collect::<Vec<_>>()
            .join(", ");
        if icons.is_empty() {
            icons = t("settings-icons-default");
        }
        vec![
            (
                "settings-check-updates",
                t(match update_channel {
                    UpdateChannel::Off => "settings-updates-off",
                    UpdateChannel::Stable => "settings-updates-stable",
                    UpdateChannel::Nightly => "settings-updates-nightly",
                }),
            ),
            ("settings-language", language),
            ("settings-restore-session", onoff(*restore_session)),
            ("settings-hot-exit", onoff(*hot_exit)),
            ("settings-auto-save", onoff(*auto_save)),
            ("settings-local-history", onoff(*local_history)),
            ("settings-theme", theme_l),
            (
                "settings-font",
                match editor_font {
                    Some(f) => package_text(f),
                    None => t("settings-font-default"),
                },
            ),
            ("settings-font-size", font_size.to_string()),
            ("settings-tab-width", tab_width.to_string()),
            ("settings-insert-spaces", onoff(*insert_spaces)),
            ("settings-word-wrap", onoff(*word_wrap)),
            ("settings-minimap", onoff(*minimap)),
            ("settings-invisibles", onoff(*invisibles)),
            ("settings-indent-guides", onoff(*indent_guides)),
            ("settings-column-guide", onoff(*column_guide)),
            ("settings-guide-column", guide_column.to_string()),
            ("settings-color-swatches", onoff(*color_swatches)),
            (
                "settings-keymode",
                t(if *vim_keys {
                    "settings-keymode-vim"
                } else {
                    "settings-keymode-standard"
                }),
            ),
            ("settings-change-marks", onoff(*change_marks)),
            ("settings-suggest-words", onoff(*suggest_words)),
            ("settings-close-pairs", onoff(*close_pairs)),
            ("settings-mark-word", onoff(*mark_word)),
            ("folder-search-ignored", onoff(*search_ignored)),
            ("settings-show-counts", onoff(*show_counts)),
            (
                "settings-editor-example-recipes",
                onoff(*show_example_recipes),
            ),
            (
                "settings-spelling-language",
                match spelling_language {
                    None => t("settings-spelling-match"),
                    Some(code) => text3_i18n::dictionary_names(std::slice::from_ref(code))
                        .pop()
                        .map(|n| package_text(&n))
                        .unwrap_or_default(),
                },
            ),
            ("settings-tab-scroll-arrows", onoff(*tab_scroll_arrows)),
            ("settings-toolbar-show", onoff(*toolbar_visible)),
            ("settings-toolbar-items", items),
            ("settings-tab-toolbar", toolbar),
            ("settings-icons", icons),
            (
                "settings-keymap-preset",
                t(match keymap.preset {
                    text3_app::keymap::Preset::Default => "settings-keymap-default",
                    text3_app::keymap::Preset::NotepadPlusPlus => "settings-keymap-notepadpp",
                }),
            ),
            ("print-line-numbers", onoff(print.line_numbers)),
            ("print-syntax-colors", onoff(print.syntax_colors)),
            ("print-header-footer", onoff(print.header_footer)),
        ]
    }

    /// Import, chosen in the confirmation: the present settings are saved
    /// first, and without that nothing is changed.
    pub(super) fn finish_import(&mut self) {
        let Some(import) = self.settings_import.take() else {
            return;
        };
        if let Err(why) = self.import_now(&import.new) {
            self.import_failed(why);
        }
    }

    fn import_now(&mut self, new: &Bundle) -> Result<(), String> {
        let now = self.present()?;
        let plan = self.plan(new, &now)?;
        let Some(dir) = self.settings_dir.clone() else {
            return Ok(());
        };
        now.to_zip()
            .map_err(|r| self.refused_reason(&r))
            .and_then(|zip| settings_file::back_up(&dir, &zip).map_err(|e| e.to_string()))
            .map_err(|why| self.t("settings-import-no-backup", &[("reason", why.into())]))?;
        let applied = plan.apply(&dir, &now, &self.settings);
        let mut theme = false;
        if applied.is_ok() {
            let before = std::mem::replace(&mut self.settings, plan.settings);
            theme = self.settings.color_theme != before.color_theme;
            self.use_imported(&before);
        }
        // What could not be put back is in use too.
        self.read_personal_files(&dir, theme);
        match applied {
            Ok(()) => Ok(()),
            Err(ApplyError { reason, left }) if left.is_empty() => Err(reason.to_string()),
            Err(ApplyError { reason, left }) => Err(self.t(
                "settings-import-left",
                &[
                    ("reason", reason.to_string().into()),
                    ("items", left.join(", ").into()),
                ],
            )),
        }
    }

    /// The parts that are not looked up again each frame.
    fn use_imported(&mut self, before: &Settings) {
        if self.settings.editor_font != before.editor_font {
            self.request_editor_font();
        }
        #[cfg(target_os = "macos")]
        if self.settings.keymap != before.keymap
            && let Some(m) = &self.native_menu
        {
            m.apply_keymap(&self.settings.keymap);
            text3_platform::skip_menu_search_for_plain_keys(Default::default());
        }
        let mut done = self.t("settings-imported", &[]);
        if self.settings.locale != before.locale {
            done = format!("{done} {}", self.t("settings-language-note", &[]));
        }
        self.status = Some((done, false));
    }

    fn read_personal_files(&mut self, dir: &Path, theme: bool) {
        self.saved_macros = MacroStore::load(dir);
        self.recipe_list = None;
        self.recipe_listing = None;
        self.read_user_languages(true);
        if theme {
            self.load_chosen_theme();
        }
        // One in use may hold other colours now.
        self.read_themes();
        self.ctx.request_repaint();
    }
}
