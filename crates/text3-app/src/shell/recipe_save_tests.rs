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

/// One shell for many replays, without the frames and the file.
struct Replay {
    s: Shell,
    ctx: egui::Context,
    _d: tempfile::TempDir,
}

impl Replay {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        Self {
            s: shell(d.path()),
            ctx: egui::Context::default(),
            _d: d,
        }
    }

    fn text(&self) -> String {
        self.s.editor().document().text()
    }

    /// Run `actions` on `text[select]` (the whole document when empty),
    /// undo them and run the recipe they make on the same: the text the
    /// actions and the replay made.
    fn run(
        &mut self,
        text: &str,
        select: std::ops::Range<usize>,
        actions: &[MenuAction],
    ) -> (String, String) {
        // Typed over twice, so that no earlier run goes on into this one.
        for new in ["#", text] {
            let len = self.s.editor().document().len_chars();
            self.s.editor_mut().replace_range(0..len, new);
        }
        self.s.editor_mut().select(select.clone());
        let mut changes = 0;
        for &action in actions {
            let was = self.text();
            // Of nothing selected, a case style takes only one word.
            if CASE_STYLES.contains(&action) && self.s.editor().first_selected().is_none() {
                self.s.editor_mut().execute(Command::SelectAll);
            }
            self.s.dispatch(action, &self.ctx);
            changes += usize::from(self.text() != was);
        }
        let ran = self.text();
        if changes == 0 {
            return (ran.clone(), ran);
        }
        let history = &self.s.action_runs[&self.s.ws.active().id];
        let run = history.run(self.s.editor().document());
        let steps: Vec<_> = run.into_iter().map(|a| a.step).collect();
        assert_eq!(steps.len(), changes, "{actions:?} on {text:?}");
        for _ in 0..changes {
            self.s.editor_mut().execute(Command::Undo);
        }
        assert_eq!(self.text(), text, "{actions:?}");
        self.s.editor_mut().select(select);
        let file = recipe::file_text("r", &steps);
        let entry = text3_app::recipes::package_entry(Default::default(), "p", &file);
        self.s.start_recipe(&entry);
        for _ in 0..50_000 {
            if self.s.recipe_job.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_micros(100));
            let ctx = &self.ctx;
            let s = &mut self.s;
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                s.recipe_frame(&c);
            });
            out.textures_delta.clear();
        }
        // The whole document goes through the preview.
        if let Some(r) = self.s.replace_preview.take().and_then(|p| p.recipe) {
            self.s.apply_recipe_result(&r.input, r.after, r.steps);
        }
        (ran, self.text())
    }
}

/// A later step breaks lines as the document does by then, not as it did
/// before the first.
#[test]
fn a_later_step_follows_the_line_endings_the_earlier_ones_left() {
    use MenuAction as A;
    let encoded = text3_tools::convert::base64_encode("{\"a\":1,\r\n\"b\":2}");
    let mut r = Replay::new();
    let (mut ran, mut replayed, mut expected) = (Vec::new(), Vec::new(), Vec::new());
    let mut case = |text: &str, select: std::ops::Range<usize>, first, out: &str| {
        let (a, b) = r.run(text, select, &[first, A::JsonFormat]);
        ran.push(a);
        replayed.push(b);
        expected.push(out.to_owned());
    };
    for (text, first, out) in [
        (
            "{\"a\":1,\r\n\"b\":2}",
            A::ToLf,
            "{\n\t\"a\": 1,\n\t\"b\": 2\n}",
        ),
        (
            "{\"a\":1,\n\"b\":2}",
            A::ToCrLf,
            "{\r\n\t\"a\": 1,\r\n\t\"b\": 2\r\n}",
        ),
        (
            encoded.as_str(),
            A::Base64Decode,
            "{\r\n\t\"a\": 1,\r\n\t\"b\": 2\r\n}",
        ),
    ] {
        case(text, 0..0, first, out);
        case(text, 0..text.chars().count(), first, out);
    }
    // Breaks outside the selection count too: CRLF around and LF inside is
    // a mix, which breaks lines with LF.
    let text = "x\r\n{\"a\":1,\r\n\"b\":2}\r\ny";
    let out = "x\r\n{\n\t\"a\": 1,\n\t\"b\": 2\n}\r\ny";
    case(text, 3..text.chars().count() - 3, A::ToLf, out);
    assert_eq!(ran, expected, "the actions");
    assert_eq!(replayed, expected, "the replay");
}

const CASE_STYLES: [MenuAction; 6] = [
    MenuAction::TitleCase,
    MenuAction::CamelCase,
    MenuAction::PascalCase,
    MenuAction::SnakeCase,
    MenuAction::KebabCase,
    MenuAction::ConstantCase,
];

#[test]
fn a_case_style_on_the_word_at_the_caret_is_no_step() {
    for action in CASE_STYLES {
        let mut a = App::new("one-Two_x three ");
        a.run(MenuAction::TrimTrailing);
        a.s.editor_mut().select(5..5);
        a.run(action);
        a.run(MenuAction::SaveRecipe);
        assert!(!a.s.palette.open, "{action:?}");
    }
}

#[test]
fn join_lines_says_when_there_is_nothing_to_join() {
    let mut a = App::new("a\n  b");
    a.s.editor_mut().select(0..0);
    a.run(MenuAction::JoinLines);
    assert_eq!(a.text(), "a b");
    a.run(MenuAction::JoinLines);
    assert_eq!(
        (a.text().as_str(), a.status()),
        ("a b", "Nothing to change")
    );
    a.run(MenuAction::Undo);
    assert_eq!(a.text(), "a\n  b");
}

const SAVEABLE: [MenuAction; 25] = {
    use MenuAction as A;
    [
        A::JsonFormat,
        A::JsonMinify,
        A::SortLines,
        A::SortLinesDesc,
        A::SortLinesNatural,
        A::SortLinesIgnoringCase,
        A::UniqueLines,
        A::TrimTrailing,
        A::UpperCase,
        A::LowerCase,
        A::TitleCase,
        A::CamelCase,
        A::PascalCase,
        A::SnakeCase,
        A::KebabCase,
        A::ConstantCase,
        A::Base64Encode,
        A::Base64Decode,
        A::UrlEncode,
        A::UrlDecode,
        A::TimestampUtc,
        A::ToLf,
        A::ToCrLf,
        A::IndentToSpaces,
        A::IndentToTabs,
    ]
};

/// An input `action` changes, its lines broken with LF.
fn input_for(action: MenuAction) -> String {
    use MenuAction as A;
    let lines = "b  \nA\nb\n\tc";
    match action {
        A::JsonFormat => "{\"b\":1,\n\"a\":[2]}".into(),
        A::JsonMinify => "{ \"a\" : 1,\n\"b\": 2 }".into(),
        A::UniqueLines => "a\nb\na".into(),
        A::Base64Decode => text3_tools::convert::base64_encode("one\ntwo"),
        A::UrlDecode => "a%20b\nc%0Ad".into(),
        A::TimestampUtc => "0".into(),
        A::IndentToSpaces => "\ta\n\t\tb".into(),
        A::IndentToTabs => "    a\n        b".into(),
        _ => lines.into(),
    }
}

/// JSON that `first` changes or leaves as JSON, so that a JSON step after
/// it has something to do.
fn json_for(first: MenuAction) -> String {
    use MenuAction as A;
    let json = "{\"b\": \"x\",\n\"a\": [2]}";
    let crlf = json.replace('\n', "\r\n");
    match first {
        A::Base64Decode => text3_tools::convert::base64_encode(&crlf),
        A::UrlDecode => text3_tools::convert::url_encode(&crlf),
        A::TimestampUtc => "0".into(),
        A::TrimTrailing => "{\"a\": 1,  \n\"b\": 2}".into(),
        A::IndentToSpaces => "{\n\t\"a\": 1}".into(),
        A::IndentToTabs => "{\n    \"a\": 1}".into(),
        _ => json.into(),
    }
}

/// `inner` with `eol` breaks, as the whole document and as a selection
/// with lines around it: the replay matches in both.
fn replays(r: &mut Replay, inner: &str, eol: &str, actions: &[MenuAction]) {
    let inner = inner.replace('\n', eol);
    let (ran, replayed) = r.run(&inner, 0..0, actions);
    assert_eq!(replayed, ran, "{actions:?} {eol:?}, whole document");
    let all = format!("x{eol}{inner}{eol}y");
    let start = 1 + eol.len();
    let select = start..start + inner.chars().count();
    let (ran, replayed) = r.run(&all, select, actions);
    assert_eq!(replayed, ran, "{actions:?} {eol:?}, selection");
}

/// Every action a recipe can repeat gives the same text when the saved
/// recipe runs on what the action ran on, whatever the line endings.
#[test]
fn each_saveable_action_replays_as_it_ran() {
    use MenuAction as A;
    let mut r = Replay::new();
    for eol in ["\n", "\r\n", "\r"] {
        for action in SAVEABLE {
            let input = input_for(action);
            let inner = input.replace('\n', eol);
            let (ran, _) = r.run(&inner, 0..0, &[action]);
            // A conversion to the ending the text has does nothing.
            let unchanged = matches!((action, eol), (A::ToLf, "\n") | (A::ToCrLf, "\r\n"));
            assert_eq!(ran == inner, unchanged, "{action:?} {eol:?}");
            replays(&mut r, &input, eol, &[action]);
        }
    }
}

/// Every ordered pair of them, each on an input for its first and on JSON.
#[test]
fn every_pair_of_saveable_actions_replays_as_it_ran() {
    let mut r = Replay::new();
    for eol in ["\n", "\r\n", "\r"] {
        for first in SAVEABLE {
            for second in SAVEABLE {
                for input in [input_for(first), json_for(first)] {
                    replays(&mut r, &input, eol, &[first, second]);
                }
            }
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
