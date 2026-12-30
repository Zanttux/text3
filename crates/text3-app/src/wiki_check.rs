//! Checks that the user wiki (docs/wiki, #358) matches the application:
//! the shortcut tables on Keyboard-shortcuts.md give every command's real
//! default (and Notepad++ preset) shortcut on the platform the tests run
//! on (CI covers Windows, macOS and Linux), menu and settings paths written
//! in bold (`**Edit › Lines › Duplicate Line**`, `**Settings › Editor ›
//! Tab width**`) exist, links between pages resolve and the previous
//! product name appears nowhere (D32). The theme page is checked in
//! themes.rs.

use super::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

use egui::{Key, KeyboardShortcut};
use text3_app::keymap::{Keymap, Preset};

const EN: &str = include_str!("../../../locales/en-US/main.ftl");

/// Source of the shell: `shell.rs` and every module under `shell/`, so
/// code moved into child modules is still scanned. Test modules
/// (`*_tests.rs`) are left out: an id used only by a test is not used by
/// the app. `shell/` has no subdirectories; a test below keeps it so.
fn shell_source() -> String {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![dir.join("shell.rs")];
    let mut sub: Vec<PathBuf> = std::fs::read_dir(dir.join("shell"))
        .expect("src/shell exists")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter(|p| !p.to_string_lossy().ends_with("_tests.rs"))
        .collect();
    sub.sort();
    files.extend(sub);
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The source scans read `shell/` one level deep; a subdirectory would
/// escape them.
#[test]
fn shell_has_no_subdirectories() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/shell");
    let subs: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect();
    assert!(subs.is_empty(), "scan these too: {subs:?}");
}

fn wiki_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/wiki")
}

/// Every page: (file name, text).
fn pages() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(wiki_dir())
        .expect("docs/wiki exists")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
            (name, text)
        })
        .collect();
    out.sort();
    assert!(out.len() >= 10, "wiki pages found: {}", out.len());
    out
}

fn page(name: &str) -> String {
    pages()
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("docs/wiki/{name} missing"))
        .1
}

/// en-US messages that fit on one line (`id = value`).
fn en() -> BTreeMap<&'static str, &'static str> {
    EN.lines()
        .filter(|l| !l.starts_with(' ') && !l.starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(k, v)| (k.trim(), v.trim()))
        .collect()
}

fn t(id: &str) -> String {
    en().get(id)
        .unwrap_or_else(|| panic!("{id} missing from en-US"))
        .to_string()
}

/// Every label a command shows in a menu (some change with state or
/// platform).
fn labels(a: MenuAction) -> Vec<String> {
    let mut out = vec![t(a.label_id())];
    match a {
        MenuAction::RecordMacro => {
            out.push(t("menu-record-macro"));
            out.push(t("menu-stop-macro"));
        }
        MenuAction::Reveal => {
            for id in [
                "file-reveal-macos",
                "file-reveal-windows",
                "file-reveal-other",
            ] {
                out.push(t(id));
            }
        }
        _ => {}
    }
    out
}

fn action_named(label: &str) -> MenuAction {
    let found: Vec<MenuAction> = MenuAction::ALL
        .into_iter()
        .filter(|a| labels(*a).iter().any(|l| l == label))
        .collect();
    match found.as_slice() {
        [a] => *a,
        [] => panic!("no command is called {label:?}"),
        _ => panic!("{label:?} names several commands: {found:?}"),
    }
}

fn contains(items: &[Item], action: MenuAction) -> bool {
    items.iter().any(|i| match i {
        Item::A(a) => *a == action,
        Item::Sub(_, sub) => contains(sub, action),
        Item::Sep => false,
    })
}

/// How the wiki writes a key: `Ctrl+Shift+S` on Windows and Linux,
/// `Cmd+Shift+S` on macOS (Cmd, Ctrl, Option, Shift, then the key).
fn written(s: &KeyboardShortcut) -> String {
    let m = s.modifiers;
    let mut parts: Vec<&str> = Vec::new();
    if cfg!(target_os = "macos") {
        if m.command || m.mac_cmd {
            parts.push("Cmd");
        }
        if m.ctrl {
            parts.push("Ctrl");
        }
        if m.alt {
            parts.push("Option");
        }
    } else {
        if m.command || m.ctrl {
            parts.push("Ctrl");
        }
        if m.alt {
            parts.push("Alt");
        }
    }
    if m.shift {
        parts.push("Shift");
    }
    let key = match s.logical_key {
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::PageUp => "Page Up",
        Key::PageDown => "Page Down",
        Key::Comma => ",",
        Key::Slash => "/",
        Key::Backslash => "\\",
        Key::Semicolon => ";",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        k => k.name(),
    };
    parts.push(key);
    parts.join("+")
}

/// The column of a shortcut table for the platform the tests run on.
const COLUMN: usize = if cfg!(target_os = "macos") { 2 } else { 1 };

/// A "Windows and Linux" cell for the platform the tests run on: a cell
/// may give the two apart, as "Ctrl+T (Windows), Ctrl+P (Linux)"; a
/// platform it does not name has no shortcut ("—").
fn platform_cell(cell: &str) -> String {
    if !cell.contains("(Windows)") && !cell.contains("(Linux)") {
        return cell.to_owned();
    }
    let this = if cfg!(windows) {
        "(Windows)"
    } else {
        "(Linux)"
    };
    cell.split(", ")
        .find_map(|part| part.strip_suffix(this).map(|k| k.trim().to_owned()))
        .unwrap_or_else(|| "—".to_owned())
}

/// Table rows (command, Windows and Linux, macOS) with the heading above
/// them, from `text`.
fn rows(text: &str) -> Vec<(String, [String; 3])> {
    let mut heading = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("### ").or(line.strip_prefix("## ")) {
            heading = h.trim().to_owned();
            continue;
        }
        if !line.starts_with("| ") || line.starts_with("| Command |") {
            continue;
        }
        let cells: Vec<String> = line
            .trim()
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim().replace('`', ""))
            .collect();
        assert_eq!(cells.len(), 3, "row with three cells: {line}");
        out.push((
            heading.clone(),
            [cells[0].clone(), cells[1].clone(), cells[2].clone()],
        ));
    }
    out
}

/// #536 review: a cell may give Windows and Linux apart.
#[test]
fn platform_cells_pick_this_platform() {
    assert_eq!(platform_cell("Ctrl+,"), "Ctrl+,");
    let both = platform_cell("Ctrl+T (Windows), Ctrl+P (Linux)");
    let only = platform_cell("Ctrl+P (Windows)");
    if cfg!(windows) {
        assert_eq!((both.as_str(), only.as_str()), ("Ctrl+T", "Ctrl+P"));
    } else {
        assert_eq!((both.as_str(), only.as_str()), ("Ctrl+P", "—"));
    }
}

#[test]
fn wiki_shortcut_tables_match_the_keymap() {
    let text = page("Keyboard-shortcuts.md");
    let (default_part, npp_part) = text
        .split_once("## Notepad++ preset")
        .expect("a Notepad++ preset section");
    let menus: Vec<(String, Vec<Item>)> = top_level()
        .into_iter()
        .map(|(id, items)| (t(id), items))
        .collect();

    // Default set: one table per menu, every command with a shortcut.
    let keymap = Keymap::default();
    let mut listed = Vec::new();
    for (menu, cells) in rows(default_part) {
        let a = action_named(&cells[0]);
        let cell = if COLUMN == 1 {
            platform_cell(&cells[1])
        } else {
            cells[COLUMN].clone()
        };
        // Print… exists only where Text³ prints (#468): on Linux without
        // GTK 3 (#538) it is not shown and Go to Anything keeps Ctrl+P, as
        // the page says above its table.
        if !prints() && matches!(a, MenuAction::Print | MenuAction::GotoAnything) {
            let want = (a == MenuAction::GotoAnything).then(|| "Ctrl+P".to_owned());
            assert_eq!(a.shortcut(&keymap).map(|s| written(&s)), want);
            listed.push(a);
            continue;
        }
        let items = &menus
            .iter()
            .find(|(t, _)| *t == menu)
            .unwrap_or_else(|| panic!("heading {menu:?} is not a menu"))
            .1;
        assert!(contains(items, a), "{} is not in the {menu} menu", cells[0]);
        let real = a.shortcut(&keymap).map(|s| written(&s));
        // "—": the command has no key on this platform (F1 on macOS).
        assert_eq!(
            Some(cell.as_str()).filter(|c| *c != "—"),
            real.as_deref(),
            "default shortcut of {}",
            cells[0]
        );
        listed.push(a);
    }
    for a in MenuAction::ALL {
        if a.shortcut(&keymap).is_some() {
            assert!(
                listed.contains(&a),
                "{a:?} has a shortcut but is not on the wiki"
            );
        }
    }

    // Notepad++ preset: exactly the commands it changes.
    let npp = Keymap {
        preset: Preset::NotepadPlusPlus,
        ..Keymap::default()
    };
    let mut changed = Vec::new();
    for (_, cells) in rows(npp_part) {
        let a = action_named(&cells[0]);
        let real = a
            .shortcut(&npp)
            .map(|s| written(&s))
            .unwrap_or_else(|| "—".to_owned());
        assert_eq!(
            if COLUMN == 1 {
                platform_cell(&cells[1])
            } else {
                cells[COLUMN].clone()
            },
            real,
            "Notepad++ preset shortcut of {}",
            cells[0]
        );
        changed.push(a.command_id());
    }
    let mut expected: Vec<&str> = Preset::NotepadPlusPlus
        .overrides()
        .iter()
        .map(|(id, _)| *id)
        .collect();
    expected.sort_unstable();
    changed.sort_unstable();
    assert_eq!(changed, expected, "commands in the Notepad++ preset table");
}

/// Bold `A › B › C` paths on any page.
fn bold_paths(text: &str) -> Vec<Vec<String>> {
    text.split("**")
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains(" › "))
        .map(|s| s.split(" › ").map(str::to_owned).collect())
        .collect()
}

/// Paths are checked against the regular build's menus: the wiki also
/// names items a store build hides (File › Check for Updates…) and says
/// so where it does (#689).
#[test]
fn wiki_menu_and_settings_paths_exist() {
    let menus: Vec<(String, Vec<Item>)> = top_level_for(false)
        .into_iter()
        .map(|(id, items)| (t(id), items))
        .collect();
    let sections = [
        "settings-tab-general",
        "settings-tab-editor",
        "menu-view",
        "settings-tab-appearance",
        "settings-tab-toolbar",
        "settings-shortcuts",
        "menu-extensions",
    ]
    .map(t);
    // A setting's label: a `settings-…` message the Settings code uses.
    let shell = shell_source();
    let setting_labels: Vec<&str> = en()
        .into_iter()
        .filter(|(id, _)| id.starts_with("settings-") && shell.contains(&format!("\"{id}\"")))
        .map(|(_, v)| v)
        .collect();
    let app_menu = ["app-about", "app-settings", "app-check-updates", "app-quit"].map(t);
    let mut checked = 0;
    for (name, text) in pages() {
        for path in bold_paths(&text) {
            let shown = path.join(" › ");
            let first = path[0].as_str();
            if first == t("settings-title") {
                assert!(path.len() <= 3, "{name}: {shown}");
                assert!(
                    path.len() > 1 && sections.contains(&path[1]),
                    "{name}: {shown}: no such Settings section"
                );
                if let Some(label) = path.get(2) {
                    assert!(
                        setting_labels.contains(&label.as_str()),
                        "{name}: {shown}: no such setting"
                    );
                }
            } else if first == "Text³" {
                assert!(
                    path.len() == 2 && app_menu.contains(&path[1]),
                    "{name}: {shown}: not in the macOS app menu"
                );
            } else {
                let (_, mut items) = menus
                    .iter()
                    .find(|(t, _)| t == first)
                    .unwrap_or_else(|| panic!("{name}: {shown}: no such menu"))
                    .clone();
                for (i, seg) in path.iter().enumerate().skip(1) {
                    let last = i == path.len() - 1;
                    let sub = items.iter().find_map(|it| match it {
                        Item::Sub(title, sub) if t(title) == *seg => Some(sub.to_vec()),
                        _ => None,
                    });
                    if let Some(sub) = sub {
                        items = sub;
                        continue;
                    }
                    let found = items
                        .iter()
                        .any(|it| matches!(it, Item::A(a) if labels(*a).contains(seg)));
                    assert!(found && last, "{name}: {shown}: {seg:?} not found there");
                }
            }
            checked += 1;
        }
    }
    assert!(checked >= 20, "bold paths checked: {checked}");
}

#[test]
fn wiki_links_resolve_and_every_page_is_in_the_sidebar() {
    let all = pages();
    let names: Vec<String> = all
        .iter()
        .map(|(n, _)| n.trim_end_matches(".md").to_owned())
        .collect();
    let sidebar = page("_Sidebar.md");
    for (name, text) in &all {
        for link in text.split("[[").skip(1) {
            let inner = link.split_once("]]").map(|(l, _)| l).unwrap_or_else(|| {
                panic!("{name}: unclosed [[ link");
            });
            let target = inner.rsplit('|').next().unwrap().trim().replace(' ', "-");
            assert!(
                names.contains(&target),
                "{name}: link to missing page {target}"
            );
        }
        let page_name = name.trim_end_matches(".md");
        if !page_name.starts_with('_') && page_name != "Home" {
            assert!(
                sidebar.contains(&format!("|{page_name}]]")),
                "_Sidebar.md does not link {page_name}"
            );
        }
    }
}

/// D32: the previous product name is never shown to readers.
#[test]
fn wiki_never_names_the_previous_product() {
    let old = ["san", "ain"].concat();
    for (name, text) in pages() {
        assert!(!text.to_lowercase().contains(&old), "{name}");
    }
    for e in std::fs::read_dir(wiki_dir().join("examples")).unwrap() {
        let p = e.unwrap().path();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(!text.to_lowercase().contains(&old), "{}", p.display());
    }
}

/// The table of step ids on Recipes.md is what someone writing a recipe
/// reads: it lists every step the app runs, in the same order.
#[test]
fn wiki_lists_every_recipe_step() {
    let page = include_str!("../../../docs/wiki/Recipes.md");
    let (_, table) = page.split_once("## Step ids").expect("the section exists");
    let listed: Vec<&str> = table
        .lines()
        .take_while(|l| !l.starts_with("## "))
        .filter_map(|l| l.strip_prefix("| `")?.split('`').next())
        .collect();
    assert_eq!(listed, text3_tools::recipe::STEP_IDS);
}
