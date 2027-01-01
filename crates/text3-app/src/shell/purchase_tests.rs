//! The support window's purchases (#1262) with a stand-in store, through
//! the whole app's frame.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::*;
use crate::menu::TestPurchases;
use egui::accesskit::{Action, ActionRequest, Live, Node, NodeId, Role, TreeId, TreeUpdate};
use egui::{Event as Input, Key, Modifiers};
use text3_platform::store::{Event, Events, Product, Store};

const ONCE: &str = "A support purchase is a one-time payment. It is optional and unlocks nothing.";
const SMALL: &str = "Support with 4,99 €";
const LARGE: &str = "Support with 19,99 €";
const STAR: &str = "Star on GitHub";

#[derive(Debug, Clone, PartialEq)]
enum Call {
    Prices,
    Buy(Product),
}

struct Fake(Rc<RefCell<Vec<Call>>>);

impl Store for Fake {
    fn ask_prices(&mut self) {
        self.0.borrow_mut().push(Call::Prices);
    }
    fn buy(&mut self, product: Product) {
        self.0.borrow_mut().push(Call::Buy(product));
    }
}

fn prices() -> Event {
    Event::Prices {
        small: "4,99 €".into(),
        large: "19,99 €".into(),
    }
}

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    frame: eframe::Frame,
    time: f64,
    size: egui::Vec2,
    last: Option<TreeUpdate>,
    repaint: std::time::Duration,
    calls: Rc<RefCell<Vec<Call>>>,
    sink: Rc<RefCell<Option<Events>>>,
    /// How often a connection was asked for.
    connects: Rc<Cell<u32>>,
    /// This many of the next connections give nothing.
    refuse: Rc<Cell<u32>>,
    _on: TestPurchases,
}

impl Harness {
    fn new() -> Self {
        Self::with("en-US", egui::vec2(1000.0, 700.0))
    }

    fn without_a_store() -> Self {
        Self::build(false, "en-US", egui::vec2(1000.0, 700.0))
    }

    fn with(locale: &str, size: egui::Vec2) -> Self {
        Self::build(true, locale, size)
    }

    fn build(store: bool, locale: &str, size: egui::Vec2) -> Self {
        let on = TestPurchases::set(store);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        let calls = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::new(RefCell::new(None));
        let connects = Rc::new(Cell::new(0));
        let refuse = Rc::new(Cell::new(0));
        let (c, s) = (calls.clone(), sink.clone());
        let (n, r) = (connects.clone(), refuse.clone());
        shell.set_connector(Box::new(move |_window, events| {
            n.set(n.get() + 1);
            if r.get() > 0 {
                r.set(r.get() - 1);
                return None;
            }
            *s.borrow_mut() = Some(events);
            Some(Box::new(Fake(c.clone())))
        }));
        let mut h = Self {
            shell,
            ctx,
            frame: eframe::Frame::_new_kittest(),
            time: 0.0,
            size,
            last: None,
            repaint: std::time::Duration::ZERO,
            calls,
            sink,
            connects,
            refuse,
            _on: on,
        };
        h.step();
        h
    }

    /// The live region's text, whatever it is.
    fn status_labels(&self) -> Vec<&str> {
        self.nodes()
            .iter()
            .filter(|(_, n)| n.role() == Role::Status && n.live() == Some(Live::Polite))
            .filter_map(|(_, n)| n.label())
            .filter(|l| l.contains("store") || l.contains("purchase") || l.contains("approval"))
            .collect()
    }

    fn frame(&mut self, events: Vec<Input>) {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            time: Some(self.time),
            focused: true,
            events,
            ..Default::default()
        };
        let (shell, frame) = (&mut self.shell, &mut self.frame);
        let mut out = self
            .ctx
            .run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
        out.textures_delta.clear();
        self.repaint = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        self.last = out.platform_output.accesskit_update;
    }

    /// Frames until a new window has settled.
    fn step(&mut self) {
        for _ in 0..4 {
            self.frame(Vec::new());
        }
    }

    fn open(&mut self) {
        let ctx = self.ctx.clone();
        self.shell.dispatch(MenuAction::Support, &ctx);
        self.step();
    }

    fn say(&mut self, event: Event) {
        let sink = self.sink.borrow().clone().expect("connected");
        sink(event);
        self.step();
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        self.frame(vec![Input::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        self.step();
    }

    fn nodes(&self) -> &[(NodeId, Node)] {
        &self.last.as_ref().unwrap().nodes
    }

    fn find(&self, role: Role, name: &str) -> Option<(NodeId, &Node)> {
        self.nodes()
            .iter()
            .find(|(_, n)| n.role() == role && n.label().or_else(|| n.value()) == Some(name))
            .map(|(id, n)| (*id, n))
    }

    fn button(&self, name: &str) -> bool {
        self.find(Role::Button, name).is_some()
    }

    /// A text is on screen.
    fn shows(&self, text: &str) -> bool {
        self.find(Role::Label, text).is_some()
    }

    fn click(&mut self, role: Role, name: &str) {
        let target = self
            .find(role, name)
            .unwrap_or_else(|| panic!("no {role:?} {name:?}"))
            .0;
        let request = Input::AccessKitActionRequest(ActionRequest {
            action: Action::Click,
            target_tree: TreeId::ROOT,
            target_node: target,
            data: None,
        });
        self.frame(vec![request]);
        self.step();
    }

    fn focused(&self) -> String {
        let update = self.last.as_ref().unwrap();
        update
            .nodes
            .iter()
            .find(|(id, _)| *id == update.focus)
            .and_then(|(_, n)| n.label().or_else(|| n.value()))
            .unwrap_or_default()
            .to_owned()
    }

    fn editor_focused(&self) -> bool {
        let id = self.shell.ws.active().id;
        let editor = self.shell.views.get(&id).and_then(|v| v.widget_id);
        editor.is_some() && self.ctx.memory(|m| m.focused()) == editor
    }

    /// What the live region tells a screen reader, once it has settled.
    fn announced(&mut self) -> String {
        self.time += 1.0;
        self.step();
        let (_, node) = self
            .nodes()
            .iter()
            .find(|(_, n)| {
                n.role() == Role::Status && n.live() == Some(Live::Polite) && {
                    self.shell.support_announced() == n.label().unwrap_or_default()
                }
            })
            .map(|(id, n)| (*id, n))
            .expect("the polite status line");
        node.label().unwrap_or_default().to_owned()
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.borrow().clone()
    }
}

#[test]
fn opening_asks_for_prices_once_and_shows_them() {
    let mut h = Harness::new();
    assert_eq!(h.calls(), [], "nothing is asked before the window opens");
    h.open();
    assert_eq!(h.calls(), [Call::Prices]);
    assert!(h.shows("Getting prices from the store."));
    assert!(h.shows(ONCE));
    assert!(!h.button(SMALL));
    assert_eq!(h.announced(), "Getting prices from the store.");
    h.say(prices());
    assert!(!h.shows("Getting prices from the store."));
    for name in [SMALL, LARGE] {
        let (_, node) = h.find(Role::Button, name).expect(name);
        assert_eq!(node.description(), Some(ONCE), "{name}");
    }
    assert!(h.button("Done"));
    assert!(h.find(Role::Link, STAR).is_some());
    // The purchase window has neither the sponsor link nor the note's box.
    assert!(!h.button("Sponsor on GitHub"));
    assert!(!h.shows("Thank you for using Text³."));
    assert!(h.find(Role::CheckBox, "Don’t show this again").is_none());
}

#[test]
fn each_state_has_its_line() {
    for (event, line) in [
        (
            Event::Failed(Product::Small),
            "The purchase did not go through.",
        ),
        (Event::Pending(Product::Small), "Waiting for approval."),
        (Event::Bought(Product::Small), "Thank you for your support."),
    ] {
        let mut h = Harness::new();
        h.open();
        h.say(prices());
        h.click(Role::Button, SMALL);
        assert_eq!(h.announced(), "Waiting for the store.");
        assert!(h.shows("Waiting for the store."));
        h.say(event.clone());
        h.say(event);
        assert!(h.shows(line), "{line}");
        assert_eq!(h.announced(), line);
    }
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.click(Role::Button, LARGE);
    h.say(Event::Cancelled(Product::Large));
    assert!(!h.shows("Waiting for the store."));
    assert!(!h.shows("The purchase did not go through."));
    h.say(Event::Disabled);
    assert!(h.shows("Purchases are turned off on this device."));
    assert!(!h.button(SMALL) && !h.button(LARGE) && !h.button("Try again"));
}

#[test]
fn try_again_asks_again_once() {
    let mut h = Harness::new();
    h.open();
    h.say(Event::Unreachable);
    assert!(h.shows("Could not reach the store."));
    assert!(!h.button(SMALL));
    h.click(Role::Button, "Try again");
    assert_eq!(h.calls(), [Call::Prices, Call::Prices]);
    assert!(!h.button("Try again"));
    assert!(h.shows("Getting prices from the store."));
    h.say(prices());
    assert_eq!(h.focused(), SMALL, "focus follows to the first amount");
}

#[test]
fn activating_twice_buys_once() {
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.click(Role::Button, LARGE);
    let (_, node) = h.find(Role::Button, LARGE).unwrap();
    assert!(node.is_disabled(), "said to be unavailable while it runs");
    h.click(Role::Button, LARGE);
    h.click(Role::Button, SMALL);
    h.press(Key::Enter, Modifiers::NONE);
    assert_eq!(h.calls(), [Call::Prices, Call::Buy(Product::Large)]);
}

#[test]
fn closing_during_a_purchase_keeps_it() {
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.click(Role::Button, SMALL);
    h.press(Key::Escape, Modifiers::NONE);
    assert!(!h.shell.support_open);
    assert!(h.editor_focused());
    // Late, repeated and out of order, with no window.
    let small = Product::Small;
    for event in [
        Event::Pending(small),
        Event::Bought(small),
        Event::Bought(small),
        Event::Failed(small),
    ] {
        h.say(event);
    }
    h.say(Event::Unreachable);
    assert!(!h.shell.support_open, "nothing opens by itself");
    h.open();
    assert!(h.shows("Thank you for your support."));
    h.press(Key::Escape, Modifiers::NONE);
    h.open();
    assert!(h.shows("Getting prices from the store."), "told once");
    assert_eq!(h.calls().len(), 4, "three windows and one purchase");
}

#[test]
fn nothing_repaints_while_idle() {
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.time += 2.0;
    h.step();
    assert_eq!(h.repaint, std::time::Duration::MAX);
    h.press(Key::Escape, Modifiers::NONE);
    h.time += 2.0;
    h.step();
    assert_eq!(h.repaint, std::time::Duration::MAX);
}

#[test]
fn keyboard_order_and_escape() {
    let mut h = Harness::new();
    assert!(h.editor_focused());
    h.open();
    assert!(!h.editor_focused(), "typing does not go into the text");
    assert_eq!(h.focused(), "Done");
    h.say(prices());
    assert_eq!(h.focused(), SMALL);
    for next in [LARGE, STAR, "Done"] {
        h.press(Key::Tab, Modifiers::NONE);
        assert_eq!(h.focused(), next);
    }
    h.press(Key::Escape, Modifiers::NONE);
    assert!(!h.shell.support_open);
    assert!(h.editor_focused());

    // With Try again: before Star and Done.
    h.open();
    h.say(Event::Unreachable);
    assert_eq!(h.focused(), "Done");
    for previous in [STAR, "Try again"] {
        h.press(Key::Tab, Modifiers::SHIFT);
        assert_eq!(h.focused(), previous);
    }
}

#[test]
fn focus_is_not_taken_from_where_the_person_moved() {
    let mut h = Harness::new();
    h.open();
    h.press(Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.focused(), STAR);
    h.say(prices());
    assert_eq!(h.focused(), STAR);
}

#[test]
fn focus_stays_when_the_window_changes() {
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.press(Key::Tab, Modifiers::NONE);
    assert_eq!(h.focused(), LARGE);
    for event in [
        Event::Pending(Product::Small),
        Event::Failed(Product::Small),
        Event::Unreachable,
    ] {
        h.say(event);
        assert_eq!(h.focused(), LARGE);
    }
    h.click(Role::Button, LARGE);
    let after = h.focused();
    h.say(Event::Cancelled(Product::Large));
    assert_eq!(h.focused(), after);
}

#[test]
fn removed_amounts_give_the_keyboard_to_done() {
    for tabs in [0, 1] {
        let mut h = Harness::new();
        h.open();
        h.say(prices());
        for _ in 0..tabs {
            h.press(Key::Tab, Modifiers::NONE);
        }
        h.say(Event::Disabled);
        assert_eq!(h.focused(), "Done", "{tabs}");
        h.say(prices());
        assert_eq!(h.focused(), "Done", "and stays there");
    }
    // Try again, gone when the prices come late.
    let mut h = Harness::new();
    h.open();
    h.say(Event::Unreachable);
    h.press(Key::Tab, Modifiers::SHIFT);
    h.press(Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.focused(), "Try again");
    h.say(prices());
    assert_eq!(h.focused(), "Done");
}

#[test]
fn a_waiting_amount_is_unavailable_and_the_other_is_not() {
    let mut h = Harness::new();
    h.open();
    h.say(prices());
    h.click(Role::Button, SMALL);
    h.say(Event::Pending(Product::Small));
    assert!(h.find(Role::Button, SMALL).unwrap().1.is_disabled());
    assert!(!h.find(Role::Button, LARGE).unwrap().1.is_disabled());
    h.click(Role::Button, SMALL);
    h.click(Role::Button, LARGE);
    h.say(Event::Bought(Product::Small));
    assert!(h.shows("Waiting for the store."), "the second goes on");
    assert!(h.find(Role::Button, LARGE).unwrap().1.is_disabled());
    assert_eq!(
        h.calls(),
        [
            Call::Prices,
            Call::Buy(Product::Small),
            Call::Buy(Product::Large)
        ]
    );
}

/// A line that is gone is gone for screen readers too.
#[test]
fn an_empty_status_line_says_nothing() {
    let mut h = Harness::new();
    h.open();
    assert_eq!(h.announced(), "Getting prices from the store.");
    h.say(prices());
    h.time += 1.0;
    h.step();
    assert_eq!(h.status_labels(), [""; 0]);
    h.click(Role::Button, SMALL);
    assert_eq!(h.announced(), "Waiting for the store.");
    h.say(Event::Cancelled(Product::Small));
    h.time += 1.0;
    h.step();
    assert_eq!(h.status_labels(), [""; 0]);
}

/// A store build connects once the first frame is drawn, not before and
/// not only when the window opens: an approval from before is finished.
#[test]
fn connects_after_the_first_frame() {
    let mut h = Harness::new();
    assert_eq!(h.connects.get(), 1);
    assert!(!h.shell.support_open);
    assert_eq!(h.calls(), [], "no prices asked");
    h.say(Event::Bought(Product::Large));
    h.open();
    assert!(h.shows("Thank you for your support."));
    assert_eq!(h.connects.get(), 1);
}

#[test]
fn try_again_connects_again() {
    let mut h = Harness::new();
    // The one at start was before this; drop it and refuse the next ones.
    h.shell.disconnect_store();
    h.refuse.set(1);
    h.open();
    assert!(h.shows("Could not reach the store."));
    assert_eq!(h.calls(), []);
    let before = h.connects.get();
    h.click(Role::Button, "Try again");
    assert_eq!(h.connects.get(), before + 1);
    assert_eq!(h.calls(), [Call::Prices]);
    h.say(prices());
    assert!(h.button(SMALL));
}

#[test]
fn palette_and_about_open_it() {
    let mut h = Harness::new();
    h.press(Key::P, Modifiers::COMMAND | Modifiers::SHIFT);
    h.frame(vec![Input::Text("Support Text".into())]);
    h.step();
    h.press(Key::Enter, Modifiers::NONE);
    assert!(h.shell.support_open);
    h.say(prices());
    assert_eq!(h.focused(), SMALL);

    let mut h = Harness::new();
    h.shell.about_open = true;
    h.step();
    h.click(Role::Link, "Support Text³…");
    assert!(h.shell.support_open);
    assert!(!h.shell.about_open);
    h.say(prices());
    assert_eq!(h.focused(), SMALL);
}

/// Without a store to buy from, as in every build but the two stores',
/// nothing of the purchase shows and nothing is asked.
#[test]
fn a_build_without_a_store_shows_nothing() {
    assert!(!crate::menu::purchases());
    assert_eq!(
        text3_platform::store::present(),
        text3_app::STORE && cfg!(any(target_os = "macos", windows))
    );
    assert!(!MenuAction::Support.available());
    let mut h = Harness::without_a_store();
    assert_eq!(h.connects.get(), 0, "not even after the first frame");
    h.open();
    assert!(!h.shell.support_open);
    assert_eq!(h.calls(), []);
    h.shell.about_open = true;
    h.step();
    assert!(h.find(Role::Link, "Support Text³…").is_none());
    assert_eq!(
        h.find(Role::Link, "Sponsor Text³ on GitHub").is_some(),
        !text3_app::STORE
    );
    h.shell.about_open = false;
    h.press(Key::P, Modifiers::COMMAND | Modifiers::SHIFT);
    h.frame(vec![Input::Text("Support Text".into())]);
    h.step();
    assert!(!h.nodes().iter().any(|(_, n)| {
        n.label()
            .or_else(|| n.value())
            .is_some_and(|l| l.starts_with("Support Text³…"))
    }));
}

/// 380 points wide, at 200 %, in both high-contrast themes, in the long
/// languages: every control stays inside the window.
#[test]
fn fits_narrow_scaled_and_high_contrast() {
    for (locale, palette) in [
        ("de-DE", &crate::theme::LIGHT_HIGH_CONTRAST),
        ("fi-FI", &crate::theme::HIGH_CONTRAST),
    ] {
        let mut h = Harness::with(locale, egui::vec2(380.0, 600.0));
        crate::theme::install(&h.ctx);
        crate::theme::set_override(&h.ctx, Some(palette));
        h.ctx.set_pixels_per_point(2.0);
        h.open();
        for event in [Event::Unreachable, prices(), Event::Pending(Product::Small)] {
            h.say(event);
            let screen = f64::from(h.size.x);
            let mut seen = 0;
            for (_, n) in h.nodes() {
                let name = n.label().or_else(|| n.value()).unwrap_or_default();
                let ours = matches!(n.role(), Role::Button | Role::Link | Role::Label)
                    && (name.contains("Text³") || name.contains('€') || name.contains("GitHub"));
                if let (true, Some(b)) = (ours, n.bounds()) {
                    seen += 1;
                    assert!(
                        b.x0 >= 0.0 && b.x1 <= screen * 2.0,
                        "{locale}: {name:?} at {b:?}"
                    );
                }
            }
            assert!(seen > 0, "{locale}");
        }
        crate::theme::set_override(&h.ctx, None);
    }
}
