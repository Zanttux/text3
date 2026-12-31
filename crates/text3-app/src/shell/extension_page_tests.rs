//! Settings › Extensions (#945), headless: everything is found by its name.

use super::*;
use crate::menu::MenuAction;
use egui::accesskit::{
    Action as Act, ActionRequest, Node, NodeId, Role, Toggled, TreeId, TreeUpdate,
};
use egui::{Event as Input, Key, Modifiers};
use std::path::{Path, PathBuf};
use text3_app::settings::Settings;
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;

thread_local! {
    static BIN: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

fn fake_trash(p: &Path) -> std::io::Result<()> {
    let bin = BIN.with(|b| b.borrow().clone()).unwrap();
    std::fs::rename(p, bin.join(p.file_name().unwrap()))
}

fn failing_trash(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("the Trash is full"))
}

struct Harness {
    dir: tempfile::TempDir,
    s: Shell,
    frame: eframe::Frame,
    ctx: egui::Context,
    time: f64,
}

/// A package `id` named `name` in `config`: a language, a theme, a recipe.
fn package(config: &Path, id: &str, name: &str) {
    let d = config.join("extensions").join(id);
    for sub in ["languages", "themes", "recipes"] {
        std::fs::create_dir_all(d.join(sub)).unwrap();
    }
    let put = |file: &str, text: &str| std::fs::write(d.join(file), text).unwrap();
    put(
        "package.toml",
        &format!("format = 1\nname = {name}\nversion = 2.5\nauthor = Me\n"),
    );
    put(
        "languages/z.language",
        &format!("name = Lang-{id}\nextensions = x{id}\n"),
    );
    put("themes/night.theme", "name = Night\ncanvas = #001122\n");
    put(
        "recipes/t.t3recipe.json",
        &format!(r#"{{"version":1,"name":"Tidy-{id}","steps":[{{"id":"lines.trim_trailing"}}]}}"#),
    );
}

impl Harness {
    /// Settings › Extensions open, with these packages (id, name).
    fn new(packages: &[(&str, &str)]) -> Self {
        Self::with(packages, Settings::default())
    }

    fn with(packages: &[(&str, &str)], settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        std::fs::create_dir(&config).unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        BIN.with(|b| *b.borrow_mut() = Some(bin));
        for (id, name) in packages {
            package(&config, id, name);
        }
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
        s.trash = fake_trash;
        s.start_user_languages(&ctx);
        let mut h = Harness {
            dir,
            s,
            frame: eframe::Frame::_new_kittest(),
            ctx,
            time: 0.0,
        };
        h.frame(Vec::new());
        h.settle();
        h
    }

    fn open(&mut self) -> TreeUpdate {
        self.s
            .dispatch(MenuAction::ManageExtensions, &self.ctx.clone());
        self.frame(Vec::new());
        self.settle()
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join("config")
    }

    fn frame(&mut self, events: Vec<Input>) -> TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 900.0),
            )),
            time: Some(self.time),
            focused: true,
            events,
            ..Default::default()
        };
        let (s, frame) = (&mut self.s, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn settle(&mut self) -> TreeUpdate {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            self.frame(Vec::new());
            if !self.s.ext.is_loading() && !self.s.user_langs.is_loading() {
                break;
            }
            assert!(std::time::Instant::now() < end, "no result");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        for _ in 0..4 {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn click(&mut self, role: Role, name: &str) -> TreeUpdate {
        let update = self.frame(Vec::new());
        let target_node = find(&update, role, name).0;
        self.frame(vec![Input::AccessKitActionRequest(ActionRequest {
            action: Act::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]);
        self.settle()
    }

    fn key(&mut self, key: Key) -> TreeUpdate {
        self.frame(vec![Input::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle()
    }

    /// Enter on a button that has the keyboard.
    fn enter_on(&mut self, name: &str) -> TreeUpdate {
        let update = self.frame(Vec::new());
        let target_node = find(&update, Role::Button, name).0;
        self.frame(vec![Input::AccessKitActionRequest(ActionRequest {
            action: Act::Focus,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]);
        assert_eq!(focused(&self.frame(Vec::new())), name);
        self.key(Key::Enter)
    }

    fn languages(&self) -> Vec<String> {
        let list = self.s.languages_by_name();
        let names = list.iter().map(|l| l.name().to_owned());
        names.filter(|n| n.starts_with("Lang-")).collect()
    }
}

fn find<'a>(update: &'a TreeUpdate, role: Role, name: &str) -> &'a (NodeId, Node) {
    get(update, role, name).unwrap_or_else(|| panic!("no {role:?} {name}"))
}

fn get<'a>(update: &'a TreeUpdate, role: Role, name: &str) -> Option<&'a (NodeId, Node)> {
    let named = |n: &Node| n.role() == role && n.label() == Some(name);
    update.nodes.iter().find(|(_, n)| named(n))
}

/// The name of what has the keyboard.
fn focused(update: &TreeUpdate) -> &str {
    let node = update.nodes.iter().find(|(id, _)| *id == update.focus);
    node.and_then(|(_, n)| n.label()).unwrap_or_default()
}

fn shows(update: &TreeUpdate, text: &str) -> bool {
    let is = |t: Option<&str>| t.is_some_and(|t| t.contains(text));
    update
        .nodes
        .iter()
        .any(|(_, n)| is(n.label()) || is(n.value()))
}

#[test]
fn the_page_lists_a_package_with_what_it_adds_and_its_hash() {
    let mut h = Harness::new(&[("demo", "Demo")]);
    assert!(h.s.ext.packages[0].hash.is_none(), "not hashed at start");
    let update = h.open();
    let (_, row) = find(&update, Role::CheckBox, "Demo");
    assert_eq!(row.toggled(), Some(Toggled::True));
    let hash = text3_app::extinstall::hash_folder(&h.config().join("extensions/demo")).unwrap();
    assert_eq!(
        row.description().unwrap(),
        format!(
            "Version 2.5 · Author: Me\nLanguages: 1, themes: 1, recipes: 1\nSHA-256 {}",
            grouped(&hash)
        )
    );
    find(&update, Role::CheckBox, "Use extensions");
    find(&update, Role::Button, "Remove “Demo”…");
}

#[test]
fn with_nothing_installed_the_page_says_so() {
    let mut h = Harness::new(&[]);
    let update = h.open();
    assert!(shows(&update, "No extensions installed."));
    assert!(get(&update, Role::CheckBox, "Use extensions").is_none());
    find(&update, Role::Button, "Install Extension from File…");
}

#[test]
fn a_package_turned_off_adds_nothing_and_comes_back() {
    let mut h = Harness::new(&[("aa", "First"), ("bb", "Second")]);
    h.s.settings.color_theme = Some("ext:aa/night".into());
    h.open();
    assert_eq!(h.languages(), ["Lang-aa", "Lang-bb"]);
    let update = h.click(Role::CheckBox, "First");
    let (_, row) = find(&update, Role::CheckBox, "First");
    assert_eq!(row.toggled(), Some(Toggled::False));
    assert!(
        row.description().unwrap().contains("recipes: 1"),
        "still said"
    );
    assert_eq!(h.languages(), ["Lang-bb"]);
    assert_eq!(h.s.ext.themes.len(), 1);
    assert!(h.s.ext.packages[0].recipes.is_empty());
    assert_eq!(h.s.settings.color_theme.as_deref(), Some("ext:aa/night"));
    // Saved, and nothing of it is used before the first frame either.
    let saved = Settings::load(&h.config());
    assert!(saved.extensions_off.has("aa") && !saved.extensions_off.has("bb"));
    h.s.load_chosen_theme();
    assert!(h.s.chosen_palette().is_none(), "the built-in theme");
    h.click(Role::CheckBox, "First");
    assert_eq!(h.languages(), ["Lang-aa", "Lang-bb"]);
    h.s.load_chosen_theme();
    assert!(h.s.chosen_palette().is_some());
}

#[test]
fn the_switch_turns_all_off_and_the_page_still_lists_them() {
    let mut h = Harness::new(&[("aa", "First"), ("bb", "Second")]);
    std::fs::write(h.config().join("extensions/aa/themes/bad.theme"), "?").unwrap();
    h.open();
    assert_eq!(h.s.extension_errors(true, true).len(), 1);
    let update = h.click(Role::CheckBox, "Use extensions");
    assert!(h.languages().is_empty() && h.s.ext.themes.is_empty());
    assert!(h.s.extension_errors(true, true).is_empty());
    assert!(find(&update, Role::CheckBox, "First").1.is_disabled());
    assert!(
        !find(&update, Role::Button, "Remove “First”…")
            .1
            .is_disabled()
    );
    // At the next start the folder is not even listed until the page opens.
    let settings = h.s.settings.clone();
    let mut next = Harness::with(&[("aa", "First")], settings);
    assert!(next.s.ext.packages.is_empty());
    next.s.refresh_extensions();
    assert!(!next.s.ext.is_loading());
    let update = next.open();
    find(&update, Role::CheckBox, "First");
    assert!(next.languages().is_empty());
}

#[test]
fn remove_asks_then_moves_the_folder_to_the_trash_and_the_keyboard_to_the_next_row() {
    let mut h = Harness::new(&[("aa", "First"), ("bb", "Second"), ("cc", "Third")]);
    h.s.settings.extensions_off.ids.insert("bb".into());
    h.open();
    let update = h.enter_on("Remove “Second”…");
    assert!(shows(&update, "Move Second to the "), "it asks");
    assert_eq!(focused(&update), "Cancel");
    assert!(h.config().join("extensions/bb").exists());

    // Escape closes the question only, and Remove has the keyboard again.
    let update = h.key(Key::Escape);
    assert!(h.s.settings_open);
    assert_eq!(focused(&update), "Remove “Second”…");

    h.click(Role::Button, "Remove “Second”…");
    let update = h.click(Role::Button, "Move to Trash");
    assert!(!h.config().join("extensions/bb").exists());
    assert!(h.dir.path().join("bin/bb/package.toml").exists());
    assert!(get(&update, Role::CheckBox, "Second").is_none());
    assert_eq!(focused(&update), "Third");
    assert!(!h.s.settings.extensions_off.has("bb"), "forgotten");
    let status = h.s.status.as_ref().unwrap();
    assert!(status.0.starts_with("Moved Second to the "), "{status:?}");

    // The last row: the one before it; then the first button.
    h.click(Role::Button, "Remove “Third”…");
    let update = h.click(Role::Button, "Move to Trash");
    assert_eq!(focused(&update), "First");
    h.click(Role::Button, "Remove “First”…");
    let update = h.click(Role::Button, "Move to Trash");
    assert_eq!(focused(&update), "Install Extension from Folder…");
    assert!(shows(&update, "No extensions installed."));
}

#[test]
fn a_trash_that_fails_keeps_the_package_and_says_why() {
    let mut h = Harness::new(&[("aa", "First")]);
    h.s.trash = failing_trash;
    h.open();
    h.click(Role::Button, "Remove “First”…");
    let update = h.click(Role::Button, "Move to Trash");
    assert!(shows(&update, "the Trash is full"));
    assert!(h.config().join("extensions/aa").exists());
    assert_eq!(h.languages(), ["Lang-aa"]);
}

#[test]
fn a_folder_that_is_no_package_says_why_and_can_be_removed() {
    let mut h = Harness::new(&[("aa", "First")]);
    for folder in ["broken", "Not An Id"] {
        std::fs::create_dir(h.config().join("extensions").join(folder)).unwrap();
    }
    let update = h.open();
    assert!(get(&update, Role::CheckBox, "broken").is_none());
    let (_, remove) = find(&update, Role::Button, "Remove “broken”…");
    let why = "Not loaded: package.toml is missing or invalid";
    assert_eq!(remove.description(), Some(why));
    assert!(shows(&update, "Not An Id"));
    // Its name is no id: only by hand.
    assert!(get(&update, Role::Button, "Remove “Not An Id”…").is_none());
    h.click(Role::Button, "Remove “broken”…");
    h.click(Role::Button, "Move to Trash");
    assert!(!h.config().join("extensions/broken").exists());
}

#[test]
fn names_are_cleaned_and_twins_told_apart() {
    let mut h = Harness::new(&[("aa", "Same"), ("bb", "Same"), ("cc", "Tr\u{202e}ick")]);
    let update = h.open();
    find(&update, Role::CheckBox, "Same (aa)");
    find(&update, Role::Button, "Remove “Same (bb)”…");
    for (_, n) in &update.nodes {
        for text in [n.label(), n.value(), n.description()]
            .into_iter()
            .flatten()
        {
            assert!(!text.contains('\u{202e}'), "{text:?}");
        }
    }
}

#[test]
fn a_new_install_of_a_package_once_turned_off_is_on() {
    let mut h = Harness::new(&[]);
    h.s.settings.extensions_off.ids.insert("demo".into());
    package(h.dir.path(), "demo", "Demo");
    let source = h.dir.path().join("extensions/demo");
    h.s.start_install(text3_app::extinstall::Source::Folder(source));
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.s.dialog.is_none() {
        assert!(std::time::Instant::now() < end, "no dialog");
        h.frame(Vec::new());
    }
    h.click(Role::Button, "Install");
    while h.s.install.is_some() {
        assert!(std::time::Instant::now() < end, "not installed");
        h.frame(Vec::new());
    }
    h.settle();
    assert_eq!(h.languages(), ["Lang-demo"]);
}

/// A read that started before a switch changed is not used.
#[test]
fn a_read_from_before_the_switch_is_dropped() {
    let mut h = Harness::new(&[("aa", "First")]);
    h.s.settings.extensions_off.all = true;
    h.s.extensions_changed();
    h.settle();
    assert!(h.languages().is_empty());
    h.s.settings.extensions_off.all = false;
    h.s.read_extensions(true);
    h.s.settings.extensions_off.all = true;
    h.s.extensions_changed();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.s.ext.is_loading() {
        assert!(std::time::Instant::now() < end, "no result");
        h.s.poll_extensions();
        assert!(h.s.ext.languages.is_empty(), "an old read was used");
    }
}

#[test]
fn after_remove_the_keyboard_skips_a_row_without_controls() {
    let mut h = Harness::new(&[("aa", "First"), ("bb", "Second")]);
    std::fs::create_dir(h.config().join("extensions/Not An Id")).unwrap();
    h.open();
    h.click(Role::Button, "Remove “Second”…");
    let update = h.click(Role::Button, "Move to Trash");
    assert!(shows(&update, "Not An Id"));
    assert_eq!(focused(&update), "First");
}

#[test]
fn an_install_running_elsewhere_is_explained() {
    let mut h = Harness::new(&[("aa", "First")]);
    h.open();
    let lock = std::fs::File::create(h.config().join("extensions.lock")).unwrap();
    lock.lock().unwrap();
    h.s.remove_extension("aa", "First");
    let Some(Dialog::Error(line)) = &h.s.dialog else {
        panic!("no dialog");
    };
    assert!(
        line.contains(&h.s.t("extension-error-write", &[])),
        "{line}"
    );
    assert!(h.config().join("extensions/aa").exists());
}

#[test]
fn a_package_that_cannot_be_hashed_says_so() {
    let mut h = Harness::new(&[("aa", "First")]);
    // Loaded, but more than an install would take.
    for k in 0..300 {
        std::fs::write(h.config().join(format!("extensions/aa/{k}.txt")), "").unwrap();
    }
    let update = h.open();
    let (_, row) = find(&update, Role::CheckBox, "First");
    let about = row.description().unwrap();
    assert!(
        about.ends_with("SHA-256: the files could not be read"),
        "{about}"
    );
}

/// Headless pictures of the page for the G1 review. Not a check; run alone,
/// as the theme is global: `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin
/// text3 extension_page_pictures -- --ignored`.
#[test]
#[ignore = "writes pictures for review"]
fn extension_page_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let themes = [("light", &theme::LIGHT), ("dark", &theme::DARK)];
    for (name, palette) in themes {
        for (locale, size) in [
            ("en-US", egui::vec2(900.0, 640.0)),
            ("el-GR", egui::vec2(360.0, 240.0)),
        ] {
            let mut h = Harness::new(&[("aa", "Night colours"), ("bb", "Ruby and friends")]);
            std::fs::create_dir(h.config().join("extensions/broken")).unwrap();
            h.s.settings.extensions_off.ids.insert("bb".into());
            h.s.l10n = Localizer::new(&[locale]).unwrap();
            h.open();
            let ctx = egui::Context::default();
            theme::install(&ctx);
            theme::set_override(&ctx, Some(palette));
            ctx.set_pixels_per_point(2.0);
            let mut textures = test_render::Textures::default();
            let mut last = None;
            for i in 0..8 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    time: Some(f64::from(i) * 0.05),
                    ..Default::default()
                };
                let s = &mut h.s;
                let mut out = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    s.settings_window(&ctx);
                });
                textures.apply(&mut out.textures_delta);
                last = Some(out);
            }
            let path = dir.join(format!("extensions-{name}-{locale}.png"));
            test_render::save(&ctx, last.unwrap(), size, palette.canvas, &textures, &path);
            theme::set_override(&ctx, None);
        }
    }
}

/// #1209: the row of a package with commands says their names and that
/// they are not available, also in the description and when it is off.
#[test]
fn a_package_with_commands_says_so_on_the_page() {
    let mut h = Harness::new(&[("demo", "Demo")]);
    let d = h.config().join("extensions/demo");
    std::fs::write(
        d.join("package.toml"),
        "format = 1\r\nname = Demo\r\nversion = 2.5\r\napi = 1\r\ncommand.1 = Shout\r\n",
    )
    .unwrap();
    std::fs::create_dir(d.join("code")).unwrap();
    std::fs::write(d.join("code/commands.wasm"), b"\0asm\x01\0\0\0").unwrap();
    let update = h.open();
    let hash = text3_app::extinstall::hash_folder(&d).unwrap();
    #[cfg(not(feature = "extension-code"))]
    let code = "This version of Text³ does not run extension code, so its commands are \
                not available.";
    #[cfg(feature = "extension-code")]
    let code = "It contains code: 1 text command. The code gets only the text you run it \
                on and a few facts about it (language, line ending, tab width). It has no \
                access to your files or the network.";
    let lines = format!("Languages: 1, themes: 1, recipes: 1\n{code}\nCommands: “Shout”");
    let (_, row) = find(&update, Role::CheckBox, "Demo");
    assert_eq!(
        row.description().unwrap(),
        format!("Version 2.5\n{lines}\nSHA-256 {}", grouped(&hash))
    );
    assert!(shows(&update, "Commands: “Shout”"));
    assert_eq!(h.languages(), ["Lang-demo"], "the data works");
    let update = h.click(Role::CheckBox, "Demo");
    let (_, row) = find(&update, Role::CheckBox, "Demo");
    assert!(row.description().unwrap().contains(&lines), "still said");

    // A module that is gone is said on the row.
    std::fs::remove_file(d.join("code/commands.wasm")).unwrap();
    h.s.extensions_changed();
    let update = h.settle();
    let (_, row) = find(&update, Role::CheckBox, "Demo");
    assert!(
        row.description()
            .unwrap()
            .ends_with("\ncode/commands.wasm is missing or larger than 4 MB"),
        "{:?}",
        row.description()
    );
}
