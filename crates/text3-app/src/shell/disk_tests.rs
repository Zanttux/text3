//! A file changed by another program while it is open (#1190).

use super::*;
use std::time::{Duration, Instant};

struct H {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    focused: bool,
    dir: tempfile::TempDir,
}

impl H {
    fn new() -> Self {
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            focused: true,
            dir: tempfile::tempdir().unwrap(),
        };
        h.step(Vec::new());
        h
    }

    fn step(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 700.0),
            )),
            time: Some(self.time),
            events,
            focused: self.focused,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        out
    }

    /// Frames until no disk check is waiting or out, then two more.
    fn settle(&mut self) {
        let end = Instant::now() + Duration::from_secs(20);
        self.step(Vec::new());
        while self.shell.disk.busy() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(2));
            self.step(Vec::new());
        }
        self.step(Vec::new());
        self.step(Vec::new());
    }

    /// The window is left and comes back.
    fn leave_and_return(&mut self) {
        self.focused = false;
        self.step(Vec::new());
        self.focused = true;
        self.settle();
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.dir.path().join(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.path(name), bytes).unwrap();
    }

    fn bytes(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.path(name)).unwrap()
    }

    fn open(&mut self, name: &str, bytes: &[u8]) -> TabId {
        self.write(name, bytes);
        self.shell.open(&self.path(name));
        self.shell.focus_active();
        self.settle();
        self.shell.ws.active().id
    }

    fn type_in(&mut self, text: &str) {
        self.step(vec![egui::Event::Text(text.into())]);
    }

    fn text(&self) -> String {
        self.shell.editor().document().text()
    }

    fn dirty(&self) -> bool {
        self.shell.editor().document().is_dirty()
    }

    fn run(&mut self, cmd: Command) {
        self.shell.editor_mut().execute(cmd);
        self.step(Vec::new());
    }

    fn dispatch(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.shell.dispatch(action, &ctx);
        self.settle();
    }

    fn status(&self) -> Option<&str> {
        self.shell.status.as_ref().map(|s| s.0.as_str())
    }

    /// Whether some node is named or described with exactly `text`.
    fn says(&mut self, text: &str) -> bool {
        let out = self.step(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        update.nodes.iter().any(|(_, n)| {
            [n.label(), n.value(), n.description()]
                .into_iter()
                .flatten()
                .any(|t| t == text)
        })
    }

    /// Click the node named `name`.
    fn click(&mut self, name: &str) {
        let out = self.step(Vec::new());
        let update = out.platform_output.accesskit_update.unwrap();
        let named = |exact: bool| {
            update.nodes.iter().find(|(_, n)| {
                n.label()
                    .is_some_and(|l| l == name || (!exact && l.starts_with(name)))
            })
        };
        let (id, _) = named(true)
            .or_else(|| named(false))
            .unwrap_or_else(|| panic!("no {name:?}"));
        let request = egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: *id,
            data: None,
        };
        self.step(vec![egui::Event::AccessKitActionRequest(request)]);
        self.step(Vec::new());
        self.step(Vec::new());
    }
}

const RELOADED: &str = "a.txt changed on disk and was reloaded. Undo reverts it.";

#[test]
fn a_clean_tab_reloads_when_the_window_comes_back() {
    let mut h = H::new();
    h.open("a.txt", b"one\ntwo\nthree\n");
    h.shell.editor_mut().set_selection(9, 9);
    h.write("a.txt", b"zero\none\ntwo\nthree\n");
    h.step(Vec::new());
    assert_eq!(h.text(), "one\ntwo\nthree\n", "no polling");
    h.leave_and_return();
    assert_eq!(h.text(), "zero\none\ntwo\nthree\n");
    assert!(!h.dirty() && h.shell.dialog.is_none());
    assert_eq!(h.status(), Some(RELOADED));
    // The caret stays on its character.
    assert_eq!(h.shell.editor().selections().primary().head, 14);
    // Saving needs no question: the new version is what is expected.
    h.type_in("x");
    assert!(h.shell.save());
    assert_eq!(h.bytes("a.txt"), b"zero\none\ntwo\ntxhree\n");
}

#[test]
fn a_tab_is_checked_as_it_is_activated() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.open("b.txt", b"b\n");
    h.write("a.txt", b"changed\n");
    h.leave_and_return();
    assert_eq!(h.shell.ws.tabs()[0].editor.document().text(), "a\n");
    h.shell.ws.activate(0);
    h.settle();
    assert_eq!(h.text(), "changed\n");
}

#[test]
fn both_shown_panes_are_checked() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.open("b.txt", b"b\n");
    h.shell.ws.activate(0);
    h.dispatch(MenuAction::SplitEditor);
    h.write("a.txt", b"a2\n");
    h.write("b.txt", b"b2\n");
    h.leave_and_return();
    let texts: Vec<_> = h
        .shell
        .ws
        .tabs()
        .iter()
        .map(|t| t.editor.document().text())
        .collect();
    assert_eq!(texts, ["a2\n", "b2\n"]);
}

#[test]
fn the_same_bytes_with_a_new_time_are_silent() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    let later = std::time::SystemTime::now() + Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(h.path("a.txt"))
        .unwrap()
        .set_modified(later)
        .unwrap();
    h.leave_and_return();
    assert_eq!(h.status(), None);
    assert!(!h.shell.editor().document().can_undo());
    h.type_in("x");
    assert!(h.shell.save(), "no conflict over the time");
}

#[test]
fn undo_brings_back_text_encoding_and_line_endings() {
    let mut h = H::new();
    // UTF-16 LE with a BOM and CRLF.
    let old = b"\xFF\xFEa\0\r\0\n\0b\0\r\0\n\0";
    h.open("a.txt", old);
    h.write("a.txt", b"a\nc\n");
    h.leave_and_return();
    assert_eq!(h.text(), "a\nc\n");
    assert_eq!(h.shell.editor().encoding(), TextEncoding::Utf8);
    h.run(Command::Undo);
    assert_eq!(h.text(), "a\r\nb\r\n");
    assert_eq!(h.shell.editor().encoding(), TextEncoding::Utf16LeBom);
    assert!(h.dirty());
    h.run(Command::Redo);
    assert_eq!(h.shell.editor().encoding(), TextEncoding::Utf8);
    assert!(!h.dirty());
    h.run(Command::Undo);
    assert!(h.shell.save());
    assert_eq!(h.bytes("a.txt"), old);
}

#[test]
fn only_another_encoding_is_reloaded_too() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.write("a.txt", b"\xEF\xBB\xBFa\n");
    h.leave_and_return();
    assert_eq!(h.shell.editor().encoding(), TextEncoding::Utf8Bom);
    assert_eq!(h.status(), Some(RELOADED));
    h.run(Command::Undo);
    assert_eq!(h.shell.editor().encoding(), TextEncoding::Utf8);
    assert!(h.shell.save());
    assert_eq!(h.bytes("a.txt"), b"a\n");
}

#[test]
fn auto_save_holds_after_the_reload_is_undone() {
    let mut h = H::new();
    h.shell.settings.auto_save = true;
    h.open("a.txt", b"mine\n");
    h.write("a.txt", b"theirs\n");
    h.leave_and_return();
    h.run(Command::Undo);
    h.time += 5.0;
    h.step(Vec::new());
    h.focused = false;
    h.step(Vec::new());
    h.focused = true;
    h.settle();
    assert_eq!(h.bytes("a.txt"), b"theirs\n");
    assert!(h.says("Not saved automatically: changed on disk"));
    // An explicit Save settles it, and auto-save goes on.
    assert!(h.shell.save());
    assert_eq!(h.bytes("a.txt"), b"mine\n");
    h.type_in("x");
    h.step(Vec::new());
    h.time += 5.0;
    h.step(Vec::new());
    assert!(!h.dirty());
}

#[test]
fn unsaved_text_is_never_replaced() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.type_in("x");
    h.write("a.txt", b"theirs\n");
    h.leave_and_return();
    assert_eq!(h.text(), "xa\n");
    assert!(h.shell.dialog.is_none());
    assert!(h.says("Changed on disk"));
    // Kept: the notice goes and does not come back; Save still asks.
    h.click("Changed on disk");
    h.click("Keep My Version");
    h.leave_and_return();
    assert!(!h.says("Changed on disk"));
    assert!(!h.shell.save());
    assert!(matches!(h.shell.dialog, Some(Dialog::Conflict)));
    assert_eq!(h.bytes("a.txt"), b"theirs\n");
    h.shell.dialog = None;
    // A further change is told again.
    h.write("a.txt", b"theirs again\n");
    h.leave_and_return();
    assert!(h.says("Changed on disk"));
}

#[test]
fn revert_and_compare_from_the_notice() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.type_in("x");
    h.write("a.txt", b"theirs\n");
    h.leave_and_return();
    h.click("Changed on disk");
    h.click("Revert to Saved");
    h.click("Discard and Reload");
    assert_eq!(h.text(), "theirs\n");
    assert!(!h.dirty() && !h.says("Changed on disk"));
    h.run(Command::Undo);
    assert_eq!(h.text(), "xa\n", "revert is one undo step");
    h.write("a.txt", b"third\n");
    h.leave_and_return();
    h.click("Changed on disk");
    h.click("Compare with Saved Version");
    assert_eq!(h.shell.compares.len(), 1);
}

#[test]
fn revert_of_a_clean_tab_can_be_undone() {
    let mut h = H::new();
    h.open("a.txt", b"a\r\n");
    h.write("a.txt", b"b\r\n");
    h.dispatch(MenuAction::Revert);
    assert_eq!(h.text(), "b\r\n");
    assert!(!h.dirty());
    h.run(Command::Undo);
    assert_eq!(h.text(), "a\r\n");
}

#[test]
fn content_that_cannot_be_read_leaves_the_text() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.write("a.txt", b"caf\xE9\n");
    h.leave_and_return();
    assert_eq!(h.text(), "a\n");
    assert!(!h.dirty() && h.shell.dialog.is_none());
    assert!(h.says("Could not read from disk"));
    // Readable again: reloaded, and the notice goes.
    h.write("a.txt", b"b\n");
    h.leave_and_return();
    assert_eq!(h.text(), "b\n");
    assert!(!h.says("Could not read from disk"));
}

#[test]
fn closing_asks_when_the_file_can_no_longer_be_read() {
    // The tab may hold the only copy of its text.
    let mut h = H::new();
    let id = h.open("a.txt", b"only copy\n");
    h.write("a.txt", b"caf\xE9\n");
    h.leave_and_return();
    assert!(h.says("Could not read from disk"));
    let ctx = h.ctx.clone();
    h.shell.request_close_tab(id, &ctx);
    assert!(matches!(h.shell.dialog, Some(Dialog::Unsaved(_))));
    h.shell.dialog = None;
    // Readable again with the same text: nothing to lose.
    h.write("a.txt", b"only copy\n");
    h.leave_and_return();
    assert!(!h.shell.editor().has_unkept_text());
}

#[test]
fn a_file_grown_too_large_is_told_as_changed() {
    for dirty in [false, true] {
        let mut h = H::new();
        h.open("a.txt", b"a\n");
        if dirty {
            h.type_in("x");
        }
        let text = h.text();
        // Sparse: no 256 MiB are written.
        let file = std::fs::File::create(h.path("a.txt")).unwrap();
        file.set_len(256 * 1024 * 1024).unwrap();
        drop(file);
        h.leave_and_return();
        assert!(h.says("Changed on disk"));
        assert_eq!(h.text(), text);
        assert!(h.shell.editor().has_unkept_text());
    }
}

#[test]
fn auto_save_goes_on_after_revert_ends_the_hold() {
    let mut h = H::new();
    h.open("a.txt", b"one\n");
    h.write("a.txt", b"two\n");
    h.leave_and_return();
    h.run(Command::Undo);
    assert!(h.shell.editor().reload_undone());
    h.dispatch(MenuAction::Revert);
    h.click("Discard and Reload");
    assert_eq!(h.text(), "two\n");
    assert!(!h.shell.editor().reload_undone());
    // Undone again, the version from before is held as at first.
    h.run(Command::Undo);
    assert_eq!(h.text(), "one\n");
    assert!(h.shell.editor().reload_undone());
}

#[test]
fn a_gone_file_is_told_kept_and_found_again() {
    let mut h = H::new();
    let id = h.open("a.txt", b"a\n");
    std::fs::remove_file(h.path("a.txt")).unwrap();
    h.leave_and_return();
    assert!(h.says("No longer on disk"));
    assert_eq!(h.text(), "a\n");
    let ctx = h.ctx.clone();
    h.shell.request_close_tab(id, &ctx);
    assert!(matches!(h.shell.dialog, Some(Dialog::Unsaved(_))));
    h.shell.dialog = None;
    h.shell.close_many(None, &ctx);
    assert!(h.shell.ws.position(id).is_some());
    assert_eq!(h.shell.ws.first_unkept(&[]), Some(0));
    // Back as it was: nothing more to say.
    h.write("a.txt", b"a\n");
    h.leave_and_return();
    assert!(!h.says("No longer on disk"));
    assert_eq!(h.shell.ws.first_unkept(&[]), None);
    // Back with other text: reloaded.
    std::fs::remove_file(h.path("a.txt")).unwrap();
    h.leave_and_return();
    h.write("a.txt", b"new\n");
    h.leave_and_return();
    assert_eq!(h.text(), "new\n");
    assert!(!h.says("No longer on disk"));
}

#[test]
fn a_gone_file_is_made_again_by_save() {
    let mut h = H::new();
    h.open("a.txt", b"a\r\n");
    std::fs::remove_file(h.path("a.txt")).unwrap();
    h.leave_and_return();
    h.click("No longer on disk");
    h.click("Save");
    assert_eq!(h.bytes("a.txt"), b"a\r\n");
    assert!(!h.says("No longer on disk"));
}

#[test]
fn typing_during_the_check_keeps_the_typed_text() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.write("a.txt", b"theirs\n");
    h.focused = false;
    h.step(Vec::new());
    h.focused = true;
    // The check starts in this frame; the key comes before its result
    // can be applied.
    h.step(Vec::new());
    h.shell.editor_mut().execute(Command::Insert("x".into()));
    h.settle();
    assert_eq!(h.text(), "xa\n");
    assert!(h.says("Changed on disk"));
}

#[test]
fn nothing_is_replaced_under_a_dialog() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.write("a.txt", b"theirs\n");
    h.shell.dialog = Some(Dialog::ConfirmPurge);
    h.focused = false;
    h.step(Vec::new());
    h.focused = true;
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(2));
        h.step(Vec::new());
    }
    assert_eq!(h.text(), "a\n");
    h.shell.dialog = None;
    h.settle();
    assert_eq!(h.text(), "theirs\n");
}

#[test]
fn with_the_status_bar_hidden_each_state_is_said_once() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.shell.focus_mode = Some(false);
    h.shell.focus_active();
    h.step(Vec::new());
    h.type_in("x");
    assert!(h.dirty());
    h.write("a.txt", b"theirs\n");
    h.leave_and_return();
    assert_eq!(h.status(), Some("Changed on disk"));
    h.shell.status = None;
    h.leave_and_return();
    assert_eq!(h.status(), None);
}

/// The notice is a stop of the status bar (F6, Tab); Enter opens its menu.
#[test]
fn the_notice_works_from_the_keyboard() {
    let mut h = H::new();
    h.open("a.txt", b"a\n");
    h.type_in("x");
    h.write("a.txt", b"theirs\n");
    h.leave_and_return();
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let stops = h.shell.focus.last.status.clone();
    let opened = stops.into_iter().any(|stop| {
        h.ctx.memory_mut(|m| m.request_focus(stop));
        h.step(Vec::new());
        h.step(vec![enter.clone()]);
        h.step(Vec::new());
        h.says("Keep My Version")
    });
    assert!(opened);
}
