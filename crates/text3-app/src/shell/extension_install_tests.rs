//! Tools › Extensions › Install (#943), headless: the dialog and its
//! buttons are found by name.

use super::*;
use crate::menu::MenuAction;
use egui::accesskit::{Action, ActionRequest, Node, NodeId, Role, TreeId, TreeUpdate};
use egui::{Event, Key, Modifiers};
use std::path::Path;
use text3_app::settings::Settings;
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;

struct Harness {
    dir: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    time: f64,
    width: f32,
    height: f32,
}

impl Harness {
    fn new() -> Self {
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
            Settings::default(),
            Some(config),
        );
        s.ctx = ctx.clone();
        Harness {
            dir,
            s,
            ctx,
            time: 0.0,
            width: 800.0,
            height: 600.0,
        }
    }

    fn config(&self) -> std::path::PathBuf {
        self.dir.path().join("config")
    }

    /// A package folder `demo` outside the settings folder.
    fn package(&self, version: &str) -> std::path::PathBuf {
        let d = self.dir.path().join("demo");
        for sub in ["languages", "themes", "recipes"] {
            std::fs::create_dir_all(d.join(sub)).unwrap();
        }
        let put = |name: &str, text: &str| std::fs::write(d.join(name), text).unwrap();
        put(
            "package.toml",
            &format!(
                "format = 1\nname = Demo\nversion = {version}\nauthor = Me\ndescription = Night colours\n"
            ),
        );
        put("languages/z.language", "name = Zed\nextensions = zed\n");
        put("themes/night.theme", "name = Night\ncanvas = #001122\n");
        put(
            "recipes/t.t3recipe.json",
            r#"{"version":1,"name":"Tidy","steps":[{"id":"lines.trim_trailing"}]}"#,
        );
        d
    }

    fn frame(&mut self, events: Vec<Event>) -> TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, self.height),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let s = &mut self.s;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            s.poll_install();
            s.dialogs(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    /// Wait for the background threads.
    fn settle(&mut self) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while matches!(
            self.s.install,
            Some(Install::Preparing(..) | Install::Committing(..))
        ) || self.s.ext.is_loading()
            || self.s.user_langs.is_loading()
        {
            assert!(std::time::Instant::now() < end, "no result");
            std::thread::sleep(std::time::Duration::from_millis(2));
            self.s.poll_install();
            self.s.poll_extensions();
            self.s.poll_user_languages();
        }
    }

    /// Choose `source` and return the tree of the dialog as shown.
    fn choose(&mut self, source: Source) -> TreeUpdate {
        self.s.start_install(source);
        assert!(!self.s.enabled(MenuAction::InstallExtensionFile), "one");
        self.settle();
        self.frame(Vec::new());
        self.frame(Vec::new())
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

    fn click(&mut self, update: &TreeUpdate, name: &str) {
        let target_node = button(update, name);
        self.frame(vec![Event::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node,
            data: None,
        })]);
        self.settle();
    }

    fn status(&self) -> &str {
        self.s.status.as_ref().map_or("", |(line, _)| line)
    }

    fn installed_version(&self) -> Option<String> {
        extensions::version_in(&self.config().join("extensions/demo"))
    }

    fn staging(&self) -> bool {
        self.config().join(extinstall::STAGING).exists()
    }

    /// The copy is removed on a thread of its own.
    fn staging_goes(&self) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while self.staging() {
            assert!(std::time::Instant::now() < end, "the copy stays");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
}

fn node(update: &TreeUpdate, id: NodeId) -> &Node {
    &update.nodes.iter().find(|(n, _)| *n == id).unwrap().1
}

fn button(update: &TreeUpdate, name: &str) -> NodeId {
    update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && n.label() == Some(name))
        .unwrap_or_else(|| panic!("no button {name}"))
        .0
}

/// The dialog's name and description.
fn dialog(update: &TreeUpdate) -> Option<(String, String)> {
    update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(_, n)| {
            (
                n.label().unwrap_or_default().to_owned(),
                n.description().unwrap_or_default().to_owned(),
            )
        })
}

fn shown_hash(dir: &Path) -> String {
    grouped(&extinstall::hash_folder(dir).unwrap())
}

#[test]
fn the_submenu_offers_both_commands() {
    let mut s = Harness::new().s;
    for a in [
        MenuAction::InstallExtensionFolder,
        MenuAction::InstallExtensionFile,
        MenuAction::OpenExtensionsFolder,
    ] {
        assert!(crate::menu::tools_contains(a) && s.enabled(a), "{a:?}");
    }
    s.settings_dir = None;
    assert!(!s.enabled(MenuAction::InstallExtensionFolder));
    assert!(!s.enabled(MenuAction::InstallExtensionFile));
    assert_eq!(
        s.t("extensions-install-folder", &[]),
        "Install Extension from Folder…"
    );
}

#[test]
fn the_dialog_shows_the_hash_and_cancel_is_the_default() {
    let mut h = Harness::new();
    let source = h.package("1");
    let update = h.choose(Source::Folder(source.clone()));
    let (title, body) = dialog(&update).expect("a dialog");
    assert_eq!(title, "Install “Demo”?");
    let hash = shown_hash(&source);
    assert_eq!(hash.len(), 64 + 7);
    for part in [
        "Version 1",
        "Author: Me",
        "Night colours",
        "Languages: 1, themes: 1, recipes: 1",
        "It contains only data. No code is run.",
        "SHA-256",
        &hash,
    ] {
        assert!(body.contains(part), "{part}: {body}");
    }
    assert!(
        update.nodes.iter().any(|(_, n)| n.value() == Some(&hash)),
        "the hash is a line of its own"
    );
    let (install, cancel) = (button(&update, "Install"), button(&update, "Cancel"));
    assert_eq!(update.focus, cancel);
    // Tab reaches both and stays in the dialog.
    let mut reached = Vec::new();
    for _ in 0..4 {
        h.press(Key::Tab);
        reached.push(h.frame(Vec::new()).focus);
    }
    assert!(reached.contains(&install) && reached.contains(&cancel));
    // Return, with the focus back on Cancel, installs nothing.
    let mut h = Harness::new();
    let source = h.package("1");
    h.choose(Source::Folder(source.clone()));
    h.press(Key::Enter);
    assert!(h.s.dialog.is_none() && h.s.install.is_none());
    h.staging_goes();
    assert!(!h.config().join("extensions").exists());
    // So does Escape.
    h.choose(Source::Folder(source));
    h.press(Key::Escape);
    assert!(h.s.dialog.is_none() && h.s.install.is_none());
    h.staging_goes();
    assert!(!h.config().join("extensions").exists());
}

#[test]
fn install_reloads_languages_themes_and_recipes() {
    let mut h = Harness::new();
    h.s.start_user_languages(&h.ctx.clone());
    h.settle();
    // A recipe list made before is made again.
    let _ = h.s.recipe_entries();
    let source = h.package("1");
    let update = h.choose(Source::Folder(source.clone()));
    h.click(&update, "Install");
    assert_eq!(h.status(), "Extension installed: Demo");
    assert_eq!(h.installed_version().as_deref(), Some("1"));
    assert!(!h.staging() && h.s.install.is_none());
    assert!(h.s.languages_by_name().iter().any(|l| l.name() == "Zed"));
    assert_eq!(h.s.ext.themes[0].id, "ext:demo/night");
    assert!(h.s.recipe_list.is_none() && h.s.recipe_listing.is_none());
    assert_eq!(h.s.ext.packages[0].recipes[0].name, "Tidy");

    // The same files again: no dialog.
    let update = h.choose(Source::Folder(source.clone()));
    assert!(dialog(&update).is_none());
    assert_eq!(h.status(), "This extension is already installed.");

    // Another version: both versions and hashes, then Replace.
    let old = shown_hash(&source);
    let source = h.package("2");
    let update = h.choose(Source::Folder(source.clone()));
    let (title, body) = dialog(&update).expect("a dialog");
    assert_eq!(title, "Replace “Demo”?");
    let new = shown_hash(&source);
    let order = [
        "Installed: version 1",
        &old,
        "New: version 2",
        &new,
        "The installed files are removed.",
    ]
    .map(|part| body.find(part).unwrap_or_else(|| panic!("{part}: {body}")));
    assert!(order.is_sorted(), "{body}");
    assert_eq!(update.focus, button(&update, "Cancel"));
    h.click(&update, "Replace");
    assert_eq!(h.installed_version().as_deref(), Some("2"));

    // A broken installed package says so.
    std::fs::write(h.config().join("extensions/demo/package.toml"), "x").unwrap();
    let update = h.choose(Source::Folder(source));
    let (_, body) = dialog(&update).expect("a dialog");
    assert!(
        body.contains("The installed version cannot be read."),
        "{body}"
    );
}

#[test]
fn a_bad_package_is_reported_and_nothing_changes() {
    let mut h = Harness::new();
    let source = h.package("1");
    // What start-up would only skip rejects the whole package.
    let bad = source.join("recipes/bad.t3recipe.json");
    std::fs::write(&bad, "{}").unwrap();
    let update = h.choose(Source::Folder(source.clone()));
    assert!(dialog(&update).is_none());
    let line = h.status().to_owned();
    assert!(line.starts_with("Not installed: "), "{line}");
    assert!(line.contains("bad.t3recipe.json"), "{line}");
    assert!(line.ends_with(". Nothing was changed."), "{line}");
    std::fs::remove_file(bad).unwrap();
    std::fs::write(source.join("themes/x.theme"), "nonsense").unwrap();
    h.choose(Source::Folder(source));
    assert!(h.status().contains("x.theme"), "{}", h.status());
    let zip = h.dir.path().join("broken.zip");
    std::fs::write(&zip, "not a zip file at all, not at all").unwrap();
    h.choose(Source::Archive(zip));
    assert!(
        h.status()
            .contains("the archive is damaged or cannot be read"),
        "{}",
        h.status()
    );
    assert!(!h.config().join("extensions").exists() && !h.staging());
}

#[test]
fn a_small_window_scrolls_the_text_and_keeps_the_buttons() {
    let mut h = Harness::new();
    h.height = 260.0;
    let source = h.package("1");
    h.choose(Source::Folder(source));
    let update = h.frame(Vec::new());
    for name in ["Install", "Cancel"] {
        let bounds = node(&update, button(&update, name)).bounds().unwrap();
        assert!(bounds.y1 <= 260.0, "{name}: {bounds:?}");
    }
}

/// Preparing finished behind another dialog: Cancel still has the focus.
#[test]
fn cancel_has_the_focus_after_another_dialog() {
    let mut h = Harness::new();
    h.s.dialog = Some(Dialog::Error("Something else".to_owned()));
    h.frame(Vec::new());
    h.frame(Vec::new());
    let source = h.package("1");
    h.s.start_install(Source::Folder(source));
    assert_eq!(h.status(), "Checking the extension…");
    h.settle();
    h.press(Key::Escape);
    let update = h.frame(Vec::new());
    assert_eq!(dialog(&update).expect("a dialog").0, "Install “Demo”?");
    assert_eq!(update.focus, button(&update, "Cancel"));
    assert_eq!(h.status(), "");
}

/// A description cannot pass for the dialog's own lines.
#[test]
fn the_package_s_text_is_labelled_and_on_one_line() {
    let mut h = Harness::new();
    let source = h.package("1");
    let pad = "\u{3000}".repeat(30) + &"\u{2800}".repeat(10);
    let fake = format!("Colours.{pad}SHA-256 0a1b2c3d 0a1b2c3d 0a1b2c3d 0a1b2c3d");
    std::fs::write(
        source.join("package.toml"),
        format!(
            "format = 1\nname = De\u{3000}\u{3000}mo\nversion = 1\nauthor = a  b\ndescription = {fake}\n"
        ),
    )
    .unwrap();
    let update = h.choose(Source::Folder(source));
    let (title, body) = dialog(&update).expect("a dialog");
    assert_eq!(title, "Install “De mo”?");
    assert!(body.contains("Author: a b\n"), "{body}");
    let line = body.lines().find(|l| l.contains("Colours.")).unwrap();
    assert!(
        line.starts_with("Description: Colours. SHA-256 0a1b"),
        "{line}"
    );
    assert!(
        line.chars().count() <= "Description: ".len() + 120,
        "{line}"
    );
    assert!(!body.contains(['\u{3000}', '\u{2800}']), "{body}");
    assert!(!body.lines().any(|l| l.starts_with("SHA-256 0a")), "{body}");
}

#[test]
fn a_description_of_the_longest_allowed_length_is_shown_whole() {
    let mut h = Harness::new();
    let source = h.package("1");
    let description = "a".repeat(extensions::MAX_DESCRIPTION);
    std::fs::write(
        source.join("package.toml"),
        format!("format = 1\nname = Demo\nversion = 1\ndescription = {description}\n"),
    )
    .unwrap();
    let update = h.choose(Source::Folder(source));
    let (_, body) = dialog(&update).expect("a dialog");
    assert!(
        body.contains(&format!("Description: {description}\n")),
        "{body}"
    );
}

#[test]
fn a_package_changed_behind_the_dialog_is_said_so() {
    let mut h = Harness::new();
    let source = h.package("1");
    let update = h.choose(Source::Folder(source));
    let other = h.config().join("extensions/demo");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("package.toml"), "format = 1\nname = Other\n").unwrap();
    h.click(&update, "Install");
    assert_eq!(
        h.status(),
        "Not installed: the installed extension changed after the dialog was shown. \
         Nothing was changed."
    );
}

/// An answer that arrives when nothing waits for one takes nothing away.
#[test]
fn an_answer_out_of_turn_keeps_the_install() {
    let mut h = Harness::new();
    let source = h.package("1");
    h.s.start_install(Source::Folder(source.clone()));
    h.s.cancel_install();
    h.s.finish_install();
    assert!(matches!(h.s.install, Some(Install::Preparing(..))));
    h.settle();
    h.frame(Vec::new());
    h.s.finish_install();
    h.s.cancel_install();
    h.s.finish_install();
    assert!(matches!(h.s.install, Some(Install::Committing(..))));
    h.settle();
    assert_eq!(h.status(), "Extension installed: Demo");
}

#[test]
fn installing_runs_off_the_ui_thread() {
    let mut h = Harness::new();
    let source = h.package("1");
    h.choose(Source::Folder(source));
    h.s.dialog = None;
    h.s.finish_install();
    assert!(matches!(h.s.install, Some(Install::Committing(..))));
    assert!(!h.s.enabled(MenuAction::InstallExtensionFile));
    h.settle();
    assert_eq!(h.status(), "Extension installed: Demo");
}

#[test]
fn a_bad_file_name_is_not_called_a_folder_name() {
    let mut h = Harness::new();
    let zip = h.dir.path().join("My Theme.zip");
    // An archive of one stored, empty `package.toml`.
    std::fs::write(&zip, EMPTY_MANIFEST_ZIP).unwrap();
    h.choose(Source::Archive(zip));
    assert!(
        h.status().contains("the file name may only use a-z"),
        "{}",
        h.status()
    );
}

/// APPNOTE.TXT: a local header, a central one and the end record.
const EMPTY_MANIFEST_ZIP: &[u8] = b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x0c\0\0\0package.toml\
PK\x01\x02\x14\x03\x14\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x0c\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0package.toml\
PK\x05\x06\0\0\0\0\x01\0\x01\0\x3a\0\0\0\x2a\0\0\0\0\0";

/// At the smallest window the last line, the hash, is reached with the
/// keyboard alone while the focus stays on Cancel (#1102).
#[test]
fn the_whole_dialog_is_read_with_the_keyboard_in_a_small_window() {
    for keys in [
        vec![Key::End],
        vec![Key::PageDown; 20],
        vec![Key::ArrowDown; 60],
    ] {
        let mut h = Harness::new();
        [h.width, h.height] = text3_app::screenfit::MIN_INNER;
        let source = h.package("1");
        let toml = source.join("package.toml");
        let long = std::fs::read_to_string(&toml)
            .unwrap()
            .replace("Night colours", &"Night colours ".repeat(8));
        std::fs::write(&toml, long).unwrap();
        let update = h.choose(Source::Folder(source.clone()));
        let hash = shown_hash(&source);
        let place = |u: &TreeUpdate| {
            let top = node(u, button(u, "Cancel")).bounds().unwrap().y0;
            let line = u.nodes.iter().find(|(_, n)| n.value() == Some(&hash));
            // Not in the tree or below the buttons' top: out of view.
            line.is_some_and(|(_, n)| n.bounds().unwrap().y1 <= top)
        };
        assert!(!place(&update), "below the fold at first");
        let what = keys[0];
        for key in keys {
            h.press(key);
        }
        let update = h.frame(Vec::new());
        assert!(place(&update), "{what:?}");
        assert_eq!(update.focus, button(&update, "Cancel"), "{what:?}");
        h.press(Key::Home);
        let update = h.frame(Vec::new());
        assert!(!place(&update), "back at the top");
    }
}

/// Install and Replace, in every language, with a long text (#1102).
#[test]
fn buttons_are_whole_in_the_smallest_window() {
    use super::super::dialog_tests::{assert_whole_buttons, locales};
    let mut h = Harness::new();
    let first = h.package("1");
    for replace in [false, true] {
        if replace {
            let update = h.choose(Source::Folder(first.clone()));
            h.click(&update, "Install");
            assert_eq!(h.installed_version().as_deref(), Some("1"));
            h.package("2");
        }
        [h.width, h.height] = text3_app::screenfit::MIN_INNER;
        for locale in locales() {
            h.s.l10n = Localizer::new(&[&locale]).unwrap();
            h.choose(Source::Folder(first.clone()));
            h.frame(Vec::new());
            let update = h.frame(Vec::new());
            let (title, _) = dialog(&update).expect("a dialog");
            assert_whole_buttons(&update, &format!("{locale} {title}"));
            h.press(Key::Escape);
            h.staging_goes();
        }
        h.s.l10n = Localizer::new(&["en-US"]).unwrap();
    }
}

/// The line over the command names: what this build does with the code.
#[cfg(not(feature = "extension-code"))]
fn code_line(_: usize) -> String {
    "This version of Text³ does not run extension code, so its commands are not available.".into()
}

#[cfg(feature = "extension-code")]
fn code_line(commands: usize) -> String {
    let noun = if commands == 1 { "command" } else { "commands" };
    format!(
        "It contains code: {commands} text {noun}. The code gets only the text you \
         run it on and a few facts about it (language, line ending, tab width). It \
         has no access to your files or the network."
    )
}

const WASM: &[u8] = b"\0asm\x01\0\0\0";

/// The harness's package with the commands of `manifest_tail` and a module.
fn code_package(h: &Harness, version: &str, manifest_tail: &str) -> std::path::PathBuf {
    let d = h.package(version);
    let toml = d.join("package.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    std::fs::write(toml, format!("{text}{manifest_tail}")).unwrap();
    std::fs::create_dir_all(d.join("code")).unwrap();
    std::fs::write(d.join("code/commands.wasm"), WASM).unwrap();
    d
}

/// #1209: the names are shown, and that they are not available; never that
/// the package is only data.
#[test]
fn a_package_with_commands_says_their_names_and_that_they_are_not_available() {
    let mut h = Harness::new();
    let tail = "api = 1\ncommand.2 = Sort, Delete all\ncommand.1 = Shout\n";
    let source = code_package(&h, "1", tail);
    let update = h.choose(Source::Folder(source.clone()));
    let (_, body) = dialog(&update).expect("a dialog");
    let names = "Commands: “Shout”, “Sort, Delete all”";
    let line = code_line(2);
    assert!(body.contains(&format!("{line}\n{names}\n")), "{body}");
    assert!(!body.contains("No code is run"), "{body}");
    for line in [line.as_str(), names] {
        assert!(
            update.nodes.iter().any(|(_, n)| n.value() == Some(line)),
            "{line}"
        );
    }
    h.click(&update, "Install");
    assert_eq!(h.status(), "Extension installed: Demo");

    // Replace says the same of the new one.
    let source = code_package(&h, "2", "api = 1\ncommand.3 = Hum\n");
    let update = h.choose(Source::Folder(source));
    let (_, body) = dialog(&update).expect("a dialog");
    assert!(
        body.contains(&format!("{}\nCommands: “Hum”\n", code_line(1))),
        "{body}"
    );
}

#[test]
fn sixteen_long_command_names_wrap_in_the_smallest_window() {
    let mut h = Harness::new();
    [h.width, h.height] = text3_app::screenfit::MIN_INNER;
    let name = "\u{65e5}".repeat(40);
    let tail: String = (1..=16)
        .map(|n| format!("command.{n} = {name}\n"))
        .collect();
    let source = code_package(&h, "1", &format!("api = 1\n{tail}"));
    h.choose(Source::Folder(source));
    let update = h.frame(Vec::new());
    let (_, line) = update
        .nodes
        .iter()
        .find(|(_, n)| n.value().is_some_and(|v| v.starts_with("Commands: ")))
        .expect("the names");
    let bounds = line.bounds().unwrap();
    assert!(bounds.x1 <= f64::from(h.width), "{bounds:?}");
    assert!(bounds.height() > 100.0, "wraps: {bounds:?}");
    assert_eq!(line.value().unwrap().matches(&name).count(), 16);
}

#[test]
fn a_package_whose_code_does_not_fit_is_said_why() {
    let cases: [(&str, &str, &[u8], &str); 5] = [
        (
            "api = 2\ncommand.1 = X\n",
            "code/commands.wasm",
            WASM,
            "package.toml asks for an “api” that this version of Text³ does not have",
        ),
        (
            "api = 1\ncommand.17 = X\n",
            "code/commands.wasm",
            WASM,
            "commands need “api = 1”, keys “command.1” to “command.16” with a name of \
             1 to 40 characters each, without quotation marks, and the file code/commands.wasm",
        ),
        (
            "api = 1\ncommand.1 = X\n",
            "code/commands.wasm",
            b"hello, world",
            "code/commands.wasm is not a WebAssembly module",
        ),
        (
            "api = 1\ncommand.1 = X\n",
            "code/other.wasm",
            WASM,
            "“code/other.wasm” has a path that is not allowed",
        ),
        ("api = 1\ncommand.1 = X\n", "", WASM, ""),
    ];
    let missing = "code/commands.wasm is missing or larger than 4 MB";
    for (tail, file, bytes, reason) in cases {
        let mut h = Harness::new();
        let source = code_package(&h, "1", tail);
        std::fs::remove_file(source.join("code/commands.wasm")).unwrap();
        if !file.is_empty() {
            std::fs::write(source.join(file), bytes).unwrap();
        }
        let reason = if reason.is_empty() { missing } else { reason };
        let update = h.choose(Source::Folder(source));
        assert!(dialog(&update).is_none(), "{tail}");
        assert_eq!(
            h.status(),
            format!("Not installed: {reason}. Nothing was changed."),
            "{tail}"
        );
        assert!(!h.config().join("extensions").exists() && !h.staging());
    }
    // Too large, from the folder.
    let mut h = Harness::new();
    let source = code_package(&h, "1", "api = 1\ncommand.1 = X\n");
    let module = std::fs::File::create(source.join("code/commands.wasm")).unwrap();
    module.set_len(4 * 1024 * 1024 + 1).unwrap();
    h.choose(Source::Folder(source));
    assert_eq!(
        h.status(),
        format!("Not installed: {missing}. Nothing was changed.")
    );
}
