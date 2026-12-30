//! The recipe editor (#1030) in the shell, by keyboard and by name.

use super::recipe_editor::Next;
use super::*;
use crate::palette::Mode;
use egui::accesskit::{Node, NodeId, Role, TreeUpdate};
use egui::{Key, Modifiers};
use text3_tools::recipe::{self, STEP_IDS, Step};

struct App {
    d: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    size: egui::Vec2,
    tree: Option<TreeUpdate>,
}

impl App {
    fn new() -> Self {
        Self::with("en-US", egui::vec2(900.0, 700.0))
    }

    fn with(locale: &str, size: egui::Vec2) -> Self {
        let d = tempfile::tempdir().unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(d.path().to_owned()),
        );
        s.editor_mut().replace_range(0..0, "b\na");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::install(&ctx);
        App {
            d,
            s,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            size,
            tree: None,
        }
    }

    fn events(&mut self, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            events,
            ..Default::default()
        };
        let (s, frame) = (&mut self.s, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
        out.textures_delta.clear();
        self.tree = out.platform_output.accesskit_update;
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.events(Vec::new());
        }
    }

    fn keys(&mut self, key: Key, modifiers: Modifiers) {
        self.events(vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.settle();
    }

    fn key(&mut self, key: Key) {
        self.keys(key, Modifiers::NONE);
    }

    fn type_text(&mut self, text: &str) {
        self.events(vec![egui::Event::Text(text.into())]);
        self.settle();
    }

    fn click(&mut self, pos: egui::Pos2) {
        self.events(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.events(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.settle();
    }

    fn run(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.s.dispatch(action, &ctx);
        self.settle();
    }

    fn nodes(&self) -> &[(NodeId, Node)] {
        &self.tree.as_ref().unwrap().nodes
    }

    fn find(&self, role: Role, name: &str) -> Option<&(NodeId, Node)> {
        let named = |n: &Node| n.label() == Some(name);
        self.nodes()
            .iter()
            .find(|(_, n)| n.role() == role && named(n))
    }

    fn node(&self, role: Role, name: &str) -> &Node {
        let found = self.find(role, name);
        &found.unwrap_or_else(|| panic!("no {role:?} {name:?}")).1
    }

    /// The name's field, by the text that labels it.
    fn name_field(&self) -> &Node {
        let label = self
            .nodes()
            .iter()
            .find(|(_, n)| n.role() == Role::Label && n.value() == Some("Recipe name"));
        let label = label.expect("the label").0;
        let mut nodes = self.nodes().iter().map(|(_, n)| n);
        let field = nodes.find(|n| n.labelled_by().contains(&label));
        field.expect("a field with it")
    }

    /// Press the button `name` as a screen reader does.
    fn press(&mut self, name: &str) {
        let id = self
            .find(Role::Button, name)
            .unwrap_or_else(|| panic!("no {name}"))
            .0;
        self.events(vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            },
        )]);
        self.settle();
    }

    fn enabled(&self, name: &str) -> bool {
        !self.node(Role::Button, name).is_disabled()
    }

    /// Add the step called `name` with the keyboard.
    fn add(&mut self, name: &str) {
        self.press("Add Step…");
        assert_eq!(self.s.palette.mode, Mode::RecipeStep);
        self.type_text(name);
        self.key(Key::Enter);
    }

    fn steps(&self) -> Vec<String> {
        let options = self.nodes().iter().map(|(_, n)| n);
        // The nodes come in no order; the names start with the position.
        let mut steps: Vec<String> = options
            .filter(|n| n.role() == Role::ListBoxOption)
            .filter_map(|n| n.label().map(str::to_owned))
            .collect();
        steps.sort();
        steps
    }

    fn file(&self, name: &str) -> std::path::PathBuf {
        self.d
            .path()
            .join("recipes")
            .join(format!("{name}.t3recipe.json"))
    }

    fn put(&self, file: &str, name: &str, steps: &[Step]) -> std::path::PathBuf {
        let path = self.file(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, recipe::file_text(name, steps)).unwrap();
        path
    }

    fn saved(&self, name: &str) -> recipe::Recipe {
        recipe::parse(&std::fs::read_to_string(self.file(name)).unwrap()).unwrap()
    }

    /// Edit Recipe…, type `query` and take the first row.
    fn edit(&mut self, query: &str) {
        self.run(MenuAction::EditRecipe);
        for _ in 0..200 {
            if !self.s.recipe_loading() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            self.settle();
        }
        self.type_text(query);
        self.key(Key::Enter);
    }

    fn text(&self) -> String {
        self.s.editor().document().text()
    }

    fn open(&self) -> bool {
        self.s.recipe_editor_open()
    }

    fn asks(&self) -> bool {
        matches!(self.s.dialog, Some(Dialog::UnsavedRecipe(_)))
    }

    fn focused(&self) -> Option<egui::Id> {
        self.ctx.memory(|m| m.focused())
    }
}

#[test]
fn a_recipe_is_made_with_the_keyboard_alone() {
    let mut a = App::new();
    a.run(MenuAction::NewRecipe);
    assert!(!a.enabled("Save"));
    a.type_text("My tidy");
    a.name_field();
    for step in ["Sort Lines Desc", "Reverse Lines", "Format JSON"] {
        a.add(step);
        assert_eq!(a.focused(), Some(crate::itemlist::steps_id()));
    }
    a.node(Role::ListBox, "Steps");
    a.keys(Key::ArrowUp, Modifiers::ALT);
    let all = [
        "1. Sort Lines Descending",
        "2. Format JSON",
        "3. Reverse Lines",
    ];
    assert_eq!(a.steps(), all);
    a.key(Key::Home);
    a.key(Key::Delete);
    assert_eq!(a.steps(), ["1. Format JSON", "2. Reverse Lines"]);
    assert_eq!(a.text(), "b\na", "the document is not the list's");
    a.keys(Key::S, Modifiers::COMMAND);
    if a.open() && a.s.recipe_editor.is_some() && !a.file("my-tidy").exists() {
        // The native menu's shortcut (macOS) comes as the command.
        a.run(MenuAction::Save);
    }
    let r = a.saved("my-tidy");
    assert_eq!(r.name, "My tidy");
    let ids: Vec<_> = r.steps.iter().map(Step::id).collect();
    assert_eq!(ids, ["json.format", "lines.reverse"]);
    assert!(a.open(), "saving with the keyboard keeps the window");
    a.key(Key::Escape);
    assert!(!a.open() && !a.asks());
}

#[test]
fn every_step_can_be_added() {
    let mut a = App::new();
    let labels: Vec<&str> = recipe_editor::choice_names().collect();
    let mut ids = std::collections::BTreeSet::new();
    for id in labels {
        a.run(MenuAction::NewRecipe);
        a.type_text("x");
        a.add(&a.s.t(id, &[]));
        a.press("Save");
        assert!(!a.open(), "{id}");
        ids.insert(a.saved("x").steps[0].id());
        std::fs::remove_file(a.file("x")).unwrap();
    }
    let all: std::collections::BTreeSet<_> = STEP_IDS.iter().copied().collect();
    assert_eq!(ids, all);
}

#[test]
fn an_untouched_recipe_is_not_written_and_an_edit_keeps_the_rest() {
    let mut a = App::new();
    let long = "n".repeat(95);
    let widths = Step::ConvertIndentation {
        to_tabs: false,
        indent: 3,
        tab: 7,
    };
    let tabs = Step::JsonFormat {
        indent: 2,
        tabs: true,
    };
    let path = a.put("long", &long, &[widths.clone(), tabs.clone()]);
    let before = std::fs::read(&path).unwrap();
    a.edit("nnn");
    assert!(a.open());
    a.press("Save");
    assert!(!a.open());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    a.edit("nnn");
    a.add("Lower Case");
    a.press("Save");
    let r = a.saved("long");
    assert_eq!(r.name, long);
    assert_eq!(r.steps, [widths, Step::LowerCase, tabs]);
}

#[test]
fn a_change_is_asked_about_and_a_clean_window_just_closes() {
    let mut a = App::new();
    a.put("one", "One", &[Step::UpperCase]);
    a.edit("One");
    a.press("Cancel");
    assert!(!a.open() && !a.asks());
    for leave in 0..4 {
        a.edit("One");
        a.press("Remove");
        a.add("Lower Case");
        match leave {
            0 => a.key(Key::Escape),
            1 => a.press("Cancel"),
            2 => a.run(MenuAction::CloseTab),
            _ => {
                let ctx = a.ctx.clone();
                a.s.request_quit(&ctx);
                a.settle();
            }
        }
        assert!(a.asks(), "{leave}");
        assert_eq!(a.s.ws.len(), 1);
        a.key(Key::Escape);
        assert!(a.open() && !a.asks(), "Cancel goes back: {leave}");
        assert!(!a.s.allow_close);
        a.key(Key::Escape);
        assert!(a.asks());
        a.press("Don’t Save");
        assert!(!a.open());
        assert_eq!(a.saved("one").steps, [Step::UpperCase]);
    }
    // Quit, and save on the way.
    a.edit("One");
    a.add("Lower Case");
    let ctx = a.ctx.clone();
    a.s.request_quit(&ctx);
    a.settle();
    a.key(Key::Enter);
    assert_eq!(a.saved("one").steps.len(), 2);
    assert!(a.s.recipe_editor.is_none());
}

#[test]
fn another_window_keeps_the_draft() {
    let mut a = App::new();
    a.run(MenuAction::NewRecipe);
    a.type_text("Draft");
    a.run(MenuAction::Settings);
    assert!(!a.open() && a.s.settings_open);
    a.run(MenuAction::NewRecipe);
    assert!(a.open() && a.asks(), "the draft, with the question");
    a.key(Key::Escape);
    a.name_field();
    assert_eq!(a.s.edited_recipe_name(), "Draft");
    // Not needed any more: a new one starts.
    a.run(MenuAction::NewRecipe);
    a.press("Don’t Save");
    assert!(a.open());
    assert_eq!(a.s.edited_recipe_name(), "Recipe Editor");
    // Without changes nothing is kept.
    a.run(MenuAction::Settings);
    assert!(a.s.recipe_editor.is_none());
}

#[test]
fn a_taken_name_and_a_changed_file_are_never_replaced_unasked() {
    let mut a = App::new();
    let one = a.put("one", "One", &[Step::UpperCase]);
    a.run(MenuAction::NewRecipe);
    a.type_text("One");
    a.add("Lower Case");
    a.press("Save");
    assert!(a.open() && !a.enabled("Save"));
    let field = a.name_field();
    let said = field.description();
    assert_eq!(said, Some("A recipe with this name already exists."));
    a.type_text("2");
    a.press("Save");
    assert_eq!(a.saved("one2").steps, [Step::LowerCase]);
    assert_eq!(a.saved("one").steps, [Step::UpperCase]);

    a.edit("One");
    a.add("Lower Case");
    std::fs::write(&one, "someone else's").unwrap();
    a.press("Save");
    assert!(matches!(
        a.s.dialog,
        Some(Dialog::ChangedRecipe(Next::Close))
    ));
    // Cancel is the default.
    a.key(Key::Enter);
    assert_eq!(std::fs::read_to_string(&one).unwrap(), "someone else's");
    assert!(a.open());
    a.press("Save");
    a.press("Overwrite");
    assert_eq!(a.saved("one").steps.len(), 2);
    assert!(!a.open());
}

#[test]
fn an_example_opens_as_a_copy_and_a_broken_file_as_text() {
    let mut a = App::new();
    a.s.settings.show_example_recipes = false;
    a.edit("Tidy lines");
    assert!(a.open());
    assert!(!a.d.path().join("recipes").exists());
    a.press("Save");
    assert_eq!(a.saved("tidy-lines").steps, [Step::TrimTrailing]);
    let broken = a.file("broken");
    std::fs::write(&broken, "{").unwrap();
    a.s.recipe_list = None;
    a.edit("broken");
    assert!(!a.open());
    assert_eq!(a.text(), "{");
    assert!(a.s.status.as_ref().unwrap().1);
}

#[test]
fn options_say_which_step_they_are_for() {
    let mut a = App::new();
    let tabs = Step::ConvertIndentation {
        to_tabs: true,
        indent: 2,
        tab: 8,
    };
    a.put("one", "One", &[tabs]);
    a.edit("One");
    let n = a.node(Role::ComboBox, "Convert Indentation to Tabs");
    assert_eq!(n.value(), Some("Spaces: 2"));
    let n = a.node(Role::ComboBox, "Convert Indentation to Tabs: Tab width");
    assert_eq!(n.value(), Some("8"));
}

/// Save and Cancel stay in a window of 360 × 240, with the longest texts.
#[test]
fn the_buttons_are_in_view_in_a_small_window() {
    for locale in ["de-DE", "fi-FI", "el-GR"] {
        let size = egui::vec2(360.0, 240.0);
        let mut a = App::with(locale, size);
        a.put("one", "One", &vec![Step::UpperCase; 12]);
        a.edit("One");
        a.settle();
        for id in ["button-save", "button-cancel"] {
            let name = a.s.t(id, &[]);
            let b = a.node(Role::Button, &name).bounds().unwrap();
            assert!(b.x0 >= 0.0 && b.x1 <= 360.0, "{locale} {name}: {b:?}");
            assert!(b.y0 >= 0.0 && b.y1 <= 240.0, "{locale} {name}: {b:?}");
        }
    }
}

/// A click in the window takes egui's focus from what had it: the keys
/// stay the window's all the same, and never reach the document.
#[test]
fn after_a_click_the_keys_are_still_the_windows() {
    let mut a = App::new();
    a.put(
        "one",
        "One",
        &[Step::UpperCase, Step::LowerCase, Step::JsonMinify],
    );
    a.edit("One");
    for name in ["Move Down", "Remove", "Steps"] {
        let b = match name {
            // Not a control: the heading's text.
            "Steps" => {
                let nodes = &mut a.nodes().iter().map(|(_, n)| n);
                let label = nodes.find(|n| n.role() == Role::Label && n.value() == Some(name));
                label.unwrap().bounds().unwrap()
            }
            _ => a.node(Role::Button, name).bounds().unwrap(),
        };
        let pos = egui::pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0);
        a.click(pos);
        assert!(a.focused().is_some(), "{name}");
        a.run(MenuAction::Undo);
        assert_eq!(a.text(), "b\na", "{name}");
        a.run(MenuAction::Save);
        assert!(
            a.open() && a.s.status.as_ref().unwrap().0.contains("One"),
            "{name}"
        );
    }
    assert_eq!(a.saved("one").steps, [Step::LowerCase, Step::JsonMinify]);
    a.run(MenuAction::CloseTab);
    assert!(!a.open());
    // A click in the document gives it the keys, the window open or not.
    a.edit("One");
    a.click(egui::pos2(300.0, 60.0));
    a.type_text("x");
    assert!(a.open() && a.text().contains('x'));
}

impl App {
    /// The middle of the control `name`, for the pointer.
    fn at(&self, role: Role, name: &str) -> egui::Pos2 {
        let b = self.node(role, name).bounds().unwrap();
        egui::pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0)
    }
}

/// Remove takes the drop-down that had the focus with the step.
#[test]
fn the_keys_stay_when_what_had_them_is_gone() {
    let mut a = App::new();
    a.put(
        "one",
        "One",
        &[
            Step::JsonFormat {
                indent: 2,
                tabs: false,
            },
            Step::UpperCase,
        ],
    );
    a.edit("One");
    let combo = a.find(Role::ComboBox, "Format JSON").unwrap().0;
    a.events(vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Focus,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: combo,
            data: None,
        },
    )]);
    a.settle();
    assert_eq!(a.focused().map(|f| f.accesskit_id()), Some(combo));
    a.click(a.at(Role::Button, "Remove"));
    assert_eq!(a.focused(), Some(crate::itemlist::steps_id()));
    a.run(MenuAction::Undo);
    assert_eq!(a.text(), "b\na");
    a.run(MenuAction::Save);
    assert_eq!(a.saved("one").steps, [Step::UpperCase]);
}

#[test]
fn escape_closes_an_open_drop_down_first() {
    let mut a = App::new();
    a.put(
        "one",
        "One",
        &[Step::JsonFormat {
            indent: 2,
            tabs: false,
        }],
    );
    a.edit("One");
    a.click(a.at(Role::ComboBox, "Format JSON"));
    assert!(egui::Popup::is_any_open(&a.ctx));
    a.key(Key::Escape);
    assert!(a.open() && !egui::Popup::is_any_open(&a.ctx));
    a.key(Key::Escape);
    assert!(!a.open());
}

/// Nothing is said of a text that is not there (also a log's tab).
#[test]
fn an_empty_text_has_no_preview() {
    let mut a = App::new();
    a.run(MenuAction::Undo);
    assert_eq!(a.text(), "");
    a.put("one", "One", &[Step::JsonMinify]);
    a.edit("One");
    let shown = a.preview();
    assert!(
        !shown.contains(&"Nothing to change".to_owned()),
        "{shown:?}"
    );
}

#[test]
fn a_draft_that_cannot_be_saved_is_not_offered_save() {
    let mut a = App::new();
    a.run(MenuAction::NewRecipe);
    a.type_text("No steps");
    a.key(Key::Escape);
    assert!(a.asks());
    let saves = a.nodes().iter().filter(|(_, n)| n.label() == Some("Save"));
    assert!(saves.count() <= 1, "only the window's own");
    // Cancel is the default.
    a.key(Key::Enter);
    assert!(a.open() && !a.asks());
}

/// The rows after the user's own keep the highlight while those load, also
/// when the examples are turned off elsewhere.
#[test]
fn an_example_stays_chosen_while_the_list_loads() {
    let mut a = App::new();
    a.s.settings.show_example_recipes = false;
    a.put("one", "One", &[Step::UpperCase]);
    let ctx = a.ctx.clone();
    a.s.dispatch(MenuAction::EditRecipe, &ctx);
    a.s.recipe_entries();
    assert_eq!(a.s.recipe_tail(), 5);
    a.s.palette.mode = Mode::Recipes;
    assert_eq!(a.s.recipe_tail(), 0);
}

#[test]
fn a_session_end_that_can_wait_asks_about_the_recipe() {
    let mut a = App::new();
    // A document without changes.
    a.run(MenuAction::Undo);
    assert!(a.s.may_close_unasked());
    a.run(MenuAction::NewRecipe);
    a.type_text("Draft");
    assert!(!a.s.may_close_unasked());
    a.key(Key::Escape);
    a.press("Don’t Save");
    assert!(a.s.may_close_unasked());
}

impl App {
    /// Wait for the preview of the recipe as it is now; its lines.
    fn preview(&mut self) -> Vec<String> {
        for _ in 0..400 {
            self.events(Vec::new());
            if self.s.recipe_editor.as_ref().unwrap().previewed() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        self.settle();
        let labels = self.nodes().iter().map(|(_, n)| n);
        labels
            .filter(|n| n.role() == Role::Label)
            .filter_map(|n| n.value().map(str::to_owned))
            .collect()
    }

    fn previews(&mut self, line: &str) {
        let shown = self.preview();
        assert!(shown.iter().any(|l| l == line), "{line:?} in {shown:?}");
    }
}

#[test]
fn the_preview_follows_the_recipe_the_text_and_the_selection() {
    let mut a = App::new();
    a.put("one", "One", &[Step::UpperCase]);
    a.edit("One");
    a.previews("Preview: One");
    a.previews("B");
    a.previews("A");
    assert_eq!(a.text(), "b\na", "only shown");
    a.s.editor_mut().replace_range(0..1, "xyz");
    a.previews("XYZ");
    a.s.editor_mut().select(0..2);
    let shown = a.preview();
    assert!(shown.contains(&"XY".to_owned()) && !shown.contains(&"A".to_owned()));
    a.s.editor_mut().select(0..0);
    a.press("Remove");
    a.add("Lower Case");
    a.previews("Nothing to change");
    assert_eq!(a.text(), "xyz\na");
}

#[test]
fn a_step_that_fails_is_named_and_marked() {
    let mut a = App::new();
    a.put("one", "One", &[Step::UpperCase, Step::JsonMinify]);
    a.edit("One");
    let shown = a.preview();
    let why = shown
        .iter()
        .find(|l| l.starts_with("⚠ Step 2 (Minify JSON) could not run:"));
    assert!(why.is_some(), "{shown:?}");
    assert_eq!(a.steps(), ["1. Upper Case", "2. Minify JSON ⚠"]);
    a.press("Remove");
    assert_eq!(
        a.steps()[0],
        "1. Minify JSON",
        "the mark goes with its result"
    );
}

/// The window is as tall whatever the result: its buttons stay put.
#[test]
fn the_buttons_do_not_move_with_the_result() {
    let mut a = App::new();
    a.put("one", "One", &[Step::LowerCase]);
    a.edit("One");
    let mut at = Vec::new();
    for text in ["same", "A", "", &"LINE\n".repeat(50)] {
        let end = a.s.editor().document().len_chars();
        a.s.editor_mut().replace_range(0..end, text);
        a.preview();
        let b = a.node(Role::Button, "Save").bounds().unwrap();
        at.push((b.x0 as i32, b.y0 as i32));
    }
    assert!(at.iter().all(|p| *p == at[0]), "{at:?}");
}

#[test]
fn a_large_text_is_not_run() {
    let mut a = App::new();
    let big = "b\n".repeat(33 * 1024);
    a.s.editor_mut().replace_range(0..0, &big);
    a.put("one", "One", &[Step::UpperCase]);
    a.edit("One");
    a.previews("This document is too large to preview.");
    // A small part of it is.
    a.s.editor_mut().select(0..1);
    a.previews("B");
}

/// Pictures for review (G1): `TEXT3_SHOTS=folder`.
#[test]
#[ignore = "writes pictures for review"]
fn recipe_editor_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, palette, locale, size) in [
        ("light", &theme::LIGHT, "en-US", egui::vec2(900.0, 560.0)),
        ("dark", &theme::DARK, "de-DE", egui::vec2(900.0, 560.0)),
        ("small", &theme::DARK, "fi-FI", egui::vec2(360.0, 240.0)),
        ("narrow", &theme::LIGHT, "de-DE", egui::vec2(360.0, 560.0)),
    ] {
        let mut a = App::with(locale, size);
        let steps = [
            Step::Base64Decode,
            Step::ConvertIndentation {
                to_tabs: true,
                indent: 2,
                tab: 8,
            },
            Step::SortLines { descending: true },
            Step::RemoveEmptyLines,
        ];
        a.put("one", "Decode and tidy", &steps);
        if name != "dark" {
            let text = a.s.editor().document().len_chars();
            a.s.editor_mut()
                .replace_range(0..text, "YgogIGMKCmEgPSAxCg==");
        }
        a.edit("Decode and tidy");
        a.key(Key::Tab);
        a.key(Key::Tab);
        let e = a.s.recipe_editor.as_mut().unwrap();
        e.select(1);
        a.preview();
        let ctx = egui::Context::default();
        theme::install(&ctx);
        theme::set_override(&ctx, Some(palette));
        ctx.set_pixels_per_point(2.0);
        let mut textures = test_render::Textures::default();
        let mut last = None;
        for _ in 0..6 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let (s, frame) = (&mut a.s, &mut a.frame);
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
            textures.apply(&mut out.textures_delta);
            last = Some(out);
        }
        let path = dir.join(format!("recipe-editor-{name}.png"));
        test_render::save(&ctx, last.unwrap(), size, palette.canvas, &textures, &path);
    }
}
