use super::*;
use egui::accesskit::Role;

fn key(k: egui::Key) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

struct H {
    s: Shell,
    ctx: egui::Context,
    t: f64,
}

impl H {
    fn frame(&mut self, events: Vec<egui::Event>) -> egui::accesskit::TreeUpdate {
        self.t += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            time: Some(self.t),
            events,
            ..Default::default()
        };
        let s = &mut self.s;
        let mut out = self.ctx.run_ui(input, |ui| {
            s.sidebar_panel(ui);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    /// Frames until the listings are in.
    fn settle(&mut self) -> egui::accesskit::TreeUpdate {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            self.frame(Vec::new());
            let busy = self
                .s
                .sidebar
                .tree
                .dirs
                .values()
                .any(|d| matches!(d, text3_app::foldertree::Dir::Loading { .. }));
            if !busy {
                return self.frame(Vec::new());
            }
            assert!(std::time::Instant::now() < deadline, "listing");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

fn item<'a>(u: &'a egui::accesskit::TreeUpdate, name: &str) -> Option<&'a egui::accesskit::Node> {
    u.nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TreeItem && n.label() == Some(name))
        .map(|(_, n)| n)
}

/// The sidebar is a tree with named items (level, expanded, selected),
/// driven from the keyboard; Enter opens a file, Escape leaves.
#[test]
fn keyboard_and_accessibility() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("src")).unwrap();
    std::fs::write(d.path().join("src/main.rs"), "fn main() {}\n").unwrap();
    std::fs::write(d.path().join("README.md"), "# hi\n").unwrap();
    let settings = Settings {
        sidebar_open: true,
        project_folder: Some(d.path().to_path_buf()),
        ..Settings::default()
    };
    let s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        settings,
        None,
    );
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut h = H { s, ctx, t: 0.0 };
    let u = h.settle();
    let tree = u
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Tree)
        .map(|(_, n)| n)
        .expect("a tree");
    let folder = d.path().file_name().unwrap().to_string_lossy().into_owned();
    assert_eq!(
        tree.label(),
        Some(format!("Folder sidebar: {folder}").as_str())
    );
    let src = item(&u, "src").expect("src row");
    assert_eq!(src.level(), Some(1));
    assert_eq!(src.is_expanded(), Some(false));
    assert!(item(&u, "README.md").is_some());
    // Focus the tree: the first row (src) is selected.
    h.s.sidebar.focus = true;
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    assert_eq!(item(&u, "src").unwrap().is_selected(), Some(true));
    // Right expands src; then its child is one level deeper.
    h.frame(vec![key(egui::Key::ArrowRight)]);
    let u = h.settle();
    assert_eq!(item(&u, "src").unwrap().is_expanded(), Some(true));
    assert_eq!(item(&u, "main.rs").unwrap().level(), Some(2));
    // Right again goes to the first child, Left back to the parent.
    h.frame(vec![key(egui::Key::ArrowRight)]);
    let u = h.frame(Vec::new());
    assert_eq!(item(&u, "main.rs").unwrap().is_selected(), Some(true));
    h.frame(vec![key(egui::Key::ArrowLeft)]);
    let u = h.frame(Vec::new());
    assert_eq!(item(&u, "src").unwrap().is_selected(), Some(true));
    // Down twice: README.md (after main.rs); Enter opens it.
    h.frame(vec![key(egui::Key::ArrowDown)]);
    h.frame(vec![key(egui::Key::ArrowDown)]);
    h.frame(vec![key(egui::Key::Enter)]);
    assert!(
        h.s.editor()
            .file()
            .is_some_and(|f| f.path.ends_with("README.md")),
        "Enter opens the file"
    );
    // Escape from the tree goes back to the editor, the sidebar stays.
    h.s.sidebar.focus = true;
    h.frame(Vec::new());
    h.frame(vec![key(egui::Key::Escape)]);
    assert!(h.s.settings.sidebar_open);
    assert_ne!(
        h.ctx.memory(|m| m.focused()),
        Some(crate::sidebar::tree_id())
    );
}

/// Without a folder: the empty state with Open Folder… (no listing).
#[test]
fn empty_state() {
    let settings = Settings {
        sidebar_open: true,
        ..Settings::default()
    };
    let s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        settings,
        None,
    );
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut h = H { s, ctx, t: 0.0 };
    h.frame(Vec::new());
    let u = h.frame(Vec::new());
    let has = |text: &str| {
        u.nodes
            .iter()
            .any(|(_, n)| n.label() == Some(text) || n.value() == Some(text))
    };
    assert!(has("No folder open"));
    assert!(has("Open Folder…"));
    assert!(h.s.sidebar.tree.dirs.is_empty());
}

// ---- File operations (#928) ----

use std::path::{Path, PathBuf};

thread_local! {
    /// The folder the fake trash moves items into.
    static BIN: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// A trash that moves into a temporary folder, so tests never touch the
/// real one.
fn fake_trash(p: &Path) -> std::io::Result<()> {
    let bin = BIN.with(|b| b.borrow().clone()).expect("a test bin");
    std::fs::rename(p, bin.join(p.file_name().unwrap()))
}

fn failing_trash(_: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("the Trash is full"))
}

/// A project with `sub ä/inner.txt`, `a b.txt`, `z.txt`, and a bin.
struct Proj {
    _d: tempfile::TempDir,
    root: PathBuf,
    bin: PathBuf,
    h: H,
}

fn proj() -> Proj {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("projekti ö");
    std::fs::create_dir_all(root.join("sub ä")).unwrap();
    std::fs::write(root.join("sub ä/inner.txt"), "inner\r\n").unwrap();
    std::fs::write(root.join("a b.txt"), "a\r\n").unwrap();
    std::fs::write(root.join("z.txt"), "z\n").unwrap();
    let bin = d.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    BIN.with(|b| *b.borrow_mut() = Some(bin.clone()));
    let settings = Settings {
        sidebar_open: true,
        project_folder: Some(root.clone()),
        ..Settings::default()
    };
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        settings,
        None,
    );
    s.trash = fake_trash;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut h = H { s, ctx, t: 0.0 };
    h.settle();
    Proj {
        _d: d,
        root,
        bin,
        h,
    }
}

fn names(p: &Proj) -> Vec<String> {
    p.h.s
        .sidebar
        .tree
        .rows(100.0, 0.3)
        .iter()
        .filter_map(|r| r.entry().map(|e| e.name.clone()))
        .collect()
}

fn type_in_field(p: &mut Proj, text: &str) {
    p.h.frame(Vec::new());
    p.h.s.sidebar.edit.as_mut().expect("a name field").text = text.to_owned();
    p.h.frame(Vec::new());
    p.h.frame(vec![key(egui::Key::Enter)]);
}

fn status(p: &Proj) -> String {
    p.h.s.status.clone().map(|s| s.0).unwrap_or_default()
}

#[test]
fn f2_renames_in_place_and_open_tabs_follow_with_their_edits() {
    let mut p = proj();
    let a = p.root.join("a b.txt");
    p.h.s.open(&a);
    p.h.s
        .editor_mut()
        .execute(text3_app::Command::Insert("unsaved ".into()));
    p.h.s.sidebar.tree.selected = Some(a.clone());
    p.h.s.sidebar.focus = true;
    p.h.frame(Vec::new());
    let u = p.h.frame(vec![key(egui::Key::F2)]);
    let field = u
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::TextInput && n.label() == Some("Name"))
        .expect("a text field named Name");
    let _ = field;
    type_in_field(&mut p, "ä ö nimi.txt");
    assert!(p.h.s.sidebar.edit.is_none(), "committed: {}", status(&p));
    assert!(!a.exists());
    let b = p.root.join("ä ö nimi.txt");
    assert_eq!(std::fs::read(&b).unwrap(), b"a\r\n", "bytes untouched");
    // The tab follows, edits and all; saving writes the new path only.
    let f = p.h.s.editor().file().unwrap().path.clone();
    assert_eq!(f, b);
    assert!(p.h.s.editor().document().is_dirty());
    let outcome = p.h.s.editor_mut().save();
    assert!(
        matches!(outcome, text3_app::SaveOutcome::Saved),
        "{outcome:?}"
    );
    assert!(!a.exists());
    assert_eq!(std::fs::read(&b).unwrap(), b"unsaved a\r\n");
    assert!(names(&p).contains(&"ä ö nimi.txt".to_owned()));
    assert!(!names(&p).contains(&"a b.txt".to_owned()));
    assert_eq!(p.h.s.sidebar.tree.selected, Some(b));
    assert!(status(&p).contains("ä ö nimi.txt"), "{}", status(&p));
}

#[test]
fn a_name_that_exists_is_refused_with_the_reason_and_nothing_changes() {
    let mut p = proj();
    let a = p.root.join("a b.txt");
    p.h.s.sidebar.begin_rename(&a, false);
    type_in_field(&mut p, "z.txt");
    let e = p.h.s.sidebar.edit.as_ref().expect("the field stays open");
    assert_eq!(e.error.as_deref(), Some("z.txt already exists here."));
    assert_eq!(std::fs::read(&a).unwrap(), b"a\r\n");
    assert_eq!(std::fs::read(p.root.join("z.txt")).unwrap(), b"z\n");
    // The reason is in the tree for screen readers too.
    let u = p.h.frame(Vec::new());
    assert!(u.nodes.iter().any(|(_, n)| {
        n.label()
            .or(n.value())
            .is_some_and(|t| t.contains("z.txt already exists here."))
    }));
    // Escape leaves everything as it was.
    p.h.frame(vec![key(egui::Key::Escape)]);
    p.h.frame(Vec::new());
    assert!(p.h.s.sidebar.edit.is_none());
    assert!(a.exists());
}

#[test]
fn bad_and_outside_names_are_refused() {
    let mut p = proj();
    let a = p.root.join("a b.txt");
    for (text, want) in [
        ("x:y", "A name cannot be empty or contain"),
        ("", "A name cannot be empty or contain"),
        ("../x.txt", "That is outside the open folder."),
        ("nope/x.txt", "Could not rename"),
    ] {
        p.h.s.sidebar.begin_rename(&a, false);
        type_in_field(&mut p, text);
        let err =
            p.h.s
                .sidebar
                .edit
                .as_ref()
                .and_then(|e| e.error.clone())
                .unwrap_or_default();
        assert!(err.contains(want), "{text:?}: {err}");
        assert!(a.exists());
        p.h.s.sidebar.finish();
    }
    assert!(!p.root.join("nope").exists(), "no folder made on the way");
}

#[test]
fn a_path_moves_a_file_into_an_existing_folder_and_its_tab_follows() {
    let mut p = proj();
    let z = p.root.join("z.txt");
    p.h.s.open(&z);
    p.h.s.sidebar.begin_rename(&z, false);
    type_in_field(&mut p, "sub ä/z moved.txt");
    let to = p.root.join("sub ä/z moved.txt");
    assert!(p.h.s.sidebar.edit.is_none(), "{}", status(&p));
    assert_eq!(std::fs::read(&to).unwrap(), b"z\n");
    assert!(!z.exists());
    assert_eq!(p.h.s.editor().file().unwrap().path, to);
}

#[test]
fn renaming_a_folder_retargets_the_tabs_under_it() {
    let mut p = proj();
    let inner = p.root.join("sub ä/inner.txt");
    p.h.s.open(&inner);
    p.h.s
        .editor_mut()
        .execute(text3_app::Command::Insert("edit ".into()));
    p.h.s.sidebar.begin_rename(&p.root.join("sub ä"), true);
    type_in_field(&mut p, "uusi ü");
    let to = p.root.join("uusi ü/inner.txt");
    assert!(to.exists() && !inner.exists());
    assert_eq!(p.h.s.editor().file().unwrap().path, to);
    assert!(p.h.s.editor().document().is_dirty());
}

#[test]
fn new_file_and_new_folder_never_replace_and_the_new_file_opens() {
    let mut p = proj();
    // New File beside a.txt (in the project folder).
    p.h.s
        .sidebar
        .begin_new(Some((&p.root.join("a b.txt"), false)), false);
    type_in_field(&mut p, "uusi tiedosto.md");
    let f = p.root.join("uusi tiedosto.md");
    assert_eq!(std::fs::read(&f).unwrap(), b"");
    assert_eq!(p.h.s.editor().file().unwrap().path, f);
    // The same name again: refused, the file untouched.
    std::fs::write(&f, "mine").unwrap();
    p.h.s
        .sidebar
        .begin_new(Some((&p.root.join("a b.txt"), false)), false);
    type_in_field(&mut p, "uusi tiedosto.md");
    assert_eq!(
        p.h.s.sidebar.edit.as_ref().unwrap().error.as_deref(),
        Some("uusi tiedosto.md already exists here.")
    );
    assert_eq!(std::fs::read(&f).unwrap(), b"mine");
    p.h.s.sidebar.finish();
    // New Folder inside a folder; an empty name cancels.
    p.h.s
        .sidebar
        .begin_new(Some((&p.root.join("sub ä"), true)), true);
    type_in_field(&mut p, "kansio ö");
    assert!(p.root.join("sub ä/kansio ö").is_dir());
    p.h.s.sidebar.begin_new(None, false);
    type_in_field(&mut p, "  ");
    assert!(p.h.s.sidebar.edit.is_none());
}

#[test]
fn a_file_goes_to_the_trash_with_no_question_and_its_tab_stays() {
    let mut p = proj();
    let z = p.root.join("z.txt");
    p.h.s.open(&z);
    p.h.s.sidebar.tree.selected = Some(z.clone());
    p.h.s.sidebar_trash_request(z.clone(), false);
    assert!(p.h.s.dialog.is_none(), "a file needs no question");
    assert!(!z.exists());
    assert_eq!(std::fs::read(p.bin.join("z.txt")).unwrap(), b"z\n");
    assert!(
        status(&p).starts_with("Moved z.txt to the "),
        "{}",
        status(&p)
    );
    // Selection moved to a neighbour; the tab keeps its text and path.
    assert_eq!(p.h.s.sidebar.tree.selected, Some(p.root.join("a b.txt")),);
    assert_eq!(p.h.s.editor().document().text(), "z\n");
    assert_eq!(p.h.s.editor().file().unwrap().path, z);
    assert!(p.h.s.editor().is_missing());
    // Saving creates the file again, never replacing one that appeared.
    std::fs::write(&z, "other").unwrap();
    assert!(matches!(
        p.h.s.editor_mut().save(),
        text3_app::SaveOutcome::Conflict
    ));
}

#[test]
fn a_folder_asks_once_with_the_item_count() {
    let mut p = proj();
    let sub = p.root.join("sub ä");
    p.h.s.sidebar_trash_request(sub.clone(), true);
    assert!(sub.exists(), "not moved before the answer");
    let Some(Dialog::ConfirmTrash(path, count)) = p.h.s.dialog.clone() else {
        panic!("a question first");
    };
    assert_eq!((path.as_path(), count), (sub.as_path(), 1));
    p.h.s.sidebar_trash(&sub);
    assert!(!sub.exists());
    assert_eq!(
        std::fs::read(p.bin.join("sub ä/inner.txt")).unwrap(),
        b"inner\r\n"
    );
}

#[test]
fn when_the_trash_fails_nothing_is_deleted_and_the_user_is_told() {
    let mut p = proj();
    p.h.s.trash = failing_trash;
    let z = p.root.join("z.txt");
    p.h.s.sidebar_trash_request(z.clone(), false);
    assert_eq!(std::fs::read(&z).unwrap(), b"z\n", "still there");
    let Some(Dialog::Error(m)) = &p.h.s.dialog else {
        panic!("an error dialog");
    };
    assert_eq!(
        m,
        &format!(
            "z.txt could not be moved to the {}: the Trash is full. It was not deleted.",
            p.h.s.bin_name()
        )
    );
    assert!(names(&p).contains(&"z.txt".to_owned()));
}

#[test]
fn rename_file_in_the_palette_opens_the_name_field_of_the_active_file() {
    let mut p = proj();
    let z = p.root.join("z.txt");
    p.h.s.open(&z);
    let ctx = p.h.ctx.clone();
    assert!(MenuAction::RenameFile.available());
    p.h.s.dispatch(MenuAction::RenameFile, &ctx);
    let e = p.h.s.sidebar.edit.as_ref().expect("a name field");
    assert_eq!(e.kind, crate::sidebar::EditKind::Rename(z));
    assert_eq!(e.text, "z.txt");
}

#[test]
fn rename_file_is_off_for_a_file_outside_the_project_and_keeps_the_folder() {
    let mut p = proj();
    let outside = p.root.parent().unwrap().join("outside.txt");
    std::fs::write(&outside, "x").unwrap();
    p.h.s.open(&outside);
    assert!(!p.h.s.enabled(MenuAction::RenameFile));
    let ctx = p.h.ctx.clone();
    p.h.s.dispatch(MenuAction::RenameFile, &ctx);
    assert!(p.h.s.sidebar.edit.is_none());
    assert_eq!(
        p.h.s.folder.root.as_ref(),
        Some(&p.root),
        "project unchanged"
    );
    p.h.s.open(&p.root.join("z.txt"));
    assert!(p.h.s.enabled(MenuAction::RenameFile));
}

#[test]
fn windows_device_names_are_refused_in_the_field() {
    let mut p = proj();
    let a = p.root.join("a b.txt");
    p.h.s.sidebar.begin_rename(&a, false);
    type_in_field(&mut p, "nul.txt");
    assert!(
        p.h.s
            .sidebar
            .edit
            .as_ref()
            .unwrap()
            .error
            .as_deref()
            .unwrap()
            .starts_with("A name cannot")
    );
    assert!(a.exists());
}
