//! Export Settings… and Import Settings… (#1139).

use super::*;
use egui::accesskit::{Role, TreeUpdate};
use egui::{Event, Key, Modifiers};
use text3_app::settings_file::Bundle;

struct H {
    dir: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    time: f64,
    size: [f32; 2],
}

impl H {
    fn new(settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        std::fs::create_dir(&config).unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            Some(config),
        );
        s.ctx = ctx.clone();
        Self {
            dir,
            s,
            ctx,
            time: 0.0,
            size: [800.0, 700.0],
        }
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.dir.path().join("config").join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn files(&self) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(self.dir.path().join("config"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        out.sort();
        out
    }

    fn frame(&mut self, events: Vec<Event>) -> TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                self.size.into(),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let s = &mut self.s;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            s.dialogs(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn press(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(Vec::new());
    }

    /// The dialog's text for the file `path`.
    fn import(&mut self, path: &Path) -> (TreeUpdate, String) {
        self.s.import_settings_from(path);
        assert!(
            matches!(self.s.dialog, Some(Dialog::ImportSettings)),
            "{:?}",
            self.s.status
        );
        self.frame(Vec::new());
        let update = self.frame(Vec::new());
        let text = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Dialog)
            .and_then(|(_, n)| n.description())
            .unwrap()
            .to_owned();
        (update, text)
    }

    fn status(&self) -> &str {
        self.s.status.as_ref().map_or("", |(m, _)| m)
    }
}

/// Every setting is something else than the default.
fn all_changed() -> Settings {
    let text = "text3-settings 1\nfont_size=16.5\ntab_width=2\ninsert_spaces=true\n\
        theme=light\nrestore_session=false\nhot_exit=false\nlocale=fi-FI\nkeymap=notepad++\n\
        key.file.save=Mod+Alt+S\nupdate_channel=nightly\nlocal_history=false\nword_wrap=false\n\
        minimap=true\ninvisible_characters=true\nindent_guides=false\ncolor_swatches=false\ncolumn_guide=true\nguide_column=100\n\
        key_mode=vim\nchange_marks=false\nsuggest_words=false\nclose_pairs=false\n\
        search_ignored=true\nauto_save=true\nmark_selected_word=false\neditor_font=Menlo\n\
        show_counts=false\nshow_example_recipes=false\ntab_scroll_arrows=true\n\
        spelling_language=en_GB\ntoolbar_visible=true\ntoolbar_items=file.save,|\n\
        toolbar_display=text\ntoolbar_large=true\ntoolbar_icon=file.save:file.open\n\
        print_line_numbers=false\nprint_syntax_colors=false\nprint_header_footer=false\n";
    Settings::decode(text).unwrap()
}

/// No setting changes without being told: each line of the settings file
/// that differs has a line in the list.
#[test]
fn every_setting_that_travels_is_told() {
    let h = H::new(Settings::default());
    let base = Settings::default();
    let all = all_changed();
    let old = h.s.setting_values(&base);
    let new = h.s.setting_values(&all);
    for ((name, old), (_, new)) in old.iter().zip(&new) {
        assert_ne!(old, new, "{name} is not changed in this test");
        assert_ne!(h.s.t(name, &[]), *name, "a name in words");
    }
    // One setting at a time.
    let default = base.encode();
    let mut seen = 0;
    for line in all.encode().lines().filter(|l| !default.contains(l)) {
        // The older form of `update_channel`, and shortcuts.
        if line.starts_with("check_updates=") || line.starts_with("key.") {
            continue;
        }
        let one = Settings::decode(&format!("text3-settings 1\n{line}\n")).unwrap();
        let told = h.s.changed_settings(&one);
        assert_eq!(told.len(), 1, "{line}: {told:?}");
        seen += 1;
    }
    // Display, size and icons of the toolbar share two names.
    assert!(seen >= new.len(), "{seen}");
}

#[test]
fn an_import_asks_saves_the_present_and_uses_the_new() {
    let from = H::new(Settings {
        tab_width: 7,
        update_channel: UpdateChannel::Stable,
        color_theme: Some("user:dune".into()),
        locale: Some("fi-FI".into()),
        project_folder: Some("/secret".into()),
        ..Settings::default()
    });
    from.write("themes/dune.theme", "name = Dune\ncanvas = #102030\n");
    from.write("recipes/r.t3recipe.json", "{}");
    from.write("macros", "text3-macros 1\nmacro Hello\ninsert hi\nend\n");
    let file = from.dir.path().join("text3-settings.zip");
    let mut from = from;
    from.s.export_settings_to(&file);
    assert_eq!(
        from.status(),
        "Settings exported. Macros include the text typed while recording them."
    );

    let mut h = H::new(Settings::default());
    h.write("recipes/r.t3recipe.json", "{ }");
    let (update, text) = h.import(&file);
    for part in [
        "Settings that change: 4",
        "Check for updates: Off → Stable releases",
        "Tab width: 4 → 7",
        "Theme: Match system → dune",
        "Themes: 1 added, 0 replaced",
        "Recipes: 0 added, 1 replaced",
        "Macros: 1 added, 0 replaced",
        "Nothing is deleted. It contains only data. No code is run.",
        "settings-before-import.zip",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!text.contains("secret"));
    // Cancel is the default, and Escape: nothing has changed.
    let focused = update.nodes.iter().find(|(id, _)| *id == update.focus);
    assert_eq!(focused.unwrap().1.label(), Some("Cancel"));
    for key in [Key::Enter, Key::Escape] {
        h.press(key);
        assert!(h.s.dialog.is_none() && h.s.settings_import.is_none());
        assert_eq!(h.files(), ["recipes"]);
        assert_eq!(h.s.settings, Settings::default());
        h.import(&file);
    }
    h.s.dialog = None;
    h.s.finish_import();
    assert_eq!(
        h.status(),
        "Settings imported. Language changes apply after restarting Text³."
    );
    assert_eq!(h.s.settings.tab_width, 7);
    assert!(h.s.settings.project_folder.is_none());
    assert_eq!(h.s.saved_macros.len(), 1);
    assert!(h.s.chosen_palette().is_some(), "the theme is in use");
    assert_eq!(
        h.files(),
        [
            "macros",
            "recipes",
            "settings",
            "settings-before-import.zip",
            "themes"
        ]
    );
    // The same once more changes nothing and asks nothing.
    h.s.import_settings_from(&file);
    assert!(h.s.dialog.is_none());
    assert_eq!(h.status(), "These settings are already in use.");
    // The backup leads back; what was added stays.
    let backup = h.dir.path().join("config/settings-before-import.zip");
    h.import(&backup);
    h.s.dialog = None;
    h.s.finish_import();
    assert_eq!(h.s.settings, Settings::default());
    assert_eq!(h.s.saved_macros.len(), 1);
}

#[test]
fn a_bad_file_or_a_backup_that_fails_changes_nothing() {
    let mut h = H::new(Settings::default());
    let file = h.dir.path().join("x.zip");
    std::fs::write(&file, "no").unwrap();
    h.s.import_settings_from(&file);
    assert_eq!(
        h.status(),
        "Settings not imported: the file is damaged or is not an exported settings file"
    );
    assert!(h.s.dialog.is_none() && h.files().is_empty());
    let mut new = Bundle::collect(h.dir.path(), &Settings::default()).unwrap();
    new.settings.tab_width = 9;
    std::fs::write(&file, new.to_zip().unwrap()).unwrap();
    h.import(&file);
    // Nothing can be written in the settings folder: no backup.
    let config = h.dir.path().join("config");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |m| std::fs::set_permissions(&config, PermissionsExt::from_mode(m)).unwrap();
        mode(0o555);
        h.s.dialog = None;
        h.s.finish_import();
        mode(0o755);
        let why = "Settings not imported: the present settings could not be saved first: ";
        assert!(h.status().starts_with(why), "{}", h.status());
        assert!(h.files().is_empty());
        h.import(&file);
    }
    // The settings folder became a file.
    std::fs::remove_dir(&config).unwrap();
    std::fs::write(&config, "").unwrap();
    h.s.dialog = None;
    h.s.finish_import();
    assert!(h.status().starts_with("Settings not imported: "));
    assert_eq!(h.s.settings.tab_width, 4);
}

/// Many changes: ten named, the rest counted, and whole buttons in the
/// smallest window in every language.
#[test]
fn many_changes_fit() {
    use super::dialog_tests::{assert_whole_buttons, locales};
    let mut h = H::new(Settings::default());
    let mut from = H::new(all_changed());
    let file = from.dir.path().join("s.zip");
    from.s.export_settings_to(&file);
    assert_eq!(from.status(), "Settings exported.");
    let (_, text) = h.import(&file);
    assert_eq!(text.matches('→').count(), 10, "{text}");
    assert!(text.contains("Check for updates: Off → Nightly builds"));
    assert!(text.contains("Shortcuts that change: 1"));
    let more = h.s.setting_values(&Settings::default()).len() - 10;
    assert!(text.contains(&format!("and {more} more")), "{text}");
    h.size = text3_app::screenfit::MIN_INNER;
    for locale in locales() {
        h.s.l10n = Localizer::new(&[&locale]).unwrap();
        h.s.dialog = None;
        let (update, _) = h.import(&file);
        assert_whole_buttons(&update, &locale);
    }
}
