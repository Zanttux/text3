//! The toolbar (#548), headless through the whole window and its
//! accessibility tree: hidden by default at no cost, the row, its buttons,
//! More, the keyboard and pointer focus, and Settings › Toolbar.

use eframe::egui::{self, Event, Key, Modifiers};
use egui::accesskit::{Node, Role, Toggled, TreeUpdate};
use text3_app::settings::Settings;
use text3_app::workspace::Workspace;
use text3_i18n::Localizer;

use super::{SettingsTab, Shell};
use crate::focus::Region;
use crate::menu::MenuAction;

struct H {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    t: f64,
    width: f32,
    dir: tempfile::TempDir,
    shapes: Vec<egui::epaint::ClippedShape>,
}

impl H {
    fn new(settings: Settings, width: f32) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            Some(dir.path().to_path_buf()),
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::install(&ctx);
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            t: 0.0,
            width,
            dir,
            shapes: Vec::new(),
        };
        for _ in 0..3 {
            h.frame(Vec::new());
        }
        h
    }

    fn shown() -> Self {
        Self::new(
            Settings {
                toolbar_visible: true,
                ..Settings::default()
            },
            1000.0,
        )
    }

    fn frame(&mut self, events: Vec<Event>) -> TreeUpdate {
        self.t += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, 600.0),
            )),
            time: Some(self.t),
            events,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| {
            eframe::App::ui(shell, ui, frame);
        });
        self.shapes = std::mem::take(&mut out.shapes);
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn key(&mut self, key: Key, modifiers: Modifiers) -> TreeUpdate {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.frame(Vec::new())
    }

    fn click(&mut self, at: egui::Pos2, button: egui::PointerButton) -> TreeUpdate {
        self.frame(vec![Event::PointerMoved(at)]);
        let press = |pressed| Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![press(true)]);
        self.frame(vec![press(false)]);
        self.frame(Vec::new());
        self.frame(Vec::new())
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(|m| m.focused())
    }

    fn editor_id(&self) -> egui::Id {
        let id = self.shell.ws.active().id;
        self.shell.views.get(&id).and_then(|v| v.widget_id).unwrap()
    }
}

fn node<'a>(u: &'a TreeUpdate, role: Role, name: &str) -> Option<&'a Node> {
    u.nodes
        .iter()
        .find(|(_, n)| n.role() == role && n.label() == Some(name))
        .map(|(_, n)| n)
}

fn center(n: &Node) -> egui::Pos2 {
    let b = n.bounds().unwrap();
    egui::pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)
}

/// The toolbar's buttons, left to right, by name.
fn buttons(u: &TreeUpdate) -> Vec<String> {
    let bar = u
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Toolbar)
        .map(|(_, n)| n.clone())
        .expect("the toolbar");
    let b = bar.bounds().unwrap();
    let mut out: Vec<(f64, String)> = u
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Button)
        .filter_map(|(_, n)| {
            let (r, name) = (n.bounds()?, n.label()?);
            (r.y0 >= b.y0 && r.y1 <= b.y1 && r.x0 >= b.x0).then(|| (r.x0, name.to_owned()))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|(_, n)| n).collect()
}

/// Hidden by default (G2): no row, no region, and nothing about the
/// toolbar is worked out, frame after frame.
#[test]
fn hidden_by_default_costs_nothing() {
    assert!(!Settings::default().toolbar_visible);
    let mut h = H::new(Settings::default(), 1000.0);
    let u = h.frame(Vec::new());
    assert!(u.nodes.iter().all(|(_, n)| n.role() != Role::Toolbar));
    assert!(h.shell.toolbar_slots.is_none(), "items never resolved");
    assert!(!h.shell.focus.last.layout.toolbar);
    assert!(h.shell.focus.last.toolbar.is_empty());
    assert!(!h.shell.item_state(MenuAction::Toolbar).checked);
}

/// View › Toolbar shows the row with the default set; the choice is
/// saved; distraction-free mode and an empty list hide it.
#[test]
fn view_toolbar_shows_the_default_set() {
    let mut h = H::new(Settings::default(), 1000.0);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::Toolbar, &ctx);
    assert!(h.shell.item_state(MenuAction::Toolbar).checked);
    let saved = Settings::load(h.dir.path());
    assert!(saved.toolbar_visible, "remembered");
    assert_eq!(saved.toolbar_items, None, "the default set");
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let bar = node(&u, Role::Toolbar, "Toolbar").expect("a toolbar named Toolbar");
    let b = bar.bounds().unwrap();
    // 30 px: the row (24 px targets) with the bar's margins.
    assert_eq!(b.y1 - b.y0, 24.0, "{b:?}");
    // Print where this build prints (macOS, Windows; #468).
    let mut expected = vec!["New Tab", "Open", "Save"];
    if crate::menu::prints() {
        expected.push("Print");
    }
    expected.extend([
        "Undo",
        "Redo",
        "Find",
        "Replace",
        "Word Wrap",
        "Markdown Source and Preview",
    ]);
    assert_eq!(buttons(&u), expected);
    // Above the tabs.
    let tab_top = u
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Tab)
        .filter_map(|(_, n)| n.bounds())
        .map(|r| r.y0)
        .fold(f64::MAX, f64::min);
    assert!(b.y1 <= tab_top, "{b:?} above the tabs at {tab_top}");
    // State: Word Wrap is pressed, Undo has nothing to undo, the
    // Markdown modes are off in a plain tab; shortcuts are given.
    let wrap = node(&u, Role::Button, "Word Wrap").unwrap();
    assert_eq!(wrap.toggled(), Some(Toggled::True));
    assert!(node(&u, Role::Button, "Undo").unwrap().is_disabled());
    assert!(
        node(&u, Role::Button, "Markdown Source and Preview")
            .unwrap()
            .is_disabled()
    );
    let save = node(&u, Role::Button, "Save").unwrap();
    let keys = ctx.format_shortcut(&MenuAction::Save.shortcut(&h.shell.settings.keymap).unwrap());
    assert_eq!(save.keyboard_shortcut(), Some(keys.as_str()));
    assert!(h.shell.focus.last.layout.toolbar);

    h.shell.dispatch(MenuAction::DistractionFree, &ctx);
    let u = h.frame(Vec::new());
    assert!(
        node(&u, Role::Toolbar, "Toolbar").is_none(),
        "distraction-free"
    );
    h.shell.dispatch(MenuAction::DistractionFree, &ctx);
    h.shell.settings.toolbar_items = Some(vec!["|".into(), "future.cmd".into()]);
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    assert!(
        node(&u, Role::Toolbar, "Toolbar").is_none(),
        "nothing to show"
    );
    h.shell.dispatch(MenuAction::Toolbar, &ctx);
    assert!(!Settings::load(h.dir.path()).toolbar_visible);
}

/// Too narrow: the end goes into More (⋯), one row, never two.
#[test]
fn narrow_window_moves_the_end_into_more() {
    let mut h = H::new(
        Settings {
            toolbar_visible: true,
            ..Settings::default()
        },
        200.0,
    );
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let shown = buttons(&u);
    assert_eq!(
        shown.last().map(String::as_str),
        Some("More toolbar commands")
    );
    assert!(shown.len() < 10, "{shown:?}");
    assert_eq!(shown[0], "New Tab");
    let more = node(&u, Role::Button, "More toolbar commands").unwrap();
    assert_eq!(more.is_expanded(), Some(false));
    let bar = node(&u, Role::Toolbar, "Toolbar")
        .unwrap()
        .bounds()
        .unwrap();
    assert_eq!(bar.y1 - bar.y0, 24.0, "one row");
    // Open it: the commands that did not fit, as menu items.
    let u = h.click(center(more), egui::PointerButton::Primary);
    assert_eq!(
        node(&u, Role::Button, "More toolbar commands")
            .unwrap()
            .is_expanded(),
        Some(true)
    );
    let item = u
        .nodes
        .iter()
        .find(|(_, n)| {
            matches!(
                n.role(),
                Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
            ) && n
                .label()
                .is_some_and(|l| l.ends_with("Markdown Source and Preview"))
        })
        .map(|(_, n)| n.clone());
    assert!(item.is_some(), "the last command is in the menu");
}

/// A pointer click runs the command and leaves the keyboard focus in the
/// editor, so typing goes on.
#[test]
fn a_click_runs_the_command_and_keeps_the_editor_focus() {
    let mut h = H::shown();
    h.shell
        .editor_mut()
        .execute(text3_app::Command::Insert("hello".into()));
    h.shell.focus_active();
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let editor = h.editor_id();
    assert_eq!(h.focused(), Some(editor));
    let undo = node(&u, Role::Button, "Undo").unwrap();
    assert!(!undo.is_disabled());
    h.click(center(undo), egui::PointerButton::Primary);
    assert_eq!(h.shell.editor().document().rope().to_string(), "");
    assert_eq!(h.focused(), Some(editor), "the editor keeps the focus");
    // Typing goes on in the document.
    h.frame(vec![Event::Text("x".into())]);
    h.frame(Vec::new());
    assert_eq!(h.shell.editor().document().rope().to_string(), "x");
    // A toggle that does not move the focus itself: the same.
    let u = h.frame(Vec::new());
    let wrap = node(&u, Role::Button, "Word Wrap").unwrap().clone();
    assert!(h.shell.settings.word_wrap);
    let u = h.click(center(&wrap), egui::PointerButton::Primary);
    assert!(!h.shell.settings.word_wrap);
    assert_eq!(
        node(&u, Role::Button, "Word Wrap").unwrap().toggled(),
        Some(Toggled::False)
    );
    assert_eq!(h.focused(), Some(editor));
}

/// F6 reaches the toolbar (first region); Left/Right/Home/End move
/// between its buttons, which are one Tab stop; Esc goes back to the
/// editor.
#[test]
fn keyboard_reaches_and_moves_in_the_toolbar() {
    let mut h = H::shown();
    h.shell.focus_active();
    h.frame(Vec::new());
    h.frame(Vec::new());
    assert_eq!(h.shell.focus.order()[0], Region::Toolbar);
    let stops = h.shell.focus.last.toolbar.clone();
    assert_eq!(stops.len(), 9 + usize::from(crate::menu::prints()));
    // F6 from the editor: the status bar, then round to the toolbar.
    let mut reached = false;
    for _ in 0..h.shell.focus.order().len() {
        h.key(Key::F6, Modifiers::NONE);
        if h.focused() == Some(stops[0]) {
            reached = true;
            break;
        }
    }
    assert!(reached, "F6 reaches the toolbar's first button");
    let u = h.key(Key::ArrowRight, Modifiers::NONE);
    assert_eq!(h.focused(), Some(stops[1]));
    let focused = u
        .nodes
        .iter()
        .find(|(id, _)| *id == stops[1].accesskit_id())
        .map(|(_, n)| n.label().unwrap_or_default().to_owned());
    assert_eq!(focused.as_deref(), Some("Open"));
    h.key(Key::End, Modifiers::NONE);
    assert_eq!(h.focused(), stops.last().copied());
    h.key(Key::Home, Modifiers::NONE);
    assert_eq!(h.focused(), Some(stops[0]));
    h.key(Key::ArrowLeft, Modifiers::NONE);
    assert_eq!(h.focused(), stops.last().copied(), "wraps around");
    // Tab leaves the row for the next region (one Tab stop).
    h.key(Key::Tab, Modifiers::NONE);
    let f = h.focused().unwrap();
    assert!(!stops.contains(&f), "Tab left the toolbar");
    // Back with Shift+Tab: the button last moved to.
    h.key(Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.focused(), stops.last().copied());
    h.key(Key::Escape, Modifiers::NONE);
    h.frame(Vec::new());
    assert_eq!(h.focused(), Some(h.editor_id()), "Esc: back to the editor");
}

/// The context menu: Customize Toolbar… opens Settings › Toolbar, Remove
/// from Toolbar removes the button, Hide Toolbar hides the row.
#[test]
fn context_menu_customizes_removes_and_hides() {
    let mut h = H::shown();
    let u = h.frame(Vec::new());
    let redo = node(&u, Role::Button, "Redo").unwrap().clone();
    let u = h.click(center(&redo), egui::PointerButton::Secondary);
    let remove = node(&u, Role::Button, "Remove from Toolbar").expect("on a button");
    let u = h.click(center(remove), egui::PointerButton::Primary);
    assert!(node(&u, Role::Button, "Redo").is_none());
    let items = h.shell.settings.toolbar_items.clone().unwrap();
    assert!(!items.contains(&"edit.redo".to_owned()));
    assert_eq!(Settings::load(h.dir.path()).toolbar_items, Some(items));

    let undo = node(&u, Role::Button, "Undo").unwrap().clone();
    let u = h.click(center(&undo), egui::PointerButton::Secondary);
    let customize = node(&u, Role::Button, "Customize Toolbar…").unwrap();
    h.click(center(customize), egui::PointerButton::Primary);
    assert!(h.shell.settings_open);
    assert_eq!(h.shell.settings_tab, SettingsTab::Toolbar);
    h.shell.settings_open = false;
    h.frame(Vec::new());

    let u = h.click(center(&undo), egui::PointerButton::Secondary);
    let hide = node(&u, Role::Button, "Hide Toolbar").unwrap();
    h.click(center(hide), egui::PointerButton::Primary);
    assert!(!h.shell.settings.toolbar_visible);
}

fn options(u: &TreeUpdate) -> Vec<(String, bool)> {
    let list = node(u, Role::ListBox, "Toolbar items").expect("the list");
    let b = list.bounds().unwrap();
    let mut rows: Vec<(f64, String, bool)> = u
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::ListBoxOption)
        .filter_map(|(_, n)| {
            let r = n.bounds()?;
            (r.y0 >= b.y0 - 1.0 && r.y1 <= b.y1 + 1.0).then(|| {
                (
                    r.y0,
                    n.label().unwrap_or_default().to_owned(),
                    n.is_selected() == Some(true),
                )
            })
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, n, s)| (n, s)).collect()
}

fn names(u: &TreeUpdate) -> Vec<String> {
    options(u).into_iter().map(|(n, _)| n).collect()
}

/// Settings › Toolbar: the list in order (unknown ids not shown), select,
/// move (button and Alt+Down), remove (Delete), add a separator, reset;
/// every change applies at once, is saved, and keeps unknown ids.
#[test]
fn settings_list_edits_and_persists() {
    let mut items = text3_app::toolbar::default_items(false);
    items.insert(2, "future.cmd".into());
    let mut h = H::new(
        Settings {
            toolbar_visible: true,
            toolbar_items: Some(items),
            ..Settings::default()
        },
        1000.0,
    );
    h.shell.settings_open = true;
    h.shell.settings_tab = SettingsTab::Toolbar;
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let show = node(&u, Role::CheckBox, "Show the toolbar").unwrap();
    assert_eq!(show.toggled(), Some(Toggled::True));
    assert_eq!(
        names(&u),
        [
            "New Tab",
            "Open",
            "Save",
            "Separator",
            "Undo",
            "Redo",
            "Separator",
            "Find",
            "Replace",
            "Separator",
            "Word Wrap",
            "Markdown Source and Preview"
        ]
    );
    for b in ["Move Up", "Move Down", "Remove"] {
        assert!(node(&u, Role::Button, b).unwrap().is_disabled(), "{b}");
    }
    // Click Undo: selected; the list has the focus and points at it.
    let undo = options_node(&u, "Undo");
    let u = h.click(center(&undo), egui::PointerButton::Primary);
    assert!(options(&u).contains(&("Undo".into(), true)));
    let list = node(&u, Role::ListBox, "Toolbar items").unwrap();
    assert!(list.active_descendant().is_some());
    // Move Down: after Redo, read out.
    let down = node(&u, Role::Button, "Move Down").unwrap().clone();
    let u = h.click(center(&down), egui::PointerButton::Primary);
    assert_eq!(&names(&u)[4..6], ["Redo", "Undo"]);
    let said = node(&u, Role::Status, "Undo, position 6 of 12");
    assert!(said.is_some(), "announced");
    // Alt+Up moves it back; Up selects the row above; Delete removes it.
    let undo = options_node(&u, "Undo");
    h.click(center(&undo), egui::PointerButton::Primary);
    let list_id = h.focused().expect("the list is focused");
    assert_eq!(list_id, crate::toolbarview::list_id());
    let text = h.shell.editor().document().rope().to_string();
    h.key(Key::ArrowUp, Modifiers::ALT);
    let u = h.frame(Vec::new());
    assert_eq!(&names(&u)[4..6], ["Undo", "Redo"]);
    assert_eq!(h.focused(), Some(list_id));
    assert_eq!(
        h.shell.editor().document().rope().to_string(),
        text,
        "not Move Line Up"
    );
    h.key(Key::ArrowUp, Modifiers::NONE);
    let u = h.key(Key::Delete, Modifiers::NONE);
    assert_eq!(
        &names(&u)[2..5],
        ["Save", "Undo", "Redo"],
        "the separator went"
    );
    let saved = Settings::load(h.dir.path());
    let ids = saved.toolbar_items.clone().unwrap();
    assert!(ids.contains(&"future.cmd".to_owned()), "kept: {ids:?}");
    assert_eq!(saved, h.shell.settings);
    // Drag Open below Save: it drops between Save and Undo.
    let open = options_node(&u, "Open");
    let save = options_node(&u, "Save");
    let from = center(&open);
    let to = egui::pos2(from.x, save.bounds().unwrap().y1 as f32 + 2.0);
    let press = |pressed, pos| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    h.frame(vec![Event::PointerMoved(from)]);
    h.frame(vec![press(true, from)]);
    for k in 1..=6 {
        h.frame(vec![Event::PointerMoved(
            from + (to - from) * (k as f32 / 6.0),
        )]);
    }
    h.frame(vec![press(false, to)]);
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    assert_eq!(&names(&u)[..3], ["New Tab", "Save", "Open"], "dragged");
    // Add Separator: after the selected row.
    let add = node(&u, Role::Button, "Add Separator").unwrap().clone();
    let u = h.click(center(&add), egui::PointerButton::Primary);
    assert_eq!(names(&u).iter().filter(|n| *n == "Separator").count(), 3);
    // Reset to Default: the default set, the key removed.
    let reset = node(&u, Role::Button, "Reset to Default").unwrap().clone();
    let u = h.click(center(&reset), egui::PointerButton::Primary);
    assert_eq!(h.shell.settings.toolbar_items, None);
    assert_eq!(names(&u).len(), super::toolbar_defaults().len());
    assert!(
        node(&u, Role::Button, "Reset to Default")
            .unwrap()
            .is_disabled()
    );
    assert!(
        !std::fs::read_to_string(h.dir.path().join("settings"))
            .unwrap()
            .contains("toolbar_items")
    );
}

fn options_node(u: &TreeUpdate, name: &str) -> Node {
    node(u, Role::ListBoxOption, name).unwrap().clone()
}

/// Add Command… opens the palette in its add-to-toolbar mode: a command
/// goes after the selected row; one already there is marked and only
/// selected (no duplicates). An emptied list says what fills it.
#[test]
fn add_command_uses_the_palette() {
    let mut h = H::shown();
    h.shell.settings_open = true;
    h.shell.settings_tab = SettingsTab::Toolbar;
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let save = options_node(&u, "Save");
    h.click(center(&save), egui::PointerButton::Primary);
    let u = h.frame(Vec::new());
    let add = node(&u, Role::Button, "Add Command…").unwrap().clone();
    let u = h.click(center(&add), egui::PointerButton::Primary);
    assert!(h.shell.palette.open);
    assert_eq!(h.shell.palette.mode, crate::palette::Mode::AddToToolbar);
    let listbox = node(&u, Role::ListBox, "Choose a command to add to the toolbar");
    assert!(listbox.is_some(), "the palette's list");
    let marked = u.nodes.iter().any(|(_, n)| {
        n.role() == Role::ListBoxOption
            && n.label() == Some("Find")
            && n.description() == Some("On the toolbar")
    });
    assert!(marked, "a command already there is marked");
    h.frame(vec![Event::Text("Copy".into())]);
    h.frame(Vec::new());
    let u = h.key(Key::Enter, Modifiers::NONE);
    assert!(!h.shell.palette.open);
    assert_eq!(&names(&u)[2..4], ["Save", "Copy"]);
    assert!(options(&u).contains(&("Copy".into(), true)));
    // Again with Undo: no second Undo, its row is selected.
    h.shell.palette.open(crate::palette::Mode::AddToToolbar);
    h.frame(Vec::new());
    h.frame(Vec::new());
    h.frame(vec![Event::Text("Undo".into())]);
    h.frame(Vec::new());
    let u = h.key(Key::Enter, Modifiers::NONE);
    assert_eq!(names(&u).iter().filter(|n| *n == "Undo").count(), 1);
    assert!(options(&u).contains(&("Undo".into(), true)));
    // Emptied: the empty state, and the row is gone from the window.
    h.shell.settings.toolbar_items = Some(Vec::new());
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let empty = "The toolbar has no items. Add a command, or reset to the default.";
    assert!(
        u.nodes
            .iter()
            .any(|(_, n)| n.value() == Some(empty) || n.label() == Some(empty))
    );
    assert!(node(&u, Role::Toolbar, "Toolbar").is_none());
}

fn settings_on_toolbar(items: Option<Vec<String>>) -> H {
    let mut h = H::new(
        Settings {
            toolbar_visible: true,
            toolbar_items: items,
            ..Settings::default()
        },
        1000.0,
    );
    h.shell.settings_open = true;
    h.shell.settings_tab = SettingsTab::Toolbar;
    h.frame(Vec::new());
    h.frame(Vec::new());
    h
}

/// A native menu's key equivalent (macOS: Option+Up is Move Line Up)
/// reaches `dispatch` without passing the in-window shortcut loop: with
/// the list focused it moves the list item, never a line of the
/// document.
#[test]
fn menu_shortcuts_on_list_keys_go_to_the_focused_list() {
    let mut h = settings_on_toolbar(None);
    h.shell
        .editor_mut()
        .execute(text3_app::Command::Insert("first\nsecond".into()));
    let text = h.shell.editor().document().rope().to_string();
    let u = h.frame(Vec::new());
    let undo = options_node(&u, "Undo");
    h.click(center(&undo), egui::PointerButton::Primary);
    assert_eq!(h.focused(), Some(crate::toolbarview::list_id()));
    // As the native menu does: dispatch inside the frame.
    h.t += 0.05;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(h.width, 600.0),
        )),
        time: Some(h.t),
        ..Default::default()
    };
    let (shell, frame) = (&mut h.shell, &mut h.frame);
    let mut out = h.ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        shell.dispatch(MenuAction::MoveLineUp, &ctx);
        eframe::App::ui(shell, ui, frame);
    });
    out.textures_delta.clear();
    let u = h.frame(Vec::new());
    assert_eq!(h.shell.editor().document().rope().to_string(), text);
    let k = 3 + usize::from(crate::menu::prints());
    assert_eq!(
        &names(&u)[k..k + 2],
        ["Undo", "Separator"],
        "the item moved up"
    );
}

/// The page scrolls freely while the list has the focus: the selection
/// is brought into view only when it changes.
#[test]
fn the_page_scrolls_while_the_list_is_focused() {
    let mut items = text3_app::toolbar::default_items(false);
    for _ in 0..3 {
        items.extend(text3_app::toolbar::default_items(false));
    }
    let mut h = settings_on_toolbar(Some(items));
    let u = h.frame(Vec::new());
    // The first of the four New Tab rows.
    let first = u
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::ListBoxOption && n.label() == Some("New Tab"))
        .map(|(_, n)| n.clone())
        .min_by(|a, b| a.bounds().unwrap().y0.total_cmp(&b.bounds().unwrap().y0))
        .unwrap();
    h.click(center(&first), egui::PointerButton::Primary);
    assert_eq!(h.focused(), Some(crate::toolbarview::list_id()));
    let top = |u: &TreeUpdate| {
        u.nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::ListBoxOption && n.label() == Some("New Tab"))
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.y0)
            .fold(f64::MAX, f64::min)
    };
    let before = top(&h.frame(Vec::new()));
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Wheel,
    };
    h.frame(vec![Event::PointerMoved(center(&first)), wheel]);
    for _ in 0..5 {
        h.frame(Vec::new());
    }
    let after = top(&h.frame(Vec::new()));
    assert!(after < before - 100.0, "scrolled: {before} → {after}");
    assert_eq!(h.focused(), Some(crate::toolbarview::list_id()));
    // A key that changes the selection brings it back into view.
    h.key(Key::Home, Modifiers::NONE);
    h.frame(Vec::new());
    let back = top(&h.frame(Vec::new()));
    let window = u_window_top(&h.frame(Vec::new()));
    assert!(
        back > after + 100.0 && back > window,
        "revealed: {after} → {back}"
    );
}

/// A command run from More (⋯) leaves the keyboard focus in the editor.
#[test]
fn a_command_from_more_returns_the_focus_to_the_editor() {
    let mut h = H::new(
        Settings {
            toolbar_visible: true,
            ..Settings::default()
        },
        200.0,
    );
    h.shell.focus_active();
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let editor = h.editor_id();
    assert_eq!(h.focused(), Some(editor));
    let more = node(&u, Role::Button, "More toolbar commands")
        .unwrap()
        .clone();
    let u = h.click(center(&more), egui::PointerButton::Primary);
    let wrap = u
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::MenuItemCheckBox
                && n.label().is_some_and(|l| l.ends_with("Word Wrap"))
        })
        .map(|(_, n)| n.clone())
        .expect("Word Wrap in More");
    assert!(h.shell.settings.word_wrap);
    h.click(center(&wrap), egui::PointerButton::Primary);
    assert!(!h.shell.settings.word_wrap, "ran");
    assert_eq!(h.focused(), Some(editor), "back in the editor");
}

/// The top of the Settings window's content.
fn u_window_top(u: &TreeUpdate) -> f64 {
    u.nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Window)
        .filter_map(|(_, n)| n.bounds())
        .map(|b| b.y0)
        .fold(f64::MAX, f64::min)
}

/// While Text³ waits to quit (#615) the buttons are disabled and do
/// nothing; the context menu changes nothing either.
#[test]
fn waiting_to_quit_gates_the_toolbar() {
    let mut h = H::shown();
    h.shell.quit_wait = Some(super::quit_wait::QuitWait {
        since: std::time::Instant::now(),
        hot_exit: None,
        history: Some(std::time::Instant::now() + std::time::Duration::from_secs(600)),
        shown: None,
    });
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let wrap = node(&u, Role::Button, "Word Wrap").unwrap().clone();
    assert!(wrap.is_disabled());
    assert!(h.shell.settings.word_wrap);
    let u = h.click(center(&wrap), egui::PointerButton::Primary);
    assert!(h.shell.settings.word_wrap, "not run");
    let wrap = node(&u, Role::Button, "Word Wrap").unwrap().clone();
    let u = h.click(center(&wrap), egui::PointerButton::Secondary);
    if let Some(hide) = node(&u, Role::Button, "Hide Toolbar").cloned() {
        h.click(center(&hide), egui::PointerButton::Primary);
    }
    assert!(h.shell.settings.toolbar_visible, "not hidden");
}

/// Every offered command stays a compact icon button with its translated
/// action name, even when its label is long or it is currently disabled.
#[test]
fn all_toolbar_actions_keep_translated_names_and_icon_targets() {
    for locale in ["en-US", "fi-FI", "de-DE", "ja-JP"] {
        let mut h = H::shown();
        h.shell.l10n = Localizer::new(&[locale]).unwrap();
        let actions: Vec<_> = MenuAction::ALL
            .into_iter()
            .filter(|a| a.available())
            .collect();
        for chunk in actions.chunks(20) {
            h.shell.settings.toolbar_items =
                Some(chunk.iter().map(|a| a.command_id().to_owned()).collect());
            h.frame(Vec::new());
            let u = h.frame(Vec::new());
            for action in chunk {
                let name = crate::toolbarview::plain_label(
                    &h.shell.tr(h.shell.item_state(*action).label_id),
                );
                let button = node(&u, Role::Button, &name)
                    .unwrap_or_else(|| panic!("{locale}: {action:?} missing {name}"));
                let b = button.bounds().unwrap();
                assert_eq!((b.x1 - b.x0, b.y1 - b.y0), (28.0, 24.0), "{action:?}");
            }
        }
    }
}

/// Review sheet of the real toolbar rows, including every placeable command.
/// TEXT3_TOOLBAR_779_PICTURE=./toolbar-779.png cargo test -p text3-app
/// toolbar_779_picture -- --ignored --test-threads=1
#[test]
#[ignore = "writes a headless toolbar review picture"]
fn toolbar_779_picture() {
    let Some(path) = std::env::var_os("TEXT3_TOOLBAR_779_PICTURE") else {
        return;
    };
    let mut sheet = image::RgbaImage::new(740, 928);
    let scratch = tempfile::tempdir().unwrap();
    let mut y = 0;
    for (name, palette) in [
        ("Light", &crate::theme::LIGHT),
        ("Dark", &crate::theme::DARK),
        ("High contrast dark", &crate::theme::HIGH_CONTRAST),
        ("High contrast light", &crate::theme::LIGHT_HIGH_CONTRAST),
    ] {
        for (row, chunk) in MenuAction::ALL.chunks(20).enumerate() {
            // Each real toolbar gets its own context: its stable widget ids
            // intentionally identify one toolbar per application window.
            let ctx = egui::Context::default();
            crate::theme::install(&ctx);
            crate::theme::set_override(&ctx, Some(palette));
            let mut textures = super::test_render::Textures::default();
            let mut h = H::shown();
            h.shell.settings.toolbar_items =
                Some(chunk.iter().map(|a| a.command_id().to_owned()).collect());
            let size = egui::vec2(740.0, if row == 0 { 52.0 } else { 30.0 });
            let mut last = None;
            for frame in 0..4 {
                let mut out = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        time: Some(frame as f64 * 0.1),
                        ..Default::default()
                    },
                    |ui| {
                        egui::Frame::NONE.fill(palette.surface).show(ui, |ui| {
                            if row == 0 {
                                ui.label(egui::RichText::new(name).color(palette.text));
                            }
                            h.shell.toolbar_row(ui);
                        });
                    },
                );
                textures.apply(&mut out.textures_delta);
                last = Some(out);
            }
            let part = scratch.path().join("row.png");
            super::test_render::save(&ctx, last.unwrap(), size, palette.surface, &textures, &part);
            let pixels = image::open(part).unwrap().to_rgba8();
            image::imageops::replace(&mut sheet, &pixels, 0, y);
            y += i64::from(pixels.height());
            crate::theme::set_override(&ctx, None);
        }
    }
    sheet.save(std::path::Path::new(&path)).unwrap();
}

/// The painted row (not just accessible names) follows all three modes.
#[test]
fn toolbar_appearance_paints_labels_and_scales_icons() {
    use text3_app::toolbar::Display;
    fn collect(shape: &egui::Shape, texts: &mut Vec<String>, points: &mut Vec<egui::Pos2>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, texts, points);
                }
            }
            egui::Shape::Text(text) => texts.push(text.galley.text().to_owned()),
            egui::Shape::Path(path) => points.extend_from_slice(&path.points),
            _ => {}
        }
    }
    let mut h = H::new(
        Settings {
            toolbar_visible: true,
            toolbar_items: Some(vec!["file.new".into()]),
            ..Settings::default()
        },
        1000.0,
    );
    let mut paint = |display, large| {
        h.shell.settings.toolbar_appearance.display = display;
        h.shell.settings.toolbar_appearance.large = large;
        h.frame(Vec::new());
        let u = h.frame(Vec::new());
        let b = node(&u, Role::Button, "New Tab").unwrap().bounds().unwrap();
        let rect = egui::Rect::from_min_max(
            egui::pos2(b.x0 as f32, b.y0 as f32),
            egui::pos2(b.x1 as f32, b.y1 as f32),
        );
        let mut texts = Vec::new();
        let mut points = Vec::new();
        for shape in &h.shapes {
            collect(&shape.shape, &mut texts, &mut points);
        }
        points.retain(|p| rect.contains(*p));
        let width = if points.is_empty() {
            0.0
        } else {
            points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max)
                - points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min)
        };
        (texts.iter().any(|t| t == "New Tab"), width, rect.width())
    };
    let small = paint(Display::Icons, false);
    let large = paint(Display::Icons, true);
    let both = paint(Display::IconsAndText, false);
    let text = paint(Display::Text, false);
    assert!(!small.0 && !large.0 && both.0 && text.0);
    assert!(
        large.1 > small.1 && large.2 > small.2,
        "larger painted icon and target"
    );
    assert!(both.1 > 0.0 && text.1 == 0.0, "text only paints no icon");
    assert!(both.2 > text.2 && text.2 > small.2);
}

/// The existing Settings page gives keyboard users the same choices as
/// the context menu, and stores both appearance and per-action overrides.
#[test]
fn toolbar_appearance_controls_persist_and_reset_by_keyboard() {
    let mut h = H::shown();
    h.shell.settings_open = true;
    h.shell.settings_focus = true;
    h.shell.settings_tab = SettingsTab::Toolbar;
    h.frame(Vec::new());
    let mut u = h.frame(Vec::new());
    // Focus a control by its accessible name, then operate it with keys.
    // A name can be on several nodes ("Open" is also a toolbar button and
    // a list row, which Tab skips), in no fixed order: take the first one
    // Tab reaches.
    fn focus(h: &mut H, u: &TreeUpdate, name: &str) {
        let ids: Vec<_> = u
            .nodes
            .iter()
            .filter(|(_, n)| n.label() == Some(name) && n.role() != Role::ListBoxOption)
            .map(|(id, _)| *id)
            .collect();
        for _ in 0..150 {
            if h.focused().is_some_and(|f| ids.contains(&f.accesskit_id())) {
                return;
            }
            h.key(Key::Tab, Modifiers::NONE);
        }
        panic!("Tab must reach {name}");
    }
    focus(&mut h, &u, "Show");
    h.key(Key::Enter, Modifiers::NONE);
    u = h.frame(Vec::new());
    assert!(node(&u, Role::RadioButton, "Icons only").is_some());
    assert!(node(&u, Role::RadioButton, "Text only").is_some());
    focus(&mut h, &u, "Icons and text");
    h.key(Key::Space, Modifiers::NONE);
    assert_eq!(
        Settings::load(h.dir.path()).toolbar_appearance.display,
        text3_app::toolbar::Display::IconsAndText
    );
    u = h.frame(Vec::new());
    focus(&mut h, &u, "Icon size");
    h.key(Key::Enter, Modifiers::NONE);
    u = h.frame(Vec::new());
    assert!(node(&u, Role::RadioButton, "Small").is_some());
    focus(&mut h, &u, "Large");
    h.key(Key::Space, Modifiers::NONE);
    assert!(Settings::load(h.dir.path()).toolbar_appearance.large);
    h.shell.toolbar_page.selected = Some(0);
    u = h.frame(Vec::new());
    focus(&mut h, &u, "Change Icon…");
    h.key(Key::Enter, Modifiers::NONE);
    u = h.frame(Vec::new());
    focus(&mut h, &u, "Open");
    h.key(Key::Space, Modifiers::NONE);
    let saved = Settings::load(h.dir.path()).toolbar_appearance;
    assert_eq!(
        saved.icons.get("file.new").map(String::as_str),
        Some("file.open")
    );
    h.shell.settings.toolbar_appearance = saved;
    u = h.frame(Vec::new());
    focus(&mut h, &u, "Reset Icon");
    h.key(Key::Space, Modifiers::NONE);
    assert!(
        Settings::load(h.dir.path())
            .toolbar_appearance
            .icons
            .is_empty()
    );
}

#[test]
fn toolbar_appearance_menu_escape_keeps_settings_and_focus() {
    let mut h = H::shown();
    h.shell.settings_open = true;
    h.shell.settings_focus = true;
    h.shell.settings_tab = SettingsTab::Toolbar;
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let show = node(&u, Role::Button, "Show").unwrap().clone();
    h.click(center(&show), egui::PointerButton::Primary);
    assert!(egui::Popup::is_any_open(&h.ctx));
    h.key(Key::Escape, Modifiers::NONE);
    let u = h.frame(Vec::new());
    assert!(h.shell.settings_open);
    assert!(!egui::Popup::is_any_open(&h.ctx));
    let focused = h.focused().unwrap().accesskit_id();
    assert!(
        u.nodes
            .iter()
            .any(|(id, n)| *id == focused && n.label() == Some("Show"))
    );
}

#[test]
fn toolbar_context_menu_offers_appearance() {
    let mut h = H::shown();
    let u = h.frame(Vec::new());
    let new = node(&u, Role::Button, "Word Wrap").unwrap().clone();
    let u = h.click(center(&new), egui::PointerButton::Secondary);
    let show = u
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Show"))
        .unwrap()
        .1
        .clone();
    assert!(u.nodes.iter().any(|(_, n)| n.label() == Some("Icon size")));
    let u = h.click(center(&show), egui::PointerButton::Primary);
    let text = node(&u, Role::RadioButton, "Text only").unwrap().clone();
    h.click(center(&text), egui::PointerButton::Primary);
    assert_eq!(
        Settings::load(h.dir.path()).toolbar_appearance.display,
        text3_app::toolbar::Display::Text
    );
}
