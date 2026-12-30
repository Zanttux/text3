use super::dialogs::scroll_key;
use super::*;
use egui::{Event, Key, Modifiers};

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    time: f64,
    size: egui::Vec2,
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
            size: egui::vec2(800.0, 400.0),
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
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

/// Every dialog in every language at the smallest window: whole buttons,
/// apart from each other and from the text (#1102).
#[test]
fn buttons_are_whole_at_the_minimum_window_size() {
    let names = locales();
    let long = "a long word ".repeat(60);
    for locale in &names {
        for d in [
            Dialog::Unsaved(Then::Quit),
            Dialog::ConfirmRevert,
            Dialog::Conflict,
            Dialog::ReadOnly,
            Dialog::Error(long.clone()),
            Dialog::OpenLink(format!("https://example.invalid/{}", "a/".repeat(300))),
            Dialog::Update(FoundUpdate::Nightly("2026-12-30".into(), String::new())),
            Dialog::ConfirmReplaceFiles(123_456, 12_345),
            Dialog::ConfirmPurge,
            Dialog::ConfirmTrash("folder".into(), 12_345),
        ] {
            let what = format!("{locale} {d:?}")
                .chars()
                .take(60)
                .collect::<String>();
            let mut h = Harness::new(d);
            h.shell.l10n = Localizer::new(&[locale]).unwrap();
            h.size = text3_app::screenfit::MIN_INNER.into();
            for _ in 0..3 {
                h.frame(Vec::new());
            }
            assert_whole_buttons(&h.frame(Vec::new()), &what);
        }
    }
}

/// Every language of the interface.
pub(super) fn locales() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.len() == 5)
        .collect();
    names.sort();
    assert!(names.len() >= 26);
    names
}

/// Every button of `update` lies in the smallest window, none on another.
pub(super) fn assert_whole_buttons(update: &egui::accesskit::TreeUpdate, what: &str) {
    let [w, height] = text3_app::screenfit::MIN_INNER.map(f64::from);
    let mut buttons: Vec<egui::accesskit::Rect> = update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == egui::accesskit::Role::Button)
        .map(|(_, n)| n.bounds().unwrap())
        .collect();
    assert!(!buttons.is_empty(), "{what}");
    for b in &buttons {
        let inside = b.x0 >= 0.0 && b.y0 >= 0.0 && b.x1 <= w && b.y1 <= height;
        assert!(inside, "{what}: {b:?}");
    }
    buttons.sort_by(|a, b| (a.y0, a.x0).partial_cmp(&(b.y0, b.x0)).unwrap());
    for p in buttons.windows(2) {
        assert!(p[0].x1 <= p[1].x0 || p[0].y1 <= p[1].y0, "{what}: {p:?}");
    }
}

/// A question that follows another one at once (quitting with two unsaved
/// tabs) starts afresh: its text at the top, its default button focused.
#[test]
fn a_following_dialog_starts_at_the_top_with_its_default_focused() {
    let mut h = Harness::new(Dialog::Error("a long word ".repeat(100)));
    h.size = text3_app::screenfit::MIN_INNER.into();
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    h.press(Key::End);
    let offset = |h: &Harness| {
        h.ctx
            .data(|d| d.get_temp::<(f32, f32)>(scroll_key()))
            .unwrap()
            .0
    };
    assert!(offset(&h) > 0.0);
    // Closed, and the next one set before a frame without a dialog.
    h.press(Key::Escape);
    assert!(h.shell.dialog.is_none());
    h.shell.dialog = Some(Dialog::Error("another word ".repeat(100)));
    h.frame(Vec::new());
    let update = h.frame(Vec::new());
    assert_eq!(offset(&h), 0.0);
    let ok = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == egui::accesskit::Role::Button)
        .unwrap()
        .0;
    assert_eq!(update.focus, ok);
}

/// Headless pictures of dialogs in the smallest and a usual window for the
/// G1 review (#1102). Not a check:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// dialog_pictures -- --ignored --test-threads=1`.
#[test]
#[ignore = "writes pictures for review"]
fn dialog_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let small = egui::Vec2::from(text3_app::screenfit::MIN_INNER);
    for (name, locale, dialog, size) in [
        (
            "usual",
            "en-US",
            Dialog::Unsaved(Then::Quit),
            egui::vec2(640.0, 300.0),
        ),
        ("small", "en-US", Dialog::Unsaved(Then::Quit), small),
        ("stacked", "el-GR", Dialog::Unsaved(Then::Quit), small),
        (
            "replace",
            "de-DE",
            Dialog::ConfirmReplaceFiles(123_456, 12_345),
            small,
        ),
        (
            "long",
            "en-US",
            Dialog::Error("a long message ".repeat(60)),
            small,
        ),
    ] {
        let ctx = egui::Context::default();
        let mut textures = test_render::Textures::default();
        theme::install(&ctx);
        theme::set_override(&ctx, Some(&theme::LIGHT));
        ctx.set_pixels_per_point(2.0);
        let mut h = Harness::new(dialog);
        h.shell.l10n = Localizer::new(&[locale]).unwrap();
        let mut last = None;
        for i in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                time: Some(f64::from(i) * 0.05),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                h.shell.dialogs(&ctx);
            });
            textures.apply(&mut out.textures_delta);
            last = Some(out);
        }
        let path = dir.join(format!("{name}.png"));
        let bg = theme::LIGHT.canvas;
        test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
        theme::set_override(&ctx, None);
    }
}
