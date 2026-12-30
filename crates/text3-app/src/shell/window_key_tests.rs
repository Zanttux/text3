//! The keys after a mouse click in a floating window.

use super::*;

struct App {
    _d: tempfile::TempDir,
    s: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
}

impl App {
    fn new() -> Self {
        let d = tempfile::tempdir().unwrap();
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            Some(d.path().to_owned()),
        );
        s.editor_mut().replace_range(0..0, "text");
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        App {
            _d: d,
            s,
            ctx,
            frame: eframe::Frame::_new_kittest(),
        }
    }

    fn events(&mut self, events: Vec<egui::Event>) {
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
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.events(Vec::new());
        }
    }

    fn click(&mut self, pos: egui::Pos2) {
        self.events(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.events(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        self.settle();
    }

    fn run(&mut self, action: MenuAction) {
        let ctx = self.ctx.clone();
        self.s.dispatch(action, &ctx);
        self.settle();
    }
}

#[test]
fn after_a_click_in_a_window_the_keys_are_the_windows() {
    // The Recipe Editor has tests of its own.
    for open in [MenuAction::Settings, MenuAction::About] {
        let mut a = App::new();
        a.run(open);
        // The middle of the window, which is in the middle.
        a.click(egui::pos2(450.0, 350.0));
        a.events(vec![egui::Event::Text("typed".into())]);
        a.settle();
        a.run(MenuAction::Undo);
        assert_eq!(a.s.editor().document().text(), "text", "{open:?}");
        a.run(MenuAction::CloseTab);
        assert_eq!(a.s.editor().document().text(), "text", "{open:?}");
        assert!(a.s.open_floating().is_empty(), "{open:?}");
        // The window is gone: the keys are the document's.
        a.run(MenuAction::Undo);
        assert_eq!(a.s.editor().document().text(), "", "{open:?}");
    }
}

#[test]
fn a_click_in_the_document_gives_it_the_keys() {
    let mut a = App::new();
    a.run(MenuAction::Settings);
    a.click(egui::pos2(450.0, 350.0));
    // Left of the window, in the text.
    a.click(egui::pos2(80.0, 64.0));
    assert_eq!(a.s.open_floating().len(), 1);
    a.events(vec![egui::Event::Text("x".into())]);
    a.settle();
    assert_eq!(a.s.editor().document().text().len(), 5);
    a.run(MenuAction::Undo);
    assert_eq!(a.s.editor().document().text(), "text");
    // Closing goes to the tab, not to the window behind.
    a.run(MenuAction::CloseTab);
    assert_eq!(a.s.open_floating().len(), 1);
    assert!(a.s.dialog.is_some());
}

impl App {
    /// A press and its release in one frame, as a trackpad tap is.
    fn tap(&mut self, pos: egui::Pos2) {
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        self.events(vec![egui::Event::PointerMoved(pos)]);
        self.events(vec![button(true), button(false)]);
        self.settle();
    }

    /// With `action` alone in the toolbar; where its button is.
    fn toolbar_only(&mut self, action: MenuAction) -> egui::Pos2 {
        self.s.settings.toolbar_visible = true;
        self.s.settings.toolbar_items = Some(vec![action.command_id().into()]);
        self.settle();
        let rects = &self.s.focus.last.rects;
        let row = rects
            .iter()
            .find(|(r, _)| *r == crate::focus::Region::Toolbar);
        let row = row.unwrap().1;
        egui::pos2(row.left() + 18.0, row.center().y)
    }
}

#[test]
fn the_toolbar_is_for_the_document() {
    let mut a = App::new();
    let undo = a.toolbar_only(MenuAction::Undo);
    a.run(MenuAction::Settings);
    a.tap(egui::pos2(450.0, 350.0));
    a.tap(undo);
    assert_eq!(a.s.editor().document().text(), "");
}

/// The click that closes a drop-down also says whose the keys are.
#[test]
fn a_click_outside_a_window_counts_with_a_drop_down_open() {
    let mut a = App::new();
    a.run(MenuAction::About);
    a.click(egui::pos2(450.0, 350.0));
    let popup = egui::Id::unique("test-popup");
    egui::Popup::open_id(&a.ctx, popup);
    assert!(egui::Popup::is_any_open(&a.ctx));
    // The status bar.
    a.tap(egui::pos2(450.0, 692.0));
    assert_eq!(a.s.floating_now.or(a.s.floating_last), None);
}

/// Text marked in About is copied, not the document's; dragging over it
/// is no click, which leaves the focus in the document.
#[test]
fn copy_from_the_menu_copies_what_is_marked_in_a_window() {
    for clicked in [false, true] {
        let mut a = App::new();
        a.run(MenuAction::About);
        if clicked {
            a.click(egui::pos2(450.0, 350.0));
        }
        // Along the line with the version.
        let line = a.label(env!("CARGO_PKG_VERSION"));
        let from = line.left_center() + egui::vec2(1.0, 0.0);
        let to = line.right_center() - egui::vec2(1.0, 0.0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        a.events(vec![egui::Event::PointerMoved(from)]);
        a.events(vec![button(from, true)]);
        for t in [0.3, 0.6, 1.0] {
            a.events(vec![egui::Event::PointerMoved(from.lerp(to, t))]);
        }
        a.events(vec![button(to, false)]);
        a.settle();
        let copied = a.copied(MenuAction::Copy);
        assert!(
            copied.contains(env!("CARGO_PKG_VERSION")),
            "{clicked}: {copied:?}"
        );
    }
}

/// Every command of the toolbar, not only the editing ones.
#[test]
fn close_tab_in_the_toolbar_closes_the_tab() {
    let mut a = App::new();
    a.run(MenuAction::New);
    assert_eq!(a.s.ws.tabs().len(), 2);
    let close = a.toolbar_only(MenuAction::CloseTab);
    a.run(MenuAction::Settings);
    a.tap(egui::pos2(450.0, 350.0));
    a.tap(close);
    assert_eq!((a.s.ws.tabs().len(), a.s.open_floating().len()), (1, 1));
}

impl App {
    /// Where the label with `text` in it is.
    fn label(&mut self, text: &str) -> egui::Rect {
        self.ctx.enable_accesskit();
        let mut out = self.pass(|_, _| ());
        let tree = out.platform_output.accesskit_update.take().unwrap();
        let label = tree.nodes.iter().map(|(_, n)| n).find(|n| {
            n.role() == egui::accesskit::Role::Label && n.value().is_some_and(|v| v.contains(text))
        });
        let b = label.unwrap().bounds().unwrap();
        egui::Rect::from_min_max(
            egui::pos2(b.x0 as f32, b.y0 as f32),
            egui::pos2(b.x1 as f32, b.y1 as f32),
        )
    }

    /// A frame without input, `before` run at its start.
    fn pass(&mut self, before: impl Fn(&mut Shell, &egui::Context)) -> egui::FullOutput {
        let (s, frame) = (&mut self.s, &mut self.frame);
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            before(s, &ctx);
            eframe::App::ui(s, ui, frame);
        });
        out.textures_delta.clear();
        out
    }

    /// What `action`, chosen in the native menu, puts on the clipboard.
    fn copied(&mut self, action: MenuAction) -> String {
        let out = self.pass(|s, ctx| s.dispatch(action, ctx));
        let commands = out.platform_output.commands.iter();
        let texts = commands.filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        });
        // The last one is what stays there.
        texts.fold(String::new(), |_, t| t)
    }
}
