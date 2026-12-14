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
