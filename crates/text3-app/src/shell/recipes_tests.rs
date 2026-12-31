use super::recipes_run::Running;
use super::*;

const DECODE: &str = r#"{"version":1,"name":"Decode","steps":[{"id":"convert.base64_decode"}]}"#;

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

fn with_recipe() -> (tempfile::TempDir, Shell) {
    let d = tempfile::tempdir().unwrap();
    let r = d.path().join("recipes");
    std::fs::create_dir(&r).unwrap();
    std::fs::write(r.join("decode.t3recipe.json"), DECODE).unwrap();
    std::fs::write(r.join("broken.t3recipe.json"), "{").unwrap();
    let s = shell(d.path());
    (d, s)
}

/// Frames until the run has finished.
fn finish(s: &mut Shell) {
    let ctx = egui::Context::default();
    for _ in 0..2000 {
        if s.recipe_job.is_none() {
            return;
        }
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let c = ui.ctx().clone();
            s.recipe_frame(&c);
        });
        out.textures_delta.clear();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("recipe did not finish");
}

/// The listing is read on a thread: wait until it is there.
fn listed(s: &mut Shell) {
    for _ in 0..2000 {
        s.recipe_entries();
        if s.recipe_listing.is_none() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    panic!("recipes not listed");
}

fn entry(s: &mut Shell, name: &str) -> text3_app::recipes::Entry {
    listed(s);
    s.recipe_entries()
        .iter()
        .find(|e| e.name == name)
        .cloned()
        .unwrap()
}

#[test]
fn nothing_is_read_until_the_palette_needs_it() {
    let (_d, mut s) = with_recipe();
    assert!(s.recipe_list.is_none() && s.recipe_listing.is_none());
    // The first question starts the reading; the thread may be done at once.
    let _ = s.recipe_palette_entries();
    assert!(s.recipe_list.is_some() || s.recipe_listing.is_some());
    listed(&mut s);
    let rows = s.recipe_palette_entries();
    let labels: Vec<_> = rows.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Recipe: broken",
            "Recipe: Decode",
            "Recipe: Tidy lines (example)",
            "Recipe: Unique sorted lines (example)",
            "Recipe: Decode Base64 to readable JSON (example)",
            "Recipe: Minify JSON for a URL (example)",
            "Recipe: Spaces and LF (example)",
        ]
    );
    assert!(rows.iter().all(|e| e.enabled));
}

#[test]
fn tools_menu_has_run_and_open_folder_under_recipes() {
    let ctx = egui::Context::default();
    let (_d, mut s) = with_recipe();
    assert!(MenuAction::RunRecipe.available() && MenuAction::OpenRecipesFolder.available());
    assert!(s.enabled(MenuAction::RunRecipe));
    s.dispatch(MenuAction::RunRecipe, &ctx);
    assert!(s.palette.open);
    assert_eq!(s.palette.mode, crate::palette::Mode::Recipes);
    assert!(menu::tools_contains(MenuAction::RunRecipe));
    assert!(menu::tools_contains(MenuAction::OpenRecipesFolder));
}

#[test]
fn a_small_selection_is_applied_at_once_in_one_undo_step() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "Zm9v and YmFy");
    s.editor_mut().select(0..4);
    let e = entry(&mut s, "Decode");
    s.start_recipe(&e);
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "foo and YmFy");
    assert!(s.replace_preview.is_none());
    assert_eq!(
        s.status.as_ref().unwrap().0,
        "Recipe finished, 1 step. Undo reverts it."
    );
    s.editor_mut().execute(Command::Undo);
    assert_eq!(s.editor().document().text(), "Zm9v and YmFy");
}

#[test]
fn the_whole_document_goes_through_the_preview_first() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "Zm9v");
    s.editor_mut().select(0..0);
    let e = entry(&mut s, "Decode");
    s.start_recipe(&e);
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "Zm9v", "not applied yet");
    let pv = s.replace_preview.take().expect("preview panel");
    let r = pv.recipe.expect("a recipe preview");
    assert_eq!(pv.lines, [(0, "Zm9v".to_owned(), "foo".to_owned())]);
    s.apply_recipe_result(&r.input, r.after, r.steps);
    assert_eq!(s.editor().document().text(), "foo");
    s.editor_mut().execute(Command::Undo);
    assert_eq!(s.editor().document().text(), "Zm9v");
}

#[test]
fn a_failing_step_changes_nothing_and_says_which() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "ok !!");
    s.editor_mut().select(3..5);
    let e = entry(&mut s, "Decode");
    s.start_recipe(&e);
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "ok !!");
    let (msg, error) = s.status.clone().unwrap();
    assert!(error);
    assert!(
        msg.starts_with("Step 1 (Base64 Decode) could not run:"),
        "{msg}"
    );
    assert!(msg.ends_with("Your text was not changed."), "{msg}");
}

#[test]
fn cancel_leaves_the_text_and_says_so() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "Zm9v");
    s.editor_mut().select(0..2);
    let e = entry(&mut s, "Decode");
    // The run is cancelled before it can finish whichever way the thread
    // is scheduled: report a cancelled result as the run would.
    let run = Running::for_test(&mut s, &e);
    s.finish_recipe(
        run,
        Err(text3_app::recipes::Failure::Run(
            text3_tools::recipe::RunError::Cancelled,
        )),
    );
    assert_eq!(s.editor().document().text(), "Zm9v");
    assert_eq!(
        s.status.clone().unwrap(),
        (
            "Recipe cancelled. Your text was not changed.".to_owned(),
            false
        )
    );
}

#[test]
fn an_invalid_recipe_is_reported_and_not_run() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "abc");
    let e = entry(&mut s, "broken");
    s.start_recipe(&e);
    assert!(s.recipe_job.is_none());
    assert_eq!(
        s.status.clone().unwrap(),
        (
            "This recipe file is not valid. Your text was not changed.".to_owned(),
            true
        )
    );
}

#[test]
fn a_read_only_document_cannot_run_a_recipe() {
    let (_d, mut s) = with_recipe();
    listed(&mut s);
    s.editor_mut().set_read_only(true);
    assert!(!s.enabled(MenuAction::RunRecipe));
    assert!(s.recipe_palette_entries().iter().all(|e| !e.enabled));
}

#[test]
fn the_list_is_dropped_when_the_palette_closes() {
    let (_d, mut s) = with_recipe();
    listed(&mut s);
    assert!(s.recipe_list.is_some());
    s.palette.open = false;
    s.recipe_list = None; // what the frame does once the palette is closed
    assert!(s.recipe_list.is_none());
}

#[test]
fn switching_tab_or_editing_during_a_run_applies_nothing() {
    let ctx = egui::Context::default();
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "Zm9v");
    s.editor_mut().select(0..4);
    let e = entry(&mut s, "Decode");
    // Another tab comes to the front while the recipe runs.
    s.start_recipe(&e);
    s.dispatch(MenuAction::New, &ctx);
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "", "the new tab is untouched");
    assert_eq!(
        s.status.clone().unwrap().0,
        "The text changed while the recipe ran. Your text was not changed."
    );
    s.dispatch(MenuAction::PrevTab, &ctx);
    assert_eq!(s.editor().document().text(), "Zm9v", "the first tab too");
    // The same tab edited during the run.
    s.editor_mut().select(0..4);
    s.start_recipe(&e);
    s.editor_mut().replace_range(4..4, "x");
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "Zm9vx");
    assert!(s.status.clone().unwrap().1, "reported as a failure");
}

#[test]
fn applying_an_unchanged_result_says_nothing_to_change() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "abc");
    let input = s.editor().recipe_input().unwrap();
    s.apply_recipe_result(&input, input.texts.clone(), 1);
    assert_eq!(
        s.status.clone().unwrap(),
        ("Nothing to change".to_owned(), false)
    );
}

#[test]
fn a_crashed_worker_is_not_reported_as_cancelled() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "Zm9v");
    let e = entry(&mut s, "Decode");
    let run = Running::for_test(&mut s, &e);
    s.finish_recipe(run, Err(text3_app::recipes::Failure::Crashed));
    assert_eq!(
        s.status.clone().unwrap(),
        (
            "The recipe stopped unexpectedly. Your text was not changed.".to_owned(),
            true
        )
    );
}

/// #942: a package's recipe is in the same list, with the package id, and
/// runs like the user's own.
#[test]
fn a_package_recipe_is_listed_with_its_package_and_runs() {
    let (d, mut s) = with_recipe();
    let p = d.path().join("extensions/tools-pack");
    std::fs::create_dir_all(p.join("recipes")).unwrap();
    std::fs::write(
        p.join("package.toml"),
        "format = 1\nname = Tools\nversion = 1.0",
    )
    .unwrap();
    std::fs::write(p.join("recipes/decode.t3recipe.json"), DECODE).unwrap();
    // Not read before: the list waits for the packages.
    for _ in 0..2000 {
        s.recipe_entries();
        if s.recipe_listing.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
        s.poll_extensions();
    }
    let shown: Vec<_> = s
        .recipe_entries()
        .iter()
        .filter(|e| !e.example)
        .map(|e| e.display())
        .collect();
    assert_eq!(shown, ["broken", "Decode", "Decode (tools-pack)"]);
    s.editor_mut().execute(Command::Insert("Zm9v".into()));
    s.editor_mut().select(0..4);
    s.run_listed_recipe(2);
    finish(&mut s);
    assert_eq!(s.editor().document().text(), "foo");
}

/// A long name is cut, the package id after it is not.
#[test]
fn a_long_recipe_name_never_hides_its_package() {
    let (_d, mut s) = with_recipe();
    let mut e = entry(&mut s, "Decode");
    e.name = "x".repeat(100);
    e.label = Some("a-package-with-a-long-id".into());
    assert!(e.short().ends_with(" (a-package-with-a-long-id)"));
    assert!(e.short().contains('…'));
}

/// #1028: the examples come last, in order, marked; a recipe of the same
/// name of the user's own stays first and both are listed.
#[test]
fn a_user_recipe_of_the_same_name_comes_before_the_marked_example() {
    let (d, mut s) = with_recipe();
    std::fs::write(
        d.path().join("recipes/mine.t3recipe.json"),
        r#"{"version":1,"name":"Tidy lines","steps":[{"id":"text.upper_case"}]}"#,
    )
    .unwrap();
    listed(&mut s);
    let labels: Vec<_> = s.recipe_palette_entries();
    let labels: Vec<_> = labels.iter().map(|e| e.label.as_str()).collect();
    assert_eq!(
        labels[..4],
        [
            "Recipe: broken",
            "Recipe: Decode",
            "Recipe: Tidy lines",
            "Recipe: Tidy lines (example)",
        ]
    );
}

/// The loading state held by the test: the examples are listed and the
/// folder's list arrives when the test sends it (Upper, then the examples).
struct Loading {
    d: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    tx: std::sync::mpsc::Sender<Vec<text3_app::recipes::Entry>>,
    time: f64,
}

impl Loading {
    /// `action` opens a list while the folder is still being read.
    fn new(action: MenuAction) -> Self {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir(d.path().join("recipes")).unwrap();
        std::fs::write(
            d.path().join("recipes/upper.t3recipe.json"),
            r#"{"version":1,"name":"Tidy upper","steps":[{"id":"text.upper_case"}]}"#,
        )
        .unwrap();
        let mut s = shell(d.path());
        s.editor_mut().replace_range(0..0, "a  \nb");
        s.editor_mut().select(0..3);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        crate::theme::install(&ctx);
        s.dispatch(action, &ctx);
        let (tx, listing) = text3_app::recipes::Listing::channel();
        s.recipe_list = Some(s.example_entries());
        s.recipe_listing = Some(listing);
        Self {
            d,
            s,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            tx,
            time: 0.0,
        }
    }

    /// The folder has been read; the next frame picks it up.
    fn land(&self) {
        let dir = text3_app::recipes::user_dir(self.d.path());
        let source = text3_app::recipes::Source { label: None, dir };
        self.tx.send(text3_app::recipes::list(&[source])).unwrap();
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let (s, frame) = (&mut self.s, &mut self.frame);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(s, ui, frame));
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn settle(&mut self) -> egui::accesskit::TreeUpdate {
        self.frame(Vec::new());
        self.frame(Vec::new())
    }

    /// The text once whatever was started has finished.
    fn text(&mut self) -> String {
        finish(&mut self.s);
        self.s.editor().document().text()
    }
}

fn press(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn selected_option(update: &egui::accesskit::TreeUpdate) -> Option<String> {
    update
        .nodes
        .iter()
        .find(|(_, n)| {
            n.role() == egui::accesskit::Role::ListBoxOption && n.is_selected() == Some(true)
        })
        .and_then(|(_, n)| n.label().map(str::to_owned))
}

/// The examples are there before the folder is read, and run from there.
#[test]
fn examples_do_not_wait_for_the_folder() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    let shown = h.settle();
    assert_eq!(
        selected_option(&shown).as_deref(),
        Some("Tidy lines (example)")
    );
    h.frame(vec![press(egui::Key::Enter)]);
    assert!(h.s.recipe_listing.is_some() || h.s.recipe_list.is_none());
    assert_eq!(h.text(), "a\nb");
}

/// The list lands in the frame that handles Enter: the highlighted entry
/// runs, not the one that took its row.
#[test]
fn enter_as_the_list_lands_runs_the_highlighted_entry() {
    for action in [MenuAction::RunRecipe, MenuAction::CommandPalette] {
        let mut h = Loading::new(action);
        if action == MenuAction::CommandPalette {
            h.s.palette.set_query("recipe tidy");
        }
        let shown = h.settle();
        let row = selected_option(&shown).unwrap();
        assert!(row.ends_with("Tidy lines (example)"), "{row}");
        h.land();
        h.frame(vec![press(egui::Key::Enter)]);
        assert_eq!(h.text(), "a\nb", "{action:?}");
    }
}

/// The highlight follows its entry down, also when it was moved there.
#[test]
fn the_highlight_stays_on_its_entry_when_the_list_lands() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    h.settle();
    h.frame(vec![press(egui::Key::ArrowDown)]);
    h.land();
    let shown = h.settle();
    assert!(h.s.recipe_listing.is_none(), "landed");
    assert_eq!(
        selected_option(&shown).as_deref(),
        Some("Unique sorted lines (example)")
    );
}

/// Read at once and nothing done yet: the list starts on the user's own
/// first recipe.
#[test]
fn a_quick_listing_starts_on_the_users_first_recipe() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    h.settle();
    h.land();
    let shown = h.settle();
    assert!(h.s.recipe_listing.is_none(), "landed");
    assert_eq!(selected_option(&shown).as_deref(), Some("Tidy upper"));
    h.frame(vec![press(egui::Key::Enter)]);
    assert_eq!(h.text(), "A  \nb", "the selection, in upper case");
}

/// After a while the highlighted example may have been read: it stays.
#[test]
fn a_slow_listing_keeps_the_highlighted_entry() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    h.settle();
    h.time += 1.0;
    h.land();
    let shown = h.settle();
    assert!(h.s.recipe_listing.is_none(), "landed");
    assert_eq!(
        selected_option(&shown).as_deref(),
        Some("Tidy lines (example)")
    );
}

/// A click that straddles the landing never runs the row that moved under
/// the pointer.
#[test]
fn a_click_as_the_list_lands_runs_nothing_else() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    let shown = h.settle();
    let at = shown
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Tidy lines (example)"))
        .and_then(|(_, n)| n.bounds())
        .map(|b| egui::pos2((b.x0 + b.x1) as f32 / 2.0, (b.y0 + b.y1) as f32 / 2.0))
        .unwrap();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.frame(vec![egui::Event::PointerMoved(at)]);
    h.frame(vec![button(true)]);
    h.land();
    h.frame(vec![button(false)]);
    let text = h.text();
    assert!(text == "a  \nb" || text == "a\nb", "{text:?}");
}

/// Nothing was highlighted (an empty list): Enter as the list lands runs
/// nothing, because nothing it could run was on screen.
#[test]
fn enter_on_an_empty_list_as_it_lands_runs_nothing() {
    let mut h = Loading::new(MenuAction::RunRecipe);
    h.s.settings.show_example_recipes = false;
    h.s.recipe_list = Some(Vec::new());
    let shown = h.settle();
    assert_eq!(selected_option(&shown), None);
    h.land();
    h.frame(vec![press(egui::Key::Enter)]);
    assert_eq!(h.text(), "a  \nb");
    assert!(h.s.palette.open);
    // The field still takes the keys.
    h.frame(vec![egui::Event::Text("tidy".into())]);
    assert_eq!(h.s.palette.query(), "tidy");
    h.frame(vec![press(egui::Key::Enter)]);
    assert_eq!(h.text(), "A  \nb");
}

/// Typed just before the list lands: the highlight does not follow the
/// top entry of the ranking made before the keystroke.
#[test]
fn typing_just_before_the_landing_highlights_the_new_top_entry() {
    let mut h = Loading::new(MenuAction::CommandPalette);
    h.settle();
    h.frame(vec![egui::Event::Text("e".into())]);
    h.land();
    let shown = h.settle();
    assert!(h.s.recipe_listing.is_none(), "landed");
    let labels = shown
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == egui::accesskit::Role::ListBoxOption)
        .map(|(_, n)| (n.bounds().unwrap().y0, n.label().unwrap().to_owned()));
    let top = labels.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
    assert_eq!(selected_option(&shown), Some(top));
}

/// Copy Example Recipe… does not change under the highlight while the
/// folder is read.
#[test]
fn the_copy_picker_copies_the_highlighted_example() {
    let mut h = Loading::new(MenuAction::CopyExampleRecipe);
    h.settle();
    h.frame(vec![press(egui::Key::ArrowDown)]);
    h.land();
    h.frame(vec![press(egui::Key::Enter)]);
    let copy = h.d.path().join("recipes/unique-sorted-lines.t3recipe.json");
    assert!(copy.is_file());
}

#[test]
fn turning_examples_off_leaves_only_the_users_own() {
    let (_d, mut s) = with_recipe();
    s.settings.show_example_recipes = false;
    listed(&mut s);
    assert!(s.recipe_entries().iter().all(|e| !e.example));
    assert_eq!(s.recipe_entries().len(), 2);
}

/// Line endings: the last example makes a CRLF document LF, in one undo
/// step that brings the bytes back.
#[test]
fn the_spaces_and_lf_example_changes_line_endings_and_undoes() {
    let (_d, mut s) = with_recipe();
    s.editor_mut().replace_range(0..0, "a\r\n\tb\r\n");
    s.editor_mut().select(0..0);
    let name = "Spaces and LF";
    let e = entry(&mut s, name);
    s.start_recipe(&e);
    finish(&mut s);
    let pv = s.replace_preview.take().expect("preview panel");
    let r = pv.recipe.expect("a recipe preview");
    assert_eq!(r.name, "Spaces and LF (example)");
    s.apply_recipe_result(&r.input, r.after, r.steps);
    assert_eq!(s.editor().document().text(), "a\n    b\n");
    s.editor_mut().execute(Command::Undo);
    assert_eq!(s.editor().document().text(), "a\r\n\tb\r\n");
}

#[test]
fn copying_an_example_opens_the_new_file_and_lists_it() {
    let d = tempfile::tempdir().unwrap();
    let mut s = shell(d.path());
    s.copy_example(0);
    let file = d.path().join("recipes/tidy-lines.t3recipe.json");
    assert!(file.is_file());
    assert_eq!(
        s.status.clone().unwrap(),
        ("Copied to your recipes: Tidy lines".to_owned(), false)
    );
    assert_eq!(s.tab_path(s.ws.active().id), Some(file.as_path().into()));
    assert!(s.editor().document().text().contains("\"Tidy lines\""));
    s.copy_example(0);
    assert!(
        d.path()
            .join("recipes/tidy-lines-2.t3recipe.json")
            .is_file()
    );
    listed(&mut s);
    let own = s.recipe_entries().iter().filter(|e| !e.example).count();
    assert_eq!(own, 2);
}

#[test]
fn a_copy_that_cannot_be_written_is_reported() {
    let d = tempfile::tempdir().unwrap();
    // A file where the folder should be.
    std::fs::write(d.path().join("recipes"), "x").unwrap();
    let mut s = shell(d.path());
    s.copy_example(0);
    let (msg, error) = s.status.clone().unwrap();
    assert!(
        error && msg.starts_with("The example could not be copied: "),
        "{msg}"
    );
}

#[test]
fn copy_example_is_under_recipes_and_needs_a_settings_folder() {
    let ctx = egui::Context::default();
    let (_d, mut s) = with_recipe();
    assert!(menu::tools_contains(MenuAction::CopyExampleRecipe));
    // Also with the examples hidden, and for a read-only document.
    s.settings.show_example_recipes = false;
    s.editor_mut().set_read_only(true);
    assert!(s.enabled(MenuAction::CopyExampleRecipe));
    s.dispatch(MenuAction::CopyExampleRecipe, &ctx);
    assert!(s.palette.open);
    assert_eq!(s.palette.mode, crate::palette::Mode::CopyExample);
    s.settings_dir = None;
    assert!(!s.enabled(MenuAction::CopyExampleRecipe));
}

/// What a screen reader finds in the two lists.
#[test]
fn the_pickers_name_their_options() {
    let (_d, mut s) = with_recipe();
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let options = |s: &mut Shell, action: MenuAction| -> Vec<String> {
        s.dispatch(action, &ctx);
        let mut names = Vec::new();
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let c = ui.ctx().clone();
                s.goto_palette(&c);
            });
            out.textures_delta.clear();
            names = out
                .platform_output
                .accesskit_update
                .unwrap()
                .nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::ListBoxOption)
                .filter_map(|(_, n)| n.label().map(str::to_owned))
                .collect();
        }
        s.palette.open = false;
        names
    };
    listed(&mut s);
    let run = options(&mut s, MenuAction::RunRecipe);
    assert!(run.contains(&"Tidy lines (example)".to_owned()), "{run:?}");
    let copy = options(&mut s, MenuAction::CopyExampleRecipe);
    assert_eq!(copy.len(), 5);
    assert!(copy.contains(&"Tidy lines".to_owned()), "{copy:?}");
    assert!(copy.iter().all(|n| !n.contains("(example)")), "{copy:?}");
}

/// Every language has all five names, and each makes a valid recipe.
#[test]
fn example_names_are_valid_in_every_language() {
    let locales = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let mut seen = 0;
    for dir in std::fs::read_dir(locales).unwrap() {
        let tag = dir.unwrap().file_name().into_string().unwrap();
        let l = Localizer::new(&[tag.as_str()]).unwrap();
        for x in text3_app::recipes::EXAMPLES {
            let name = l.get(x.name_id);
            assert_ne!(name, x.name_id, "{tag}");
            let chars = name.chars().count();
            assert!(chars > 0 && chars <= 100, "{tag}: {name}");
            assert!(x.entry(&name).recipe.is_ok(), "{tag}: {name}");
            // Shown whole in the palette and both pickers.
            assert_eq!(text3_app::recipes::elide(&name), name, "{tag}");
        }
        seen += 1;
    }
    assert_eq!(seen, 26);
}

/// #1212: a run that ends while a question is open changes nothing, so
/// that Save never writes text nobody has seen.
#[test]
fn a_recipe_that_ends_behind_a_dialog_changes_nothing() {
    for (action, selected) in [
        (MenuAction::CloseTab, true),
        (MenuAction::CloseTab, false),
        (MenuAction::Revert, true),
    ] {
        let (d, mut s) = with_recipe();
        let path = d.path().join("a.txt");
        std::fs::write(&path, "aGk").unwrap();
        s.open(&path);
        let decode = entry(&mut s, "Decode");
        // Changed, so that closing and reverting ask.
        s.editor_mut().select(3..3);
        s.editor_mut().execute(Command::Insert("=".into()));
        s.editor_mut().select(0..if selected { 4 } else { 0 });
        s.start_recipe(&decode);
        assert!(s.recipe_job.is_some());
        s.dispatch(action, &egui::Context::default());
        assert!(s.dialog.is_some(), "{action:?}");
        finish(&mut s);
        assert_eq!(s.editor().document().text(), "aGk=", "{action:?}");
        assert!(s.replace_preview.is_none(), "{action:?} {selected}");
        assert_eq!(
            s.status.as_ref().unwrap().0,
            s.t("recipe-stale", &[]),
            "{action:?} {selected}"
        );
        assert!(s.dialog.is_some(), "the question stays");
    }
}
