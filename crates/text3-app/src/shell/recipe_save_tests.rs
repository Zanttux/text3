//! Save Last Actions as Recipe… (#957) in the shell.

use super::*;
use crate::palette::Mode;
use text3_tools::recipe;

fn shell(dir: &std::path::Path) -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        Some(dir.to_owned()),
    )
}

struct App {
    d: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
}

impl App {
    fn new(text: &str) -> Self {
        let d = tempfile::tempdir().unwrap();
        let mut s = shell(d.path());
        s.editor_mut().replace_range(0..0, text);
        s.editor_mut().select(0..0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::install(&ctx);
        Self {
            d,
            s,
            ctx,
            frame: eframe::Frame::_new_kittest(),
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::accesskit::TreeUpdate {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            events,
            ..Default::default()
        };
        let (s, frame) = (&mut self.s, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn run(&mut self, action: MenuAction) {
        self.s.dispatch(action, &self.ctx);
    }

    /// Open the name field, type `name` and press Return.
    fn save_as(&mut self, name: &str) {
        self.run(MenuAction::SaveRecipe);
        assert_eq!(self.s.palette.mode, Mode::RecipeSave, "{:?}", self.s.status);
        self.frame(Vec::new());
        self.frame(Vec::new());
        if !name.is_empty() {
            self.frame(vec![egui::Event::Text(name.into())]);
        }
        self.frame(vec![key(egui::Key::Enter)]);
    }

    fn file(&self, name: &str) -> std::path::PathBuf {
        self.d.path().join("recipes").join(name)
    }

    fn saved(&self, name: &str) -> recipe::Recipe {
        recipe::parse(&std::fs::read_to_string(self.file(name)).unwrap()).unwrap()
    }

    fn text(&self) -> String {
        self.s.editor().document().text()
    }

    fn status(&self) -> &str {
        &self.s.status.as_ref().unwrap().0
    }

    /// The command answers that there is nothing to save.
    fn nothing_to_save(&mut self) {
        self.s.palette.open = false;
        self.s.status = None;
        self.run(MenuAction::SaveRecipe);
        assert!(!self.s.palette.open);
        assert_eq!(
            self.status(),
            "Nothing to save. Use a Tools action such as Sort Lines first."
        );
    }
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn the_last_actions_are_saved_and_listed() {
    let mut a = App::new("b  \na\nb");
    a.run(MenuAction::TrimTrailing);
    a.run(MenuAction::SortLines);
    a.run(MenuAction::UniqueLines);
    a.save_as("My tidy");
    assert_eq!(a.status(), "Recipe saved: My tidy");
    assert!(!a.s.palette.open);
    let r = a.saved("my-tidy.t3recipe.json");
    assert_eq!(r.name, "My tidy");
    let ids: Vec<_> = r.steps.iter().map(|s| s.id()).collect();
    assert_eq!(ids, ["lines.trim_trailing", "lines.sort", "lines.unique"]);
    let rows = a.s.recipe_palette_entries();
    assert!(a.s.recipe_list.is_some() || !rows.is_empty(), "read again");
}

/// Run `action` on `text[select]`, save it, undo, and run the saved
/// recipe on the same selection: the text the action and the replay made.
fn action_and_replay(
    text: &str,
    select: std::ops::Range<usize>,
    action: MenuAction,
) -> (String, String) {
    let mut a = App::new(text);
    a.s.editor_mut().select(select.clone());
    a.run(action);
    let ran = a.text();
    if ran == text {
        return (ran.clone(), ran);
    }
    a.save_as("r");
    a.run(MenuAction::Undo);
    assert_eq!(a.text(), text, "{action:?}");
    a.s.editor_mut().select(select);
    let dir = text3_app::recipes::user_dir(a.d.path());
    let source = text3_app::recipes::Source { label: None, dir };
    let entry = text3_app::recipes::list(&[source]).remove(0);
    a.s.start_recipe(&entry);
    for _ in 0..2000 {
        if a.s.recipe_job.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
        a.frame(Vec::new());
    }
    (ran, a.text())
}

/// Format JSON breaks lines as the document does, also when the selection
/// itself says nothing or something else.
#[test]
fn format_json_replays_with_the_documents_line_endings() {
    let (mut ran, mut replayed, mut expected) = (Vec::new(), Vec::new(), Vec::new());
    for (text, json, out) in [
        // A one-line selection in a CRLF file.
        ("x\r\n{\"a\":1}\r\n", "{\"a\":1}", "{\r\n\t\"a\": 1\r\n}"),
        // A CR-only file.
        ("x\r{\"a\":1}\r", "{\"a\":1}", "{\r\t\"a\": 1\r}"),
        // An LF file with one CRLF inside the JSON.
        (
            "x\ny\nz\n{\"a\":1,\r\n\"b\":2}\n",
            "{\"a\":1,\r\n\"b\":2}",
            "{\n\t\"a\": 1,\n\t\"b\": 2\n}",
        ),
    ] {
        let start = text.find(json).unwrap();
        let select = start..start + json.len();
        let (a, b) = action_and_replay(text, select, MenuAction::JsonFormat);
        ran.push(a);
        replayed.push(b);
        expected.push(text.replace(json, out));
    }
    assert_eq!(ran, expected, "the action");
    assert_eq!(replayed, expected, "the replay");
}

/// Every action a recipe can repeat gives the same text when the saved
/// recipe runs on what the action ran on, whatever the line endings.
#[test]
fn each_saveable_action_replays_as_it_ran() {
    use MenuAction as A;
    let lines = "b  \nA\nb\n\tc";
    let encoded = text3_tools::convert::base64_encode("one\ntwo");
    for eol in ["\n", "\r\n", "\r"] {
        for (action, text) in [
            (A::JsonFormat, "{\"b\":1,\n\"a\":[2]}"),
            (A::JsonMinify, "{ \"a\" : 1,\n\"b\": 2 }"),
            (A::SortLines, lines),
            (A::SortLinesDesc, lines),
            (A::UniqueLines, "a\nb\na"),
            (A::TrimTrailing, lines),
            (A::UpperCase, lines),
            (A::LowerCase, lines),
            (A::Base64Encode, lines),
            (A::Base64Decode, encoded.as_str()),
            (A::UrlEncode, lines),
            (A::UrlDecode, "a%20b\nc%0Ad"),
            (A::TimestampUtc, "0"),
            (A::ToLf, lines),
            (A::ToCrLf, lines),
            (A::IndentToSpaces, "\ta\n\t\tb"),
            (A::IndentToTabs, "    a\n        b"),
        ] {
            // Lines around the selection give the document its ending.
            let inner = text.replace('\n', eol);
            let all = format!("x{eol}{inner}{eol}y");
            let start = 1 + eol.len();
            let select = start..start + inner.chars().count();
            let (ran, replayed) = action_and_replay(&all, select, action);
            let unchanged = matches!((action, eol), (A::ToLf, "\n") | (A::ToCrLf, "\r\n"));
            assert_eq!(ran == all, unchanged, "{action:?} {eol:?}");
            assert_eq!(replayed, ran, "{action:?} {eol:?}");
        }
    }
}

#[test]
fn indentation_settings_are_stored_with_format_json() {
    for (spaces, width, step) in [
        (true, 3, r#""indent": 3"#),
        (true, 12, r#""indent": 8"#),
        (false, 4, r#""tabs": true"#),
    ] {
        let mut a = App::new("[1]");
        a.s.settings.insert_spaces = spaces;
        a.s.settings.tab_width = width;
        a.run(MenuAction::JsonFormat);
        a.save_as("f");
        let text = std::fs::read_to_string(a.file("f.t3recipe.json")).unwrap();
        assert!(text.contains(step), "{text}");
    }
}

#[test]
fn only_the_unbroken_run_counts() {
    let mut a = App::new("b\na");
    a.nothing_to_save();
    a.run(MenuAction::SortLines);
    a.run(MenuAction::UpperCase);
    // Changed nothing: not a step. Nor is the caret moving.
    a.run(MenuAction::UpperCase);
    a.s.editor_mut().select(1..2);
    a.save_as("two");
    assert_eq!(a.saved("two.t3recipe.json").steps.len(), 2);
    // Undo removes the last step, redo puts it back.
    a.run(MenuAction::Undo);
    a.save_as("one");
    assert_eq!(a.saved("one.t3recipe.json").steps.len(), 1);
    a.run(MenuAction::Redo);
    a.save_as("both");
    assert_eq!(a.saved("both.t3recipe.json").steps.len(), 2);
    // Typing right after an action is not part of it.
    a.s.editor_mut().execute(Command::Insert("x".into()));
    a.nothing_to_save();
    // An action that cannot be repeated ends the run.
    for action in [
        MenuAction::TimestampLocal,
        MenuAction::InsertUuid,
        MenuAction::XmlFormat,
    ] {
        let text = if action == MenuAction::XmlFormat {
            "<a><b/></a>"
        } else {
            "0"
        };
        let mut a = App::new(text);
        a.s.editor_mut().select(0..0);
        a.run(MenuAction::UrlEncode);
        a.run(MenuAction::UrlDecode);
        a.run(MenuAction::UpperCase);
        a.run(action);
        assert_ne!(a.text(), text, "{action:?}");
        a.nothing_to_save();
    }
    // A failed action is no step and breaks nothing.
    let mut a = App::new("b\na");
    a.run(MenuAction::SortLines);
    a.run(MenuAction::JsonFormat);
    a.save_as("kept");
    assert_eq!(a.saved("kept.t3recipe.json").steps.len(), 1);
}

#[test]
fn another_tab_or_a_reload_has_no_run() {
    let mut a = App::new("");
    let path = a.d.path().join("f.txt");
    std::fs::write(&path, "b\na\n").unwrap();
    a.s.open(&path);
    a.run(MenuAction::SortLines);
    a.run(MenuAction::New);
    a.nothing_to_save();
    a.run(MenuAction::PrevTab);
    a.save_as("mine");
    a.s.revert();
    a.nothing_to_save();
}

#[test]
fn more_than_32_actions_are_not_saved() {
    let mut a = App::new("a");
    for _ in 0..33 {
        a.run(MenuAction::Base64Encode);
    }
    a.run(MenuAction::SaveRecipe);
    assert!(!a.s.palette.open);
    assert_eq!(
        a.status(),
        "Up to 32 actions can be saved. Nothing was saved."
    );
    a.run(MenuAction::Undo);
    a.save_as("thirty-two");
    assert_eq!(a.saved("thirty-two.t3recipe.json").steps.len(), 32);
}

#[test]
fn escape_and_an_empty_name_write_nothing() {
    let mut a = App::new("b\na");
    a.run(MenuAction::SortLines);
    a.save_as("");
    assert!(a.s.palette.open, "no name: the field stays");
    a.frame(Vec::new());
    a.frame(vec![egui::Event::Text("  ".into())]);
    a.frame(vec![key(egui::Key::Enter)]);
    assert!(a.s.palette.open);
    a.frame(Vec::new());
    a.frame(vec![key(egui::Key::Escape)]);
    assert!(!a.s.palette.open);
    assert!(!a.d.path().join("recipes").exists());
    // The editor has the keys again.
    a.frame(Vec::new());
    a.frame(vec![egui::Event::Text("z".into())]);
    assert!(a.text().contains('z'), "{}", a.text());
}

#[test]
fn a_folder_that_cannot_be_written_is_reported() {
    let mut a = App::new("b\na");
    std::fs::write(a.d.path().join("recipes"), "not a folder").unwrap();
    a.run(MenuAction::SortLines);
    a.save_as("r");
    assert!(
        a.status().starts_with("The recipe could not be saved: "),
        "{}",
        a.status()
    );
}

#[test]
fn the_command_is_under_recipes_and_its_field_says_what_is_saved() {
    let mut a = App::new("b\na");
    assert!(menu::tools_contains(MenuAction::SaveRecipe));
    assert!(MenuAction::SaveRecipe.available());
    assert!(a.s.enabled(MenuAction::SaveRecipe), "also with no history");
    a.run(MenuAction::SortLines);
    a.run(MenuAction::UpperCase);
    a.run(MenuAction::SaveRecipe);
    a.frame(Vec::new());
    let shown = a.frame(Vec::new());
    let field = shown
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Recipe name"))
        .unwrap();
    assert_eq!(field.0, shown.focus);
    assert_eq!(
        field.1.description(),
        Some(
            "Steps: Sort Lines, Upper Case. \
             A recipe of yours with the same name is replaced."
        )
    );
}
