use super::*;
use egui::{Event, Key, Modifiers};

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    time: f64,
}

impl Harness {
    fn new(dialog: Dialog) -> Self {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.dialog = Some(dialog);
        // Cancelling clears this; the confirmed action keeps it.
        shell.quit_recorded = true;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        Self {
            shell,
            ctx,
            time: 0.0,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 400.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let shell = &mut self.shell;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.dialogs(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn press(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn cancelled(&self) -> bool {
        self.shell.dialog.is_none() && !self.shell.quit_recorded
    }
}

/// The default button has focus when the dialog opens, and the dialog
/// is announced by its title (#186).
#[test]
fn opens_with_the_default_button_focused() {
    let mut h = Harness::new(Dialog::ConfirmRevert);
    h.frame(Vec::new());
    let update = h.frame(Vec::new());
    let label = |id| {
        update
            .nodes
            .iter()
            .find(|(n, _)| *n == id)
            .and_then(|(_, n)| n.label().map(str::to_owned))
    };
    // Revert discards edits: Cancel is the default, not Revert.
    assert_eq!(label(update.focus).as_deref(), Some("Cancel"));
    assert!(update.nodes.iter().any(|(_, n)| {
        n.role() == egui::accesskit::Role::Dialog
            && n.label().is_some_and(|l| l.starts_with("Discard changes"))
    }));
}

#[test]
fn escape_cancels() {
    let mut h = Harness::new(Dialog::ConfirmPurge);
    h.frame(Vec::new());
    h.press(Key::Escape);
    assert!(h.cancelled());
}

#[test]
fn return_never_confirms_a_destructive_dialog() {
    for d in [
        Dialog::ConfirmRevert,
        Dialog::ConfirmPurge,
        Dialog::ConfirmReplaceFiles(3, 2),
        Dialog::OpenLink("https://example.invalid/".into()),
    ] {
        let mut h = Harness::new(d);
        h.frame(Vec::new());
        h.frame(Vec::new());
        h.press(Key::Enter);
        assert!(h.cancelled());
    }
}

#[test]
fn clicking_outside_keeps_the_dialog() {
    let mut h = Harness::new(Dialog::ConfirmRevert);
    h.frame(Vec::new());
    let at = egui::pos2(5.0, 5.0);
    h.frame(vec![Event::PointerMoved(at)]);
    for pressed in [true, false] {
        h.frame(vec![Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }
    h.frame(Vec::new());
    assert!(h.shell.dialog.is_some());
}
