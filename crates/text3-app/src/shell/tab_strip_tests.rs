use super::*;

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    time: f64,
    width: f32,
    /// Textures kept for pictures ([`shoot`]); dropped otherwise.
    textures: Option<test_render::Textures>,
    /// The last frame's texts and where they stand.
    texts: Vec<(String, egui::Rect)>,
}

impl Harness {
    fn new(width: f32) -> Self {
        Self::with(width, false)
    }

    /// `pictures`: keep egui's textures, for [`shoot`].
    fn with(width: f32, pictures: bool) -> Self {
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
        theme::install(&ctx);
        assert_eq!(
            ctx.global_style().scroll_animation,
            egui::style::ScrollAnimation::none()
        );
        let mut h = Self {
            shell,
            ctx,
            time: 0.0,
            width,
            textures: pictures.then(test_render::Textures::default),
            texts: Vec::new(),
        };
        h.frame(Vec::new());
        h
    }

    /// One frame; the AccessKit update when AccessKit is on.
    fn frame(&mut self, events: Vec<egui::Event>) -> Option<egui::accesskit::TreeUpdate> {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.width, 300.0),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let shell = &mut self.shell;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            egui::Panel::top("tabs").show(ui, |ui| shell.tab_bar(ui, &ctx));
            shell.focus.end_frame(&ctx);
        });
        match &mut self.textures {
            Some(t) => t.apply(&mut out.textures_delta),
            None => out.textures_delta.clear(),
        }
        let text = |c: &egui::epaint::ClippedShape| match &c.shape {
            egui::Shape::Text(t) => {
                let rect = t.galley.rect.translate(t.pos.to_vec2());
                Some((t.galley.text().to_owned(), rect))
            }
            _ => None,
        };
        self.texts = out.shapes.iter().filter_map(text).collect();
        out.platform_output.accesskit_update
    }

    fn button(&self, pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn click(&mut self, pos: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.frame(vec![self.button(pos, true)]);
        self.frame(vec![self.button(pos, false)]);
        // Layout settles (and scrolling applies) a pass later; widget
        // rectangles read back are a pass behind.
        self.frame(Vec::new());
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    /// The new-tab button: the strip's last keyboard stop.
    fn plus(&self) -> egui::Rect {
        let id = *self.shell.focus.last.tabs.last().unwrap();
        self.ctx.read_response(id).unwrap().rect
    }
}

/// The 24×24 close target keeps the tab's height (#195): measured
/// 30 px with the earlier 16 px button and 5 px margins.
#[test]
fn tabs_keep_their_height_with_the_larger_close_target() {
    let h = Harness::new(600.0);
    let id = h.shell.focus.last.tabs[0];
    let tab = h.ctx.read_response(id).unwrap().rect;
    assert_eq!(tab.height(), 30.0);
}

/// Tabs of the same bar stand at the same height (#1179): each was centred
/// on the row as high as it was so far, which put the first one higher.
#[test]
fn every_tab_stands_at_the_same_height() {
    for on in [false, true] {
        let mut h = arrows(500.0, 1, on);
        for _ in 0..8 {
            h.click(h.plus().center());
            // Tab, close button, ... and "+".
            let ids = h.shell.focus.last.tabs.clone();
            let rect = |id| h.ctx.read_response(id).unwrap().rect;
            let tabs: Vec<_> = ids[..ids.len() - 1]
                .chunks(2)
                .map(|t| (rect(t[0]).y_range(), rect(t[1]).y_range()))
                .collect();
            assert!(tabs.len() > 1);
            for t in &tabs {
                assert_eq!(*t, tabs[0], "of {} tabs", tabs.len());
            }
            assert_eq!(h.plus().y_range(), tabs[0].0);
            assert_eq!(tabs[0].0.span(), 30.0);
        }
    }
}

/// The name and the close button have the tab's middle (#1185): the name
/// was centred before the button made the row higher.
#[test]
fn the_parts_of_a_tab_have_its_middle() {
    let mut h = Harness::new(800.0);
    h.click(h.plus().center());
    let tab = h
        .ctx
        .read_response(h.shell.focus.last.tabs[0])
        .unwrap()
        .rect;
    let parts: Vec<_> = h
        .texts
        .iter()
        .filter(|(_, r)| tab.x_range().contains(r.center().x))
        .collect();
    assert_eq!(parts.len(), 2, "{parts:?}");
    for (text, r) in parts {
        let off = r.center().y - tab.center().y;
        assert!(off.abs() <= 0.5, "{text}: {off}");
    }
}

#[test]
fn plus_button_opens_a_new_tab_after_the_last_one() {
    let mut h = Harness::new(800.0);
    assert_eq!(h.shell.ws.len(), 1);
    // Tab, close button, then "+" right after the tab.
    assert_eq!(h.shell.focus.last.tabs.len(), 3);
    let tab = h
        .ctx
        .read_response(h.shell.focus.last.tabs[0])
        .unwrap()
        .rect;
    let plus = h.plus();
    assert!((plus.left() - tab.right()).abs() < 1.0, "{tab:?} {plus:?}");
    h.click(plus.center());
    assert_eq!(h.shell.ws.len(), 2);
    assert_eq!(h.shell.ws.active_index(), 1);
    assert_eq!(h.shell.focus.last.tabs.len(), 5);
    let plus = h.plus();
    assert!(plus.left() > tab.right() + 10.0, "after the second tab");
    h.click(plus.center());
    assert_eq!(h.shell.ws.len(), 3);
}

#[test]
fn plus_button_stays_in_view_when_tabs_overflow() {
    let mut h = Harness::new(400.0);
    for _ in 0..30 {
        h.shell.ws.new_tab();
    }
    h.frame(Vec::new());
    h.frame(Vec::new());
    h.frame(Vec::new());
    let plus = h.plus();
    assert!(plus.right() <= 400.0 + 0.5, "{plus:?}");
    assert!(plus.left() >= 0.0);
    h.click(plus.center());
    assert_eq!(h.shell.ws.len(), 32);
    // The new (active) tab is scrolled into view, left of "+", without
    // frames of scroll animation to wait for (#520; it took 20): egui
    // applies a scroll target one pass after it is set, and rectangles
    // read back are a pass behind.
    h.frame(Vec::new());
    let active = h.shell.focus.last.active_tab.unwrap();
    let tab = h.ctx.read_response(active).unwrap().rect;
    let plus = h.plus();
    assert!(tab.right() <= plus.left() + 0.5, "{tab:?} {plus:?}");
    assert!(tab.left() >= 0.0, "{tab:?}");
}

/// The step rule alone (#550), with 100 px tabs and a 250 px view.
#[test]
fn tab_scroll_step_moves_by_one_tab() {
    let tabs_at = |offset: f32| -> Vec<egui::Rangef> {
        (0..6)
            .map(|i| {
                let x = i as f32 * 100.0 - offset;
                egui::Rangef::new(x, x + 100.0)
            })
            .collect()
    };
    let view = egui::Rangef::new(0.0, 250.0);
    let max = 600.0 - 250.0;
    // ›: tab 2 (200–300) is cut; its end comes to the view's end.
    assert_eq!(tab_scroll_step(&tabs_at(0.0), view, 0.0, max, true), 50.0);
    assert_eq!(
        tab_scroll_step(&tabs_at(50.0), view, 50.0, max, true),
        150.0
    );
    // At the end it stays.
    assert_eq!(tab_scroll_step(&tabs_at(max), view, max, max, true), max);
    // ‹: the first fully visible tab at 150 is tab 2; tab 1 to the start.
    assert_eq!(
        tab_scroll_step(&tabs_at(150.0), view, 150.0, max, false),
        100.0
    );
    // Tab 0 partly hidden: it comes to the start.
    assert_eq!(tab_scroll_step(&tabs_at(50.0), view, 50.0, max, false), 0.0);
    assert_eq!(tab_scroll_step(&tabs_at(0.0), view, 0.0, max, false), 0.0);
    // A tab wider than the view: › shows its start first, then its end.
    let wide = [
        egui::Rangef::new(0.0, 100.0),
        egui::Rangef::new(100.0, 500.0),
    ];
    assert_eq!(tab_scroll_step(&wide, view, 0.0, 250.0, true), 100.0);
    let wide = [
        egui::Rangef::new(-100.0, 0.0),
        egui::Rangef::new(0.0, 400.0),
    ];
    assert_eq!(tab_scroll_step(&wide, view, 100.0, 250.0, true), 250.0);
}

/// The step rule with tabs of mixed widths (80, 150, 60, 200, 90 and
/// 120 px) in a 250 px view (#550 review), including ‹ with a tab
/// partly hidden on the left.
#[test]
fn tab_scroll_step_with_mixed_widths() {
    let widths = [80.0, 150.0, 60.0, 200.0, 90.0, 120.0];
    let tabs_at = |offset: f32| -> Vec<egui::Rangef> {
        let mut x = -offset;
        widths
            .iter()
            .map(|w| {
                let t = egui::Rangef::new(x, x + w);
                x += w;
                t
            })
            .collect()
    };
    let view = egui::Rangef::new(0.0, 250.0);
    let max = 700.0 - 250.0;
    let step =
        |offset: f32, right: bool| tab_scroll_step(&tabs_at(offset), view, offset, max, right);
    // ›: each cut-off tab in turn ends at the view's end.
    assert_eq!(step(0.0, true), 40.0, "the 60 px tab");
    assert_eq!(step(40.0, true), 240.0, "the 200 px tab");
    assert_eq!(step(240.0, true), 330.0, "the 90 px tab");
    assert_eq!(step(330.0, true), max, "the last tab");
    assert_eq!(step(max, true), max, "at the end");
    // ‹ at 240: the 60 px tab is at −10…50, partly hidden; the first
    // fully visible is the 200 px tab, so the 60 px tab comes to the
    // start.
    assert_eq!(step(240.0, false), 230.0);
    // Then the 150 px tab, then the first.
    assert_eq!(step(230.0, false), 80.0);
    assert_eq!(step(80.0, false), 0.0);
    // A partly hidden first tab comes fully into view.
    assert_eq!(step(30.0, false), 0.0);
}

/// A strip with the tab scroll arrows' setting `on` and `tabs` tabs,
/// the first active (scrolled to the start), with AccessKit.
fn arrows(width: f32, tabs: usize, on: bool) -> Harness {
    arrows_with(width, tabs, on, false)
}

/// [`arrows`], keeping textures for pictures when `pictures`.
fn arrows_with(width: f32, tabs: usize, on: bool, pictures: bool) -> Harness {
    let mut h = Harness::with(width, pictures);
    h.ctx.enable_accesskit();
    h.shell.settings.tab_scroll_arrows = on;
    for _ in 1..tabs {
        h.shell.ws.new_tab();
    }
    h.shell.ws.activate(0);
    for _ in 0..4 {
        h.frame(Vec::new());
    }
    h
}

/// What a frame shows of the strip: the arrows' AccessKit nodes by
/// name (id, node) and the tabs' horizontal extents.
struct Strip {
    left: Option<(egui::accesskit::NodeId, egui::accesskit::Node)>,
    right: Option<(egui::accesskit::NodeId, egui::accesskit::Node)>,
    tabs: Vec<egui::Rangef>,
}

impl Harness {
    fn strip(&mut self) -> Strip {
        let update = self.frame(Vec::new()).expect("AccessKit is on");
        let (left_l, right_l) = (
            self.shell.t("tabs-scroll-left", &[]),
            self.shell.t("tabs-scroll-right", &[]),
        );
        let find = |label: &str| {
            update
                .nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(id, n)| (*id, n.clone()))
        };
        // Each tab's stop is followed by its close button's.
        let stops = &self.shell.focus.last.tabs;
        let tabs: Vec<egui::Rangef> = stops[..stops.len() - 1]
            .iter()
            .step_by(2)
            .map(|id| self.ctx.read_response(*id).unwrap().rect.x_range())
            .collect();
        Strip {
            left: find(&left_l),
            right: find(&right_l),
            tabs,
        }
    }

    fn bounds(node: &egui::accesskit::Node) -> egui::Rect {
        let b = node.bounds().expect("laid out");
        egui::Rect::from_min_max(
            egui::pos2(b.x0 as f32, b.y0 as f32),
            egui::pos2(b.x1 as f32, b.y1 as f32),
        )
    }

    /// The strip's visible part for tabs: after the arrows, before +.
    fn view(&mut self) -> egui::Rangef {
        let s = self.strip();
        let start = s
            .right
            .as_ref()
            .map_or(0.0, |(_, n)| Self::bounds(n).right() + 1.0);
        egui::Rangef::new(start, self.plus().left())
    }
}

/// The arrows show only with the setting on and the tabs overflowing,
/// and reserve no space otherwise (#550).
#[test]
fn tab_scroll_arrows_show_only_when_on_and_overflowing() {
    let mut off = arrows(400.0, 30, false);
    let s = off.strip();
    assert!(s.left.is_none() && s.right.is_none(), "setting off");
    // The strip's start (the panel's margin).
    let start = s.tabs[0].min;
    let mut fits = arrows(800.0, 2, true);
    let s = fits.strip();
    assert!(s.left.is_none() && s.right.is_none(), "everything fits");
    assert_eq!(s.tabs[0].min, start, "no space reserved");
    let mut over = arrows(400.0, 30, true);
    let s = over.strip();
    let (_, left) = s.left.expect("‹ by its name");
    let (_, right) = s.right.expect("› by its name");
    assert_eq!(left.role(), egui::accesskit::Role::Button);
    assert_eq!(right.role(), egui::accesskit::Role::Button);
    let (l, r) = (Harness::bounds(&left), Harness::bounds(&right));
    assert_eq!(l.left(), start, "at the strip's left end");
    assert_eq!((l.width(), r.width()), (24.0, 24.0));
    assert_eq!(l.height(), over.plus().height(), "the strip's height");
    assert!(r.left() >= l.right() - 0.5);
    assert!(
        s.tabs[0].min >= r.right() + 0.5,
        "the tabs follow the arrows"
    );
    // The + stays at the strip's end.
    let plus = over.plus();
    assert!(plus.right() <= 400.5 && plus.left() > 300.0, "{plus:?}");
    // Closing tabs until they fit hides the arrows again.
    while over.shell.ws.len() > 2 {
        over.shell.ws.close(over.shell.ws.len() - 1);
    }
    // Rectangles read back are a pass behind.
    over.frame(Vec::new());
    let s = over.strip();
    assert!(s.left.is_none() && s.right.is_none(), "fits again");
    assert_eq!(s.tabs[0].min, start);
}

/// Each arrow is disabled at its end; neither is a keyboard stop, and
/// the strip's focus cycle is unchanged (#550).
#[test]
fn tab_scroll_arrows_disabled_at_their_ends_and_not_tab_stops() {
    let mut h = arrows(400.0, 30, true);
    let s = h.strip();
    let (_, left) = s.left.unwrap();
    let (_, right) = s.right.unwrap();
    assert!(left.is_disabled(), "‹ at the start");
    assert!(!right.is_disabled());
    assert!(right.supports_action(egui::accesskit::Action::Click));
    assert!(!right.supports_action(egui::accesskit::Action::Focus));
    // Each tab and its close button, then +: nothing for the arrows.
    assert_eq!(h.shell.focus.last.tabs.len(), 2 * 30 + 1);
    h.shell.ws.activate(29);
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    let s = h.strip();
    assert!(!s.left.unwrap().1.is_disabled());
    assert!(s.right.unwrap().1.is_disabled(), "› at the end");
}

/// One click scrolls by one tab and never switches tabs (#550): ›
/// brings the first cut-off tab fully into view, ‹ brings the tab
/// before the first fully visible one to the start.
#[test]
fn tab_scroll_arrows_scroll_by_one_tab() {
    let mut h = arrows(400.0, 30, true);
    let view = h.view();
    let before = h.strip().tabs;
    let cut = before
        .iter()
        .position(|t| t.max > view.max + 0.5)
        .expect("a tab cut off");
    let (_, right) = h.strip().right.unwrap();
    h.click(Harness::bounds(&right).center());
    assert_eq!(h.shell.ws.active_index(), 0, "the active tab stays");
    let after = h.strip().tabs;
    assert!(
        (after[cut].max - view.max).abs() < 0.5,
        "tab {cut} ends at the view's end: {:?} {view:?}",
        after[cut]
    );
    let shift = before[cut].max - after[cut].max;
    assert!(shift > 0.0 && shift < before[cut].span() + 1.0, "{shift}");
    // ‹: the tab before the first fully visible one, at the start.
    let first = after.iter().position(|t| t.min >= view.min - 0.5).unwrap();
    assert!(first > 0);
    let (_, left) = h.strip().left.unwrap();
    assert!(!left.is_disabled());
    h.click(Harness::bounds(&left).center());
    let back = h.strip().tabs;
    assert!(
        (back[first - 1].min - view.min).abs() < 0.5,
        "{:?} {view:?}",
        back[first - 1]
    );
    assert_eq!(h.shell.ws.active_index(), 0);
    // From a screen reader or voice control: Click by its name.
    let (id, _) = h.strip().right.unwrap();
    let before = h.strip().tabs;
    h.frame(vec![egui::Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: id,
            data: None,
        },
    )]);
    h.frame(Vec::new());
    h.frame(Vec::new());
    let after = h.strip().tabs;
    assert!(after[0].min < before[0].min - 1.0, "scrolled right");
    assert_eq!(h.shell.ws.active_index(), 0);
}

/// A new tab that makes the strip overflow, and with it brings in the
/// arrows, is still scrolled fully into view (#550).
#[test]
fn new_tab_stays_in_view_when_the_arrows_appear() {
    let mut h = arrows(400.0, 1, true);
    for _ in 0..30 {
        let plus = h.plus();
        h.click(plus.center());
        let view = h.view();
        let s = h.strip();
        let active = s.tabs[h.shell.ws.active_index()];
        // Within a pixel: egui rounds the scroll target (as without
        // the arrows).
        assert!(
            active.min >= view.min - 1.0 && active.max <= view.max + 1.0,
            "tab {}: {active:?} in {view:?}",
            h.shell.ws.len()
        );
    }
    assert!(h.strip().right.is_some(), "the arrows are shown");
}

/// A focused close button keeps the keyboard focus when the arrows
/// appear or go before it (#550 review): ids in the strip do not
/// depend on what comes before the scrolling part.
#[test]
fn focus_stays_on_a_close_button_when_the_arrows_toggle() {
    let mut h = arrows(400.0, 9, true);
    // Tab 0's close button, focused; the arrows are shown.
    let close = h.shell.focus.last.tabs[1];
    h.ctx.memory_mut(|m| m.request_focus(close));
    h.frame(Vec::new());
    assert!(h.strip().right.is_some(), "overflowing");
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(close));
    // Wider: everything fits and the arrows go.
    h.width = 1600.0;
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    assert!(h.strip().right.is_none(), "fits");
    assert_eq!(h.shell.focus.last.tabs[1], close, "the same id");
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(close), "focus kept");
    // Narrower again: the arrows come back.
    h.width = 400.0;
    for _ in 0..3 {
        h.frame(Vec::new());
    }
    assert!(h.strip().right.is_some(), "overflowing again");
    assert_eq!(h.shell.focus.last.tabs[1], close, "the same id");
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(close), "focus kept");
}

/// Holding an arrow repeats (after 0.4 s, every 0.15 s) until its end,
/// where it is disabled (#550).
#[test]
fn holding_a_tab_scroll_arrow_repeats_to_the_end() {
    let mut h = arrows(400.0, 30, true);
    let view = h.view();
    let (_, right) = h.strip().right.unwrap();
    let at = Harness::bounds(&right).center();
    let hidden = |tabs: &[egui::Rangef]| tabs.iter().filter(|t| t.min < view.min - 0.5).count();
    h.frame(vec![egui::Event::PointerMoved(at)]);
    h.frame(vec![h.button(at, true)]);
    // 0.3 s held: only the press has scrolled.
    for _ in 0..5 {
        h.frame(Vec::new());
    }
    let one = hidden(&h.strip().tabs);
    assert!((1..=2).contains(&one), "{one}");
    // 1 s more: about six repeats.
    for _ in 0..20 {
        h.frame(Vec::new());
    }
    let more = hidden(&h.strip().tabs);
    assert!(more >= one + 4, "{one} → {more}");
    // Held long enough, it reaches the end and is disabled.
    for _ in 0..200 {
        h.frame(Vec::new());
    }
    let s = h.strip();
    assert!(s.right.unwrap().1.is_disabled(), "at the end");
    let last = *s.tabs.last().unwrap();
    assert!((last.max - view.max).abs() < 0.5, "{last:?} {view:?}");
    h.frame(vec![h.button(at, false)]);
    h.frame(Vec::new());
    assert_eq!(h.shell.ws.active_index(), 0);
}

/// Headless pictures of the tab scroll arrows for the G1 review
/// (#550): the strip drawn by egui's tessellator and a small software
/// rasterizer, in each built-in theme, at the start (› hovered) and
/// scrolled (‹ hovered), at 100 % and 200 %, with the setting off for
/// reference. Not a check; run alone, as the theme is global:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// tab_scroll_arrow_pictures -- --ignored --test-threads=1`.
#[test]
#[ignore = "writes pictures for review"]
fn tab_scroll_arrow_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let themes: [(&str, &'static theme::Palette); 4] = [
        ("light", &theme::LIGHT),
        ("dark", &theme::DARK),
        ("hc-dark", &theme::HIGH_CONTRAST),
        ("hc-light", &theme::LIGHT_HIGH_CONTRAST),
    ];
    for (name, palette) in themes {
        for ppp in [1.0, 2.0] {
            if ppp == 2.0 && name != "light" && name != "hc-dark" {
                continue;
            }
            for on in [true, false] {
                if !on && (ppp != 1.0 || name != "light") {
                    continue;
                }
                let mut h = arrows_with(520.0, 30, on, true);
                theme::set_override(&h.ctx, Some(palette));
                h.ctx.set_pixels_per_point(ppp);
                for _ in 0..4 {
                    h.frame(Vec::new());
                }
                let tag = format!("{name}-{}x", ppp as u32);
                if !on {
                    shoot(&mut h, None, &dir.join(format!("{tag}-setting-off.png")));
                    continue;
                }
                let s = h.strip();
                let right = Harness::bounds(&s.right.unwrap().1).center();
                shoot(&mut h, Some(right), &dir.join(format!("{tag}-start.png")));
                for _ in 0..3 {
                    h.click(right);
                }
                let left = Harness::bounds(&h.strip().left.unwrap().1).center();
                shoot(&mut h, Some(left), &dir.join(format!("{tag}-scrolled.png")));
            }
        }
    }
    let mut fits = arrows_with(520.0, 2, true, true);
    theme::set_override(&fits.ctx, Some(&theme::LIGHT));
    shoot(&mut fits, None, &dir.join("light-1x-fits.png"));
    theme::set_override(&fits.ctx, None);
    // Settings › Appearance with the check box and its wrapped detail
    // line, in two long languages.
    for locale in ["de-DE", "fi-FI"] {
        let ctx = egui::Context::default();
        let mut textures = test_render::Textures::default();
        theme::install(&ctx);
        theme::set_override(&ctx, Some(&theme::LIGHT));
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings {
                tab_scroll_arrows: true,
                ..Settings::default()
            },
            None,
        );
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Appearance;
        shell.font_families = Some(text3_app::fonts::FontList {
            recommended: vec!["Menlo".into()],
            others: Vec::new(),
        });
        let size = egui::vec2(900.0, 640.0);
        let mut last = None;
        for i in 0..5 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                time: Some(i as f64 * 0.05),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            textures.apply(&mut out.textures_delta);
            last = Some(out);
        }
        let path = dir.join(format!("settings-appearance-{locale}.png"));
        let bg = theme::LIGHT.canvas;
        test_render::save(&ctx, last.unwrap(), size, bg, &textures, &path);
        theme::set_override(&ctx, None);
    }
}

/// One frame of `h` with the pointer at `hover`, as the window draws
/// the strip, rasterized to `path` (see [`test_render`]).
fn shoot(h: &mut Harness, hover: Option<egui::Pos2>, path: &std::path::Path) {
    let at = hover.unwrap_or(egui::pos2(-10.0, -10.0));
    let size = egui::vec2(h.width, 46.0);
    // Hover settles over a few frames.
    let mut last = None;
    for _ in 0..4 {
        h.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(h.time),
            events: vec![egui::Event::PointerMoved(at)],
            ..Default::default()
        };
        let shell = &mut h.shell;
        let mut out = h.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            let fill = theme::palette(&ctx).surface;
            egui::Panel::top("tabs")
                .frame(egui::Frame::NONE.fill(fill))
                .show(ui, |ui| shell.tab_bar(ui, &ctx));
            shell.focus.end_frame(&ctx);
        });
        h.textures.as_mut().unwrap().apply(&mut out.textures_delta);
        last = Some(out);
    }
    let bg = theme::palette(&h.ctx).surface;
    let textures = h.textures.as_ref().unwrap();
    test_render::save(&h.ctx, last.unwrap(), size, bg, textures, path);
}

#[test]
fn double_click_on_the_empty_strip_opens_a_new_tab() {
    let mut h = Harness::new(800.0);
    let plus = h.plus();
    let empty = egui::pos2(700.0, plus.center().y);
    h.click(empty);
    assert_eq!(h.shell.ws.len(), 1, "a single click does nothing");
    h.frame(vec![egui::Event::PointerMoved(empty)]);
    for _ in 0..2 {
        h.frame(vec![h.button(empty, true)]);
        h.frame(vec![h.button(empty, false)]);
    }
    h.frame(Vec::new());
    assert_eq!(h.shell.ws.len(), 2);
}
