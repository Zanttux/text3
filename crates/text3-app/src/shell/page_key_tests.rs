use super::*;
use egui::{Event, Key, Modifiers};

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    time: f64,
    _dir: tempfile::TempDir,
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

impl Harness {
    /// The log viewer on a 1,000-line log, indexed.
    fn log() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        let text: String = (1..=1000).map(|n| format!("line {n:04}\n")).collect();
        std::fs::write(&path, text).unwrap();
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
            time: 0.0,
            _dir: dir,
        };
        let ctx = h.ctx.clone();
        h.shell.open_log(&path, &ctx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while h.shell.active_log().unwrap().line_count() < 1000
            || h.shell.active_log().unwrap().progress().is_some()
        {
            assert!(std::time::Instant::now() < deadline, "log not indexed");
            h.frame(Vec::new());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        h.shell.active_log_mut().unwrap().follow = false;
        h.settle();
        h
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
            egui::CentralPanel::default().show(ui, |ui| {
                shell.log_area(ui);
            });
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    fn settle(&mut self) -> egui::accesskit::TreeUpdate {
        self.frame(Vec::new());
        self.frame(Vec::new())
    }

    /// One frame of the tab strip; returns the AccessKit update.
    fn tabs_frame(&mut self) -> egui::accesskit::TreeUpdate {
        self.time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 400.0),
            )),
            time: Some(self.time),
            ..Default::default()
        };
        let shell = &mut self.shell;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            egui::Panel::top("tabs").show(ui, |ui| shell.tab_bar(ui, &ctx));
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    }

    /// The labels of the tab strip's tabs.
    fn tab_labels(&mut self) -> Vec<String> {
        self.tabs_frame();
        self.tabs_frame()
            .nodes
            .into_iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Tab)
            .filter_map(|(_, n)| n.label().map(str::to_owned))
            .collect()
    }

    /// The first log line on screen (rows are labelled "line NNNN").
    fn first_line(&mut self) -> usize {
        let update = self.settle();
        update
            .nodes
            .iter()
            .filter_map(|(_, n)| {
                let text = n.label().or(n.value())?;
                text.trim().strip_prefix("line ")?.parse().ok()
            })
            .min()
            .unwrap()
    }

    fn press(&mut self, k: Key, m: Modifiers) -> usize {
        self.frame(vec![key(k, m)]);
        self.first_line()
    }

    fn focus_rows(&mut self) {
        self.ctx.memory_mut(|m| m.request_focus(log_rows_id()));
        self.settle();
    }
}

/// Page keys scroll the log by a screen less one row, also from the
/// filter field; paging back up stops Follow (#216).
#[test]
fn log_viewer_pages_and_stops_following() {
    let mut h = Harness::log();
    assert_eq!(h.first_line(), 1);
    let after_one = h.press(Key::PageDown, Modifiers::NONE);
    assert!(after_one > 5, "Page Down moved to {after_one}");
    let after_two = h.press(Key::PageDown, Modifiers::NONE);
    assert_eq!(after_two - after_one, after_one - 1, "pages are equal");
    h.shell.active_log_mut().unwrap().follow = true;
    assert_eq!(h.press(Key::PageUp, Modifiers::NONE), after_one);
    assert!(!h.shell.active_log().unwrap().follow);

    // From the filter field: Page keys scroll, the edge keys stay
    // with the field.
    h.ctx.memory_mut(|m| m.request_focus(log_filter_id()));
    h.settle();
    assert_eq!(h.press(Key::PageDown, Modifiers::NONE), after_two);
    assert_eq!(h.press(Key::Home, Modifiers::COMMAND), after_two);

    // With the rows focused: lines and document ends.
    h.focus_rows();
    assert_eq!(h.press(Key::ArrowDown, Modifiers::NONE), after_two + 1);
    let end = h.press(Key::End, Modifiers::COMMAND);
    assert!(end > 950, "end shows {end}");
    assert_eq!(h.press(Key::Home, Modifiers::COMMAND), 1);
}

/// How far the preview is scrolled down, as last drawn (negated, so
/// it reads like the content's top edge).
fn content_top(ctx: &egui::Context, id: TabId) -> f32 {
    let key = preview_focus_id(id, 0).with("offset");
    -ctx.data(|d| d.get_temp::<f32>(key)).unwrap()
}

fn preview_frame(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<Event>,
) -> egui::accesskit::TreeUpdate {
    preview_frame_sized(shell, ctx, time, events, 800.0).0
}

/// A preview frame in a window `width` pt wide; also whether egui
/// asked for the next frame right away.
fn preview_frame_sized(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<Event>,
    width: f32,
) -> (egui::accesskit::TreeUpdate, bool) {
    preview_frame_in(shell, ctx, time, events, egui::vec2(width, 400.0))
}

/// A preview frame in a window of `size` pt; also whether egui asked
/// for the next frame right away.
fn preview_frame_in(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<Event>,
    size: egui::Vec2,
) -> (egui::accesskit::TreeUpdate, bool) {
    *time += 0.05;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        time: Some(*time),
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        egui::CentralPanel::default().show(ui, |ui| {
            let id = shell.ws.active().id;
            shell.preview_area(ui, id, 0);
        });
    });
    out.textures_delta.clear();
    let again = out
        .viewport_output
        .values()
        .any(|v| v.repaint_delay.is_zero());
    (out.platform_output.accesskit_update.unwrap(), again)
}

/// Page keys scroll the focused preview and the caret sync does not
/// undo it on later frames (#216).
#[test]
fn preview_pages_and_keeps_its_position() {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let text: String = (1..=200).map(|n| format!("Paragraph {n:03}\n\n")).collect();
    shell.editor_mut().replace_range(0..0, &text);
    shell.editor_mut().set_selection(0, 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    let start = {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        content_top(&ctx, id)
    };
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::PageDown, Modifiers::NONE)],
    );
    let paged = {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        content_top(&ctx, id)
    };
    assert!(start - paged > 200.0, "moved {}", start - paged);
    assert!(
        start - paged < 400.0 - 24.0,
        "more than a screen: {}",
        start - paged
    );
    for _ in 0..5 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let later = {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        content_top(&ctx, id)
    };
    assert_eq!(later, paged, "the caret sync moved the preview back");
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::Home, Modifiers::COMMAND)],
    );
    let top = {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        content_top(&ctx, id)
    };
    assert_eq!(top, start);
}

/// A focused link keeps focus when Page Down scrolls it out of view,
/// although the preview lays out only the blocks in view (#387), so
/// paging goes on.
#[test]
fn focused_preview_link_keeps_focus_out_of_view() {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let mut text = String::from("[A link](https://example.org/)\n\n");
    text.extend((1..=200).map(|n| format!("Paragraph {n:03}\n\n")));
    shell.editor_mut().replace_range(0..0, &text);
    shell.editor_mut().set_selection(0, 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::Tab, Modifiers::NONE)],
    );
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    // The link is the preview's only focusable widget.
    let link = ctx.memory(|m| m.focused()).expect("focus");
    assert_ne!(link, preview_focus_id(id, 0), "Tab moved to the link");
    let mut tops = vec![content_top(&ctx, id)];
    for _ in 0..3 {
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::PageDown, Modifiers::NONE)],
        );
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        tops.push(content_top(&ctx, id));
        assert_eq!(ctx.memory(|m| m.focused()), Some(link), "focus lost");
    }
    for w in tops.windows(2) {
        assert!(w[0] - w[1] > 200.0, "pages moved {tops:?}");
    }
}

/// Ctrl/Cmd+End before the blocks below the view were measured still
/// goes to the very end (#387): the blocks that fill the view from the
/// end are measured, and the end is drawn at the bottom of the view.
#[test]
fn preview_end_key_reaches_the_end_before_everything_is_measured() {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    shell.editor_mut().replace_range(0..0, &uneven_markdown());
    shell.editor_mut().set_selection(0, 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let end = |shell: &mut Shell, time: &mut f64| {
        preview_frame(shell, &ctx, time, vec![key(Key::End, Modifiers::COMMAND)]);
        let update = preview_frame(shell, &ctx, time, Vec::new());
        // The lowest text drawn reaches the bottom of the 400 pt
        // window: the view is not past the content.
        let bottom = lowest_text(&update);
        assert!(bottom > 300.0, "text ends at {bottom}");
        assert!(heading_y(&update, 299).is_some(), "the last heading");
        bottom
    };
    let early = end(&mut shell, &mut time);
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured in one go");
    while !shell.md_layout[&(id, 0)].measured() {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    let settled = end(&mut shell, &mut time);
    // The last text ends where it does once everything is measured,
    // give or take the pixel the scroll area rounds its content to
    // (the view's offset differs, being made of estimates).
    assert!(
        (early - settled).abs() <= 1.0,
        "Cmd+End stopped short: the text ends at {early}, not {settled}"
    );
}

/// A model made by parsing only around an edit (#765) keeps the
/// heights of the blocks around it: once measured they are those of
/// a preview of the edited text made afresh.
#[test]
fn preview_heights_after_an_edit_equal_a_fresh_preview() {
    fn measured(shell: &mut Shell, ctx: &egui::Context) -> Vec<Option<f32>> {
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(shell, ctx, &mut time);
        while !shell.md_layout[&(id, 0)].measured() {
            preview_frame(shell, ctx, &mut time, Vec::new());
        }
        let layout = &shell.md_layout[&(id, 0)];
        (0..shell.md_cache[&id].1.len())
            .map(|i| layout.height(i))
            .collect()
    }
    let context = || {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ctx
    };
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    let ctx = context();
    measured(&mut shell, &ctx);
    // The first edit's model is the worker's first for the tab.
    let mut edited = text.clone();
    for (k, insert) in [(150, "Edited.\n\n"), (40, "```\nnew code\n```\n\n")] {
        let at = edited.find(&format!("## Heading {k}\n")).unwrap();
        shell.editor_mut().replace_range(at..at, insert);
        edited.insert_str(at, insert);
        measured(&mut shell, &ctx);
    }
    let heights = measured(&mut shell, &ctx);
    assert_eq!(
        shell.md_cache[&shell.ws.active().id].1.as_slice(),
        text3_markdown::parse(&edited).as_slice()
    );
    let fresh = measured(&mut shell_with(&edited), &context());
    assert_eq!(heights, fresh);
}

fn shell_with(text: &str) -> Shell {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    shell.editor_mut().replace_range(0..0, text);
    shell.editor_mut().set_selection(0, 0);
    shell
}

fn heading_line(text: &str, k: usize) -> usize {
    let want = format!("## Heading {k}");
    text.lines().position(|l| l == want).unwrap()
}

/// Measure a fixed number of blocks a frame on this test's thread, so that
/// what is left to measure does not depend on the computer's speed (#1330).
fn measure_a_few_per_frame() {
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(8)));
}

/// A new width (window resize, divider drag) keeps the heading at the
/// top of the view in place while the blocks above it are measured
/// again a few at a time (#387).
#[test]
fn new_width_keeps_the_top_heading_in_place() {
    measure_a_few_per_frame();
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    shell.editor_mut().go_to(heading_line(&text, 150), 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let mut update = until_current(&mut shell, &ctx, &mut time);
    for _ in 0..30 {
        update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let y = heading_y(&update, 150).expect("heading 150 drawn");
    for width in [700.0, 700.0, 640.0, 640.0, 640.0] {
        for _ in 0..4 {
            let (update, _) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), width);
            let now = heading_y(&update, 150).expect("heading 150 drawn");
            assert!((now - y).abs() < 0.5, "moved from {y} to {now} at {width}");
        }
    }
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured in one go");
}

/// Where the lowest text drawn in the preview ends.
fn lowest_text(update: &egui::accesskit::TreeUpdate) -> f64 {
    update
        .nodes
        .iter()
        .filter(|(_, n)| n.role() == egui::accesskit::Role::Label)
        .filter_map(|(_, n)| n.bounds().map(|b| b.y1))
        .fold(f64::MIN, f64::max)
}

/// Dragging to the end before everything is measured (no key, so the
/// view is found at the end) ends at the real end too, and stays
/// there, the last text not moving by a pixel, while the blocks above
/// are measured (#387, #819).
#[test]
fn view_at_the_end_stays_at_the_end_while_measuring() {
    stays_at_the_end_measuring(1..=5);
}

#[test]
fn view_at_the_end_stays_at_the_end_while_measuring_6_to_10() {
    stays_at_the_end_measuring(6..=10);
}

#[test]
fn view_at_the_end_stays_at_the_end_while_measuring_11_to_17() {
    stays_at_the_end_measuring(11..=17);
}

#[test]
fn view_at_the_end_stays_at_the_end_while_measuring_18_to_25() {
    stays_at_the_end_measuring(18..=25);
}

/// Blocks a frame measures: a count, not the time a frame may spend (3
/// or 8 ms), so a slow runner takes the same frames as a fast one; and
/// every count up to 25 (four tests, run in parallel), as where the sums
/// of heights with half a pixel in them fall on the pixel grid depends
/// on it (#816, #819). Wheeled in one frame and in three.
fn stays_at_the_end_measuring(counts: std::ops::RangeInclusive<usize>) {
    for per_frame in counts {
        preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(per_frame)));
        for wheels in [1, 3] {
            view_stays_at_the_end(per_frame, wheels, 1.0, || {});
        }
    }
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(None));
}

/// The same at the scale factors of real screens: the sums of heights
/// the end is rounded from fall on a coarser or finer pixel grid there
/// (#893). A few counts and both wheel styles, not all 25 as at 1.0.
#[test]
fn view_stays_at_the_end_at_1_25_px_per_pt() {
    stays_at_the_end_at(1.25);
}

#[test]
fn view_stays_at_the_end_at_1_5_px_per_pt() {
    stays_at_the_end_at(1.5);
}

#[test]
fn view_stays_at_the_end_at_2_px_per_pt() {
    stays_at_the_end_at(2.0);
}

fn stays_at_the_end_at(ppp: f32) {
    for per_frame in [3, 8] {
        preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(per_frame)));
        for wheels in [1, 3] {
            view_stays_at_the_end(per_frame, wheels, ppp, || {});
        }
    }
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(None));
}

/// Fonts installed in another context (another window, or another test
/// run in parallel) are not this preview's: its blocks keep their heights
/// and a view at the end stays there (#816). The font install count was
/// process-wide, so a parallel test installing fonts while the wheel
/// glided made the preview measure every block again, and the view moved
/// 1 px in a full parallel `cargo test` now and then. The install comes
/// in a frame of the glide, where it moved the view every time.
#[test]
fn fonts_of_another_context_do_not_move_the_preview() {
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(8)));
    let frames = std::cell::Cell::new(0);
    view_stays_at_the_end(8, 3, 1.0, || {
        frames.set(frames.get() + 1);
        if frames.get() == 12 {
            let ctx = egui::Context::default();
            apply_editor_font(&ctx, None, &UiFonts::default());
        }
    });
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(None));
}

/// Wheeled to the end in `wheels` frames, `per_frame` blocks measured a
/// frame; `between` runs before each frame after the first model is in.
fn view_stays_at_the_end(per_frame: usize, wheels: usize, ppp: f32, between: impl Fn()) {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(ppp);
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    let wheel = || {
        vec![
            Event::PointerMoved(egui::pos2(400.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -1.0e7),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ]
    };
    let case = format!("{per_frame} a frame, wheeled in {wheels}, {ppp} px per pt");
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
    // Wheeled far down: the view lands on the estimated end, and the
    // wheel glides on for some frames, egui pushing the view to the
    // end it finds in each of them. Whatever the frames measure, the
    // end once in view stays where it is, to the pixel.
    let mut shown: Vec<f64> = Vec::new();
    for _ in 0..wheels {
        between();
        let update = preview_frame(&mut shell, &ctx, &mut time, wheel());
        if heading_y(&update, 299).is_some() {
            shown.push(lowest_text(&update));
        }
    }
    for _ in 0..200 {
        if !ctx.input(|i| i.is_scrolling()) {
            break;
        }
        between();
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        if heading_y(&update, 299).is_some() {
            shown.push(lowest_text(&update));
        }
    }
    assert!(!ctx.input(|i| i.is_scrolling()), "the wheel never stopped");
    between();
    let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(
        !shell.md_layout[&(id, 0)].measured(),
        "{case}: measured while the wheel glided"
    );
    // On the pixel grid the text is drawn on: the end is rounded to it
    // while measuring, and not once everything is measured, so at a
    // fractional scale factor they differ by under half a pixel in the
    // accessibility tree and not on the screen (#893).
    let px = |y: f64| (y * ppp as f64).round();
    let early = px(lowest_text(&update));
    assert!(heading_y(&update, 299).is_some(), "the last heading");
    while !shell.md_layout[&(id, 0)].measured() {
        between();
        update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(
            early,
            px(lowest_text(&update)),
            "moved while measuring, {case}"
        );
    }
    between();
    preview_frame(&mut shell, &ctx, &mut time, wheel());
    for _ in 0..3 {
        between();
        update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    // The real end is where the view showed it while measuring.
    let late = px(lowest_text(&update));
    assert_eq!(early, late, "stopped short of the end, {case}");
    for (frame, y) in shown.iter().enumerate() {
        assert_eq!(
            px(*y),
            late,
            "moved while the wheel glided, {case}, frame {frame}"
        );
    }
}

/// A slow trackpad scroll up from the end, 2 px a frame, leaves the
/// end while the blocks above are measured, the text following the
/// fingers: the end, drawn at the view's bottom, neither holds it back
/// nor makes it jump (#819).
#[test]
fn slow_scroll_up_leaves_the_end_while_measuring() {
    scroll_up_from_the_end_measuring(2.0, 1.0);
}

/// Less than a point a frame too, at every scale: the point of the end's
/// tolerance does not take the scroll back each frame (#910).
#[test]
fn half_point_scroll_up_leaves_the_end_while_measuring() {
    for ppp in [1.0, 1.5, 2.0] {
        scroll_up_from_the_end_measuring(0.5, ppp);
    }
}

/// Wheeled to the end, then 20 trackpad frames of `dy` points up.
fn scroll_up_from_the_end_measuring(dy: f32, ppp: f32) {
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(Some(3)));
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(ppp);
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    let wheel = |dy: f32, source| {
        vec![
            Event::PointerMoved(egui::pos2(400.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, dy),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source,
            },
        ]
    };
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        wheel(-1.0e7, egui::MouseWheelSource::Wheel),
    );
    for _ in 0..200 {
        if !ctx.input(|i| i.is_scrolling()) {
            break;
        }
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let mut last = lowest_text(&preview_frame(&mut shell, &ctx, &mut time, Vec::new()));
    let start = last;
    for frame in 0..20 {
        let update = preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            wheel(dy, egui::MouseWheelSource::Trackpad),
        );
        let now = lowest_text(&update);
        // Less than a point a frame may wobble by a pixel of the grid.
        let back = if dy < 1.0 { -1.01 } else { 0.0 };
        assert!(
            (back..=f64::from(dy) + 1.0).contains(&(now - last)),
            "{ppp}x, frame {frame}: the text moved from {last} to {now}"
        );
        last = now;
    }
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
    // All of it, but for a pixel of the grid.
    let (down, all) = (last - start, f64::from(20.0 * dy));
    assert!(down >= all - 2.0, "{ppp}x: scrolled {down} pt up of {all}");

    // Returning to the very end clears the leave-end state. The end
    // must stay at the same screen position as the remaining blocks
    // above it acquire their real heights.
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        wheel(-1.0e7, egui::MouseWheelSource::Wheel),
    );
    for _ in 0..200 {
        if !ctx.input(|i| i.is_scrolling()) {
            break;
        }
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    assert!(
        !ctx.input(|i| i.is_scrolling()),
        "{ppp}x: wheel never stopped"
    );
    let returned = lowest_text(&preview_frame(&mut shell, &ctx, &mut time, Vec::new()));
    assert_eq!(returned, start, "{ppp}x: did not return to the end");
    assert!(
        !shell.md_layout[&(id, 0)].measured(),
        "{ppp}x: measured too soon"
    );
    while !shell.md_layout[&(id, 0)].measured() {
        let now = lowest_text(&preview_frame(&mut shell, &ctx, &mut time, Vec::new()));
        assert!(
            (now - returned).abs() <= f64::from(1.0 / ppp),
            "{ppp}x: end moved from {returned} to {now} while measuring"
        );
    }
    preview::tests::MEASURE_PER_FRAME.with(|m| m.set(None));
}

/// A preview at the end stays at the end through any resize, like the
/// editor: a shorter window does not cut the last paragraph off below
/// the view, a taller one or a new width keeps it at the bottom, and
/// the preview then stops asking for frames (#523).
#[test]
fn preview_at_the_end_stays_at_the_end_through_resizes() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::End, Modifiers::COMMAND)],
    );
    let frame = |shell: &mut Shell, time: &mut f64, size: egui::Vec2| {
        preview_frame_in(shell, &ctx, time, Vec::new(), size)
    };
    let tall = egui::vec2(800.0, 400.0);
    // The last text ends this far above the window's bottom edge (the
    // last paragraph is taller than the shortest views).
    let margin = |update: &egui::accesskit::TreeUpdate, size: egui::Vec2| {
        f64::from(size.y) - lowest_text(update)
    };
    // Once at the end in a shorter window, while measuring and after.
    let mut update = frame(&mut shell, &mut time, tall).0;
    assert!(heading_y(&update, 299).is_some(), "the last heading");
    let at_end = margin(&update, tall);
    assert!((0.0..40.0).contains(&at_end), "text ends {at_end} above");
    let short = egui::vec2(800.0, 300.0);
    for _ in 0..4 {
        update = frame(&mut shell, &mut time, short).0;
        let now = margin(&update, short);
        assert!(
            (now - at_end).abs() <= 1.0,
            "end cut off: {now} not {at_end}"
        );
    }
    while !shell.md_layout[&(id, 0)].measured() {
        frame(&mut shell, &mut time, tall);
    }
    let mut sizes = vec![short, egui::vec2(800.0, 250.0), tall];
    sizes.extend([700.0, 640.0, 800.0].map(|w| egui::vec2(w, 400.0)));
    sizes.extend([egui::vec2(640.0, 300.0), egui::vec2(800.0, 350.0), tall]);
    for size in sizes {
        for _ in 0..4 {
            update = frame(&mut shell, &mut time, size).0;
            let now = margin(&update, size);
            assert!(
                (now - at_end).abs() <= 1.0,
                "at {size:?} the text ends {now} above the bottom, not {at_end}"
            );
        }
    }
    // Measured again at the last width, the end still in place.
    while !shell.md_layout[&(id, 0)].measured() {
        update = frame(&mut shell, &mut time, tall).0;
        assert!((margin(&update, tall) - at_end).abs() <= 1.0, "moved");
    }
    // egui itself may ask for a frame or two more after a change.
    let quiet = (0..10).any(|_| !frame(&mut shell, &mut time, tall).1);
    assert!(quiet, "still repainting");
    for _ in 0..3 {
        assert!(!frame(&mut shell, &mut time, tall).1, "repainting again");
    }
}

/// A view scrolled up from the end in the pass that showed the end is
/// no longer at the end: a new height right after keeps it where the
/// user scrolled it (#523).
#[test]
fn preview_scrolled_up_from_the_end_stays_up_through_a_resize() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    while !shell.md_layout[&(id, 0)].measured() {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::End, Modifiers::COMMAND)],
    );
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let end = content_top(&ctx, id);
    let wheel = vec![
        Event::PointerMoved(egui::pos2(400.0, 200.0)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 300.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        },
    ];
    preview_frame(&mut shell, &ctx, &mut time, wheel);
    // The next frame is shorter; the wheel's smooth scroll ends a few
    // frames later.
    let shorter = egui::vec2(800.0, 380.0);
    for _ in 0..8 {
        preview_frame_in(&mut shell, &ctx, &mut time, Vec::new(), shorter);
    }
    let up = content_top(&ctx, id) - end;
    assert!((up - 300.0).abs() <= 1.0, "{up} pt up, not 300");
}

/// The revision the preview's model was parsed at, and the text's.
fn model_and_text(shell: &Shell) -> (Revision, Revision) {
    let tab = shell.ws.active();
    (shell.md_cache[&tab.id].0, tab.editor.document().revision())
}

/// Preview frames, a few milliseconds apart, until the preview shows
/// the current text (#435); the last frame's update.
fn until_current(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
) -> egui::accesskit::TreeUpdate {
    let start = std::time::Instant::now();
    loop {
        let update = preview_frame(shell, ctx, time, Vec::new());
        let tab = shell.ws.active();
        let text = tab.editor.document().revision();
        if shell
            .md_cache
            .get(&tab.id)
            .is_some_and(|(r, ..)| *r == text)
        {
            return update;
        }
        assert!(
            start.elapsed() < std::time::Duration::from_secs(20),
            "the preview never showed the edit"
        );
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// An edit in a large document is parsed off the UI thread: the frame
/// of the edit keeps the last model, and a later one shows the edit
/// (#435).
#[test]
fn large_document_edits_reach_the_preview_from_the_background() {
    let text = uneven_markdown();
    assert!(text.len() >= crate::mdparse::BACKGROUND_FROM);
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    until_current(&mut shell, &ctx, &mut time);
    let (before, _) = model_and_text(&shell);
    shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert_eq!(model_and_text(&shell).0, before, "parsed on the UI thread");
    let update = until_current(&mut shell, &ctx, &mut time);
    let id = shell.ws.active().id;
    assert!(matches!(
        &*shell.md_cache[&id].1[0].kind,
        text3_markdown::BlockKind::Heading { level: 1, .. }
    ));
    let drawn = update
        .nodes
        .iter()
        .any(|(_, n)| n.value() == Some("Edited title"));
    assert!(drawn, "the new heading is not drawn");
    // With accessibility on, the worker also made the blocks' screen
    // reader text (#443).
    let digest = shell.md_cache[&id].2.as_ref().unwrap();
    assert!(
        digest
            .spoken()
            .is_some_and(|t| t.starts_with("Edited title\n"))
    );
    // A small document is parsed in place, with the keystroke.
    let mut small = shell_with("# One\n\ntext\n");
    for _ in 0..3 {
        preview_frame(&mut small, &ctx, &mut time, Vec::new());
    }
    small.editor_mut().replace_range(0..0, "x");
    preview_frame(&mut small, &ctx, &mut time, Vec::new());
    let (model, text) = model_and_text(&small);
    assert_eq!(model, text);
}

/// Screen reader nodes of the preview out of view: (role, label) in
/// tree order.
fn text_nodes_of(update: &egui::accesskit::TreeUpdate) -> Vec<(egui::accesskit::Role, String)> {
    use egui::accesskit::Role;
    let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
    let mut out = Vec::new();
    let mut stack = vec![update.tree.as_ref().unwrap().root];
    while let Some(id) = stack.pop() {
        if let Some(n) = nodes.get(&id) {
            if matches!(n.role(), Role::Heading | Role::Paragraph)
                && let Some(l) = n.label()
            {
                out.push((n.role(), l.to_owned()));
            }
            stack.extend(n.children().iter().rev());
        }
    }
    out
}

/// With accessibility off no screen reader text is made, neither for
/// the first model nor by the worker after an edit (#443).
#[test]
fn no_screen_reader_text_without_accessibility() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    let mut time = 0.0;
    let mut frame = |shell: &mut Shell| {
        time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(800.0, 400.0),
            )),
            time: Some(time),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let id = shell.ws.active().id;
                shell.preview_area(ui, id, 0);
            });
        });
        out.textures_delta.clear();
        assert!(out.platform_output.accesskit_update.is_none());
    };
    let id = shell.ws.active().id;
    // The first model comes from the worker too (#387).
    let start = std::time::Instant::now();
    while !shell.md_cache.contains_key(&id) {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(2));
        frame(&mut shell);
    }
    frame(&mut shell);
    assert_eq!(shell.md_cache[&id].2.as_ref().unwrap().spoken(), None);
    assert_eq!(shell.md_layout[&(id, 0)].spoken(), None);
    shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
    let rev = shell.editor().document().revision();
    let start = std::time::Instant::now();
    while shell.md_cache[&id].0 != rev {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(2));
        frame(&mut shell);
    }
    frame(&mut shell);
    assert!(shell.md_parser.is_some(), "not parsed by the worker");
    assert_eq!(shell.md_cache[&id].2.as_ref().unwrap().spoken(), None);
    assert_eq!(shell.md_layout[&(id, 0)].spoken(), None);
}

/// The screen reader nodes are the same whether their text was made
/// on the UI thread (by the layout, for a model parsed without it) or
/// by the worker with the model (#443).
#[test]
fn screen_reader_text_from_the_worker_matches_the_ui_threads() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    // The first model, parsed while accessibility was not known to be
    // on: the layout makes the text.
    until_current(&mut shell, &ctx, &mut time);
    let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let id = shell.ws.active().id;
    assert!(shell.md_cache[&id].2.as_ref().unwrap().spoken().is_none());
    let lazy = text_nodes_of(&update);
    assert!(lazy.len() > 100, "{} nodes", lazy.len());
    // An edit undone in the same frame: the same text, now parsed by
    // the worker.
    shell.editor_mut().replace_range(0..0, "x");
    shell.editor_mut().replace_range(0..1, "");
    until_current(&mut shell, &ctx, &mut time);
    let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(shell.md_cache[&id].2.as_ref().unwrap().spoken().is_some());
    assert_eq!(text_nodes_of(&update), lazy);
}

/// A result of the worker older than the model shown is dropped: here
/// the text shrank below the background size, so the next frame
/// parsed it in place before the worker's answer was taken in (#435).
#[test]
fn older_parse_never_replaces_a_newer_one() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    until_current(&mut shell, &ctx, &mut time);
    shell.editor_mut().replace_range(0..0, "a");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    // The worker's answer, held back until the text has moved on.
    let start = std::time::Instant::now();
    let stale = loop {
        let got = shell.md_parser.as_ref().unwrap().poll().unwrap();
        if !got.is_empty() {
            break got;
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(2));
    };
    let len = shell.editor().document().rope().len_chars();
    shell.editor_mut().replace_range(100..len, "");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let (model, text) = model_and_text(&shell);
    assert_eq!(model, text, "a small text is parsed in place");
    assert!(stale.iter().all(|p| p.revision < text));
    shell.take_parsed(stale);
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert_eq!(model_and_text(&shell), (text, text));
    assert!(shell.md_cache[&shell.ws.active().id].1.len() < 5);
}

/// The outline alone (no preview) of a large document follows edits
/// from the worker too, with only the headings kept, not the blocks;
/// Go to Heading parses in place (#435).
#[test]
fn outline_alone_gets_headings_from_the_background() {
    let mut shell = shell_with(&uneven_markdown());
    let id = shell.ws.active().id;
    assert_eq!(shell.outline(true).len(), 300);
    shell.editor_mut().replace_range(0..0, "# New\n\n");
    assert_eq!(shell.outline(true).len(), 300, "parsed on the UI thread");
    let start = std::time::Instant::now();
    while shell.outline(true).len() == 300 {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(shell.outline(true)[0], (1, "New".to_owned(), 1));
    assert!(!shell.md_cache.contains_key(&id), "blocks kept");
    shell.editor_mut().replace_range(0..0, "# Newer\n\n");
    assert_eq!(shell.outline(false)[0], (1, "Newer".to_owned(), 1));
    assert!(!shell.md_cache.contains_key(&id), "blocks kept");
}

/// A tab closed while its text is parsed: the result is dropped, and
/// the other tab's preview goes on (#435).
#[test]
fn tab_closed_while_parsing() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    until_current(&mut shell, &ctx, &mut time);
    let closed = shell.ws.active().id;
    shell.editor_mut().replace_range(0..0, "a");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(shell.md_requested.contains_key(&(closed, false)));
    let i = shell.ws.new_tab();
    shell.ws.activate(i);
    shell.editor_mut().replace_range(0..0, &uneven_markdown());
    let other = shell.ws.active().id;
    // As after "Don't save" in the close dialog.
    shell.proceed(Then::CloseTab(closed), &ctx);
    assert!(shell.ws.position(closed).is_none());
    assert!(!shell.md_cache.contains_key(&closed));
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    shell.editor_mut().replace_range(0..0, "b");
    until_current(&mut shell, &ctx, &mut time);
    std::thread::sleep(std::time::Duration::from_millis(50));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(
        !shell.md_cache.contains_key(&closed),
        "a closed tab's model"
    );
    assert_eq!(model_and_text(&shell).0, model_and_text(&shell).1);
    assert_eq!(shell.ws.active().id, other);
}

/// When the worker dies (a parser panic), the preview parses in place
/// again instead of keeping its old model for good (#435).
#[test]
fn dead_worker_falls_back_to_parsing_in_place() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    shell.md_parser = crate::mdparse::MdParser::start_with(
        || {},
        |_| panic!("parser bug (expected by the test)"),
    );
    shell.editor_mut().replace_range(0..0, "# Edited title\n\n");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    until_current(&mut shell, &ctx, &mut time);
    assert!(shell.md_parser.is_none() && shell.md_parser_lost);
    // And from then on, without starting another worker.
    shell.editor_mut().replace_range(0..0, "x");
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert_eq!(model_and_text(&shell).0, model_and_text(&shell).1);
    assert!(shell.md_parser.is_none());
}

/// When the caret moved while the preview showed an older text's
/// model, the preview follows the caret again once the current model
/// is in: lines added above it moved its block (#435).
#[test]
fn caret_sync_follows_the_new_model() {
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    shell.editor_mut().go_to(heading_line(&text, 200), 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let settle = |shell: &mut Shell, ctx: &egui::Context, time: &mut f64| {
        let mut update = until_current(shell, ctx, time);
        for _ in 0..20 {
            update = preview_frame(shell, ctx, time, Vec::new());
        }
        update
    };
    let top = {
        let mut fresh = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        heading_y(&settle(&mut fresh, &ctx, &mut 0.0), 0).unwrap()
    };
    assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);
    let intro: String = (0..60).map(|n| format!("Intro {n}\n\n")).collect();
    shell.editor_mut().replace_range(0..0, &intro);
    let moved = heading_line(&format!("{intro}{text}"), 200);
    shell.editor_mut().go_to(moved, 0);
    // The edit's frame shows the old model and does not scroll in it
    // (its lines are not the caret's); the new model's frame does.
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(model_and_text(&shell).0 < model_and_text(&shell).1);
    assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);
}

/// Once a large document's edit is in the preview, nothing keeps
/// asking for frames (#435).
#[test]
fn background_parse_leaves_no_repaint_loop() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let measured = |shell: &mut Shell, time: &mut f64| {
        let mut frames = 0;
        while !shell.md_layout.get(&(id, 0)).is_some_and(|l| l.measured()) {
            preview_frame(shell, &ctx, time, Vec::new());
            frames += 1;
            assert!(frames < 5000, "never measured");
        }
    };
    // The worker the shell would start, counting its wakes, in place
    // before the first frame: a large document's first parse runs on
    // it too (#387). It sends a result before it asks for a frame, so
    // a frame may take the result before the wake comes (late on a
    // slow runner, #506).
    let woke = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    assert!(shell.md_parser.is_none(), "a worker was started already");
    shell.md_parser = crate::mdparse::MdParser::start_with(
        {
            let (ctx, woke) = (ctx.clone(), woke.clone());
            move || {
                ctx.request_repaint();
                woke.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        },
        text3_markdown::parse,
    );
    // Each parse's wake has come: what follows is the shell's own.
    let wakes = |n: usize| {
        let start = std::time::Instant::now();
        while woke.load(std::sync::atomic::Ordering::SeqCst) < n {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(20),
                "the worker never woke the UI"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    };
    until_current(&mut shell, &ctx, &mut time);
    wakes(1);
    measured(&mut shell, &mut time);
    assert_eq!(woke.load(std::sync::atomic::Ordering::SeqCst), 1);
    shell.editor_mut().replace_range(0..0, "# New\n\n");
    until_current(&mut shell, &ctx, &mut time);
    wakes(2);
    measured(&mut shell, &mut time);
    let quiet =
        (0..10).any(|_| !preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0).1);
    assert!(quiet, "still repainting");
    std::thread::sleep(std::time::Duration::from_millis(50));
    for _ in 0..3 {
        let (_, again) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
        assert!(!again, "repainting again");
    }
    // The first parse and the edit's, nothing more.
    let wakes = woke.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(wakes, 2, "parsed again");
}

/// Once every block is measured the preview stops asking for frames.
#[test]
fn preview_stops_repainting_once_measured() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let mut frames = 0;
    while !shell.md_layout.get(&(id, 0)).is_some_and(|l| l.measured()) {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        frames += 1;
        assert!(frames < 5000, "never measured");
    }
    // egui itself may ask for a frame or two more after a change.
    let quiet =
        (0..10).any(|_| !preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0).1);
    assert!(quiet, "still repainting");
    for _ in 0..3 {
        let (_, again) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
        assert!(!again, "repainting again");
    }
}

/// Tab and Shift+Tab reach links above and below the view, which are
/// not laid out with the view, and scroll to them (#387).
#[test]
fn tab_reaches_links_out_of_view() {
    let mut text = String::from("[First](https://example.org/1)\n\n");
    text.extend((1..=100).map(|n| format!("Paragraph {n:03}\n\n")));
    text.push_str("[Far](https://example.org/2)\n\n");
    text.extend((101..=200).map(|n| format!("Paragraph {n:03}\n\n")));
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    for _ in 0..3 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let tab = |shell: &mut Shell, time: &mut f64, shift: bool| {
        let m = if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        };
        preview_frame(shell, &ctx, time, vec![key(Key::Tab, m)]);
        for _ in 0..10 {
            preview_frame(shell, &ctx, time, Vec::new());
        }
        (ctx.memory(|m| m.focused()), content_top(&ctx, id))
    };
    let (first, top) = tab(&mut shell, &mut time, false);
    assert!(first.is_some_and(|f| f != preview_focus_id(id, 0)));
    let (far, down) = tab(&mut shell, &mut time, false);
    assert!(
        far.is_some() && far != first,
        "Tab did not reach the far link"
    );
    assert!(top - down > 1000.0, "not scrolled to it: {top} -> {down}");
    let (back, up) = tab(&mut shell, &mut time, true);
    assert_eq!(back, first, "Shift+Tab did not reach the first link");
    assert!(up > down + 1000.0, "not scrolled back: {down} -> {up}");
}

/// A link reached by Tab past paragraphs whose heights are far from
/// any estimate (long, wrapping, never measured) ends up in view.
#[test]
fn tab_to_a_far_link_past_unmeasured_paragraphs_shows_it() {
    let long = "word ".repeat(300);
    let mut text = String::from("[First](https://example.org/1)\n\n");
    text.extend((0..150).map(|n| format!("Paragraph {n} {long}\n\n")));
    text.push_str("[Far](https://example.org/2)\n\n");
    text.extend((0..20).map(|n| format!("After {n}\n\n")));
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    for _ in 0..2 {
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::Tab, Modifiers::NONE)],
        );
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    for _ in 0..10 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let far = ctx.memory(|m| m.focused()).expect("focus");
    let rect = ctx.read_response(far).expect("far link drawn").rect;
    assert!(
        rect.top() >= 0.0 && rect.bottom() <= 400.0,
        "far link at {rect:?}, outside the 400 pt window"
    );
}

/// A focused block out of view below is read in its place: after the
/// text before it and before the text after it.
#[test]
fn focused_block_below_the_view_keeps_reading_order() {
    let mut text: String = (1..=60).map(|n| format!("Paragraph {n:03}\n\n")).collect();
    text.push_str("[Middle](https://example.org/)\n\n");
    text.extend((61..=120).map(|n| format!("Paragraph {n:03}\n\n")));
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    // Show the link (caret on its line), focus it, back to the top.
    let line = text
        .lines()
        .position(|l| l.starts_with("[Middle]"))
        .unwrap();
    shell.editor_mut().go_to(line, 0);
    for _ in 0..20 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::Tab, Modifiers::NONE)],
    );
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let link = ctx.memory(|m| m.focused()).expect("focus");
    assert_ne!(link, preview_focus_id(id, 0));
    preview_frame(
        &mut shell,
        &ctx,
        &mut time,
        vec![key(Key::Home, Modifiers::COMMAND)],
    );
    let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert_eq!(ctx.memory(|m| m.focused()), Some(link), "focus lost");
    assert!(content_top(&ctx, id) > -1.0, "not back at the top");
    let order = tree_order(&update);
    let at = |id: egui::accesskit::NodeId| order.iter().position(|&o| o == id).unwrap();
    // The node with this text (out of view, with the blocks around it
    // in one node).
    let text_node = |want: &str| {
        update
            .nodes
            .iter()
            .find(|(_, n)| {
                n.label().is_some_and(|l| l.contains(want))
                    || n.value().is_some_and(|v| v.contains(want))
            })
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("no node {want}"))
    };
    let (before, after) = (text_node("Paragraph 060"), text_node("Paragraph 061"));
    let focus = link.accesskit_id();
    assert!(
        at(before) < at(focus) && at(focus) < at(after),
        "out of reading order"
    );
}

/// Node ids of an accessibility tree, depth first.
fn tree_order(update: &egui::accesskit::TreeUpdate) -> Vec<egui::accesskit::NodeId> {
    let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
    let mut order = Vec::new();
    let mut stack = vec![update.tree.as_ref().unwrap().root];
    while let Some(id) = stack.pop() {
        order.push(id);
        if let Some(n) = nodes.get(&id) {
            stack.extend(n.children().iter().rev());
        }
    }
    order
}

/// Opens `text` as docs/a.md in a fresh shell under `dir`, caret on
/// the line of `## Heading {k}`, and draws the preview until settled.
fn deep_preview(dir: &Path, text: &str, k: usize) -> (Shell, egui::Context, f64) {
    let docs = dir.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    let md = docs.join("a.md");
    std::fs::write(&md, text).unwrap();
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    shell.open(&md);
    let want = format!("## Heading {k}");
    let line = text.lines().position(|l| l == want).unwrap();
    shell.editor_mut().go_to(line, 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    for _ in 0..10 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    (shell, ctx, time)
}

/// Index of the first block of the preview matching `f`.
fn block_index(shell: &Shell, f: impl Fn(&text3_markdown::Block) -> bool) -> usize {
    let id = shell.ws.active().id;
    shell.md_cache[&id].1.iter().position(f).unwrap()
}

/// An image block above the view, measured while it showed the "allow"
/// note, is measured again once its folder is allowed and the image is
/// in, so scrolling up to it does not push the text down (#387).
#[test]
fn image_blocks_out_of_view_are_measured_again_when_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let pics = dir.path().join("pics");
    std::fs::create_dir_all(&pics).unwrap();
    image::RgbaImage::new(40, 300)
        .save(pics.join("tall.png"))
        .unwrap();
    let text: String = (0..60)
        .map(|k| {
            format!(
                "## Heading {k}\n\n![tall](../pics/tall.png)\n\n{}\n\n",
                "word ".repeat(200)
            )
        })
        .collect();
    let (mut shell, ctx, mut time) = deep_preview(dir.path(), &text, 40);
    let id = shell.ws.active().id;
    let pic = block_index(&shell, |b| {
        matches!(&*b.kind, text3_markdown::BlockKind::Paragraph(i)
            if matches!(i.first(), Some(text3_markdown::Inline::Image { .. })))
    });
    let height = |s: &Shell| s.md_layout[&(id, 0)].height(pic).unwrap();
    assert!(height(&shell) < 100.0, "note measured {}", height(&shell));
    // The folder the "allow" note offers: the image's, canonical.
    shell.allow_images(pics.canonicalize().unwrap());
    // The block is measured again, which starts loading the image.
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    shell.images.borrow_mut().wait(&ctx);
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(
        height(&shell) >= 300.0,
        "image block still {} pt",
        height(&shell)
    );
}

/// A table measured out of view has the height it is drawn with, so
/// scrolling up past it does not move the text below (#387).
#[test]
fn tables_out_of_view_are_measured_as_drawn() {
    let dir = tempfile::tempdir().unwrap();
    let rows: String = (0..10)
        .map(|r| format!("| c | row {r} another fairly long centred cell text |\n"))
        .collect();
    let text: String = (0..60)
        .map(|k| {
            format!(
                "## Heading {k}\n\n| Name | Description |\n|---|:---:|\n\
                 | a | a rather long sentence that is in this cell {k} |\n| b | short |\n{rows}\n"
            )
        })
        .collect();
    let (mut shell, ctx, mut time) = deep_preview(dir.path(), &text, 40);
    let id = shell.ws.active().id;
    let table = block_index(&shell, |b| {
        matches!(*b.kind, text3_markdown::BlockKind::Table { .. })
    });
    let measured = shell.md_layout[&(id, 0)].height(table).unwrap();
    // Back to the top: the table is drawn, which records its height.
    shell.editor_mut().go_to(0, 0);
    for _ in 0..10 {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let drawn = shell.md_layout[&(id, 0)].height(table).unwrap();
    assert!(
        (measured - drawn).abs() < 0.01,
        "measured {measured}, drawn {drawn}"
    );
}

/// Sections whose heights are far from any estimate: one-line
/// paragraphs that wrap many times and code blocks of up to 24 lines.
fn uneven_markdown() -> String {
    let mut s = String::new();
    for k in 0..300 {
        s.push_str(&format!("## Heading {k}\n\n"));
        s.push_str(&"word ".repeat(20 + (k * 37) % 400));
        s.push_str("\n\n");
        if k % 3 == 0 {
            s.push_str("```\n");
            for l in 0..k % 25 {
                s.push_str(&format!("line {l}\n"));
            }
            s.push_str("```\n\n");
        }
    }
    s
}

/// Where heading `k` is drawn, if it is.
fn heading_y(update: &egui::accesskit::TreeUpdate, k: usize) -> Option<f64> {
    let want = format!("Heading {k}");
    let (_, node) = update.nodes.iter().find(|(_, n)| {
        n.role() == egui::accesskit::Role::Label && n.value() == Some(want.as_str())
    })?;
    Some(node.bounds()?.y0)
}

/// Heading `k` is the first thing in the preview's view: where the
/// first heading is with the preview at its top (`top`, give or take
/// the item spacing a scroll to the heading leaves above it), and the
/// heading before it is not in view.
fn assert_heading_on_top(update: &egui::accesskit::TreeUpdate, k: usize, top: f64) {
    let y = heading_y(update, k).unwrap_or_else(|| panic!("Heading {k} not drawn"));
    assert!(
        (top..top + 8.0).contains(&y),
        "Heading {k} at {y}, top {top}"
    );
    if let Some(prev) = heading_y(update, k - 1) {
        assert!(prev < top, "Heading {} is in view at {prev}", k - 1);
    }
}

/// A screen reader reads the whole preview in document order with only
/// heading `shown` laid out among headings 0, `shown` and 299: far
/// blocks have plain-text nodes (#387), a heading's own and one for
/// the blocks up to the next heading (#443).
fn assert_text_in_document_order(update: &egui::accesskit::TreeUpdate, shown: usize) {
    use egui::accesskit::Role;
    let find = |role: Role, k: usize| {
        let want = format!("Heading {k}");
        update
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == role
                    && (n.label() == Some(want.as_str()) || n.value() == Some(want.as_str()))
            })
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("no {role:?} node for Heading {k}"))
    };
    let (above, here, below) = (
        find(Role::Heading, 0),
        find(Role::Label, shown),
        find(Role::Heading, 299),
    );
    let words = update.nodes.iter().any(|(_, n)| {
        n.role() == Role::Paragraph && n.label().is_some_and(|l| l.starts_with("word word"))
    });
    assert!(words, "no paragraph text out of view");
    // A section's blocks out of view are one node (#443).
    let section = update.nodes.iter().any(|(_, n)| {
        n.role() == Role::Paragraph
            && n.label()
                .is_some_and(|l| l.starts_with("word word") && l.contains("\nline 0\nline 1"))
    });
    assert!(section, "a section out of view is more than one node");
    // Depth-first order of the tree.
    let nodes: std::collections::HashMap<_, _> = update.nodes.iter().cloned().collect();
    let mut order = Vec::new();
    let mut stack = vec![update.tree.as_ref().unwrap().root];
    while let Some(id) = stack.pop() {
        order.push(id);
        if let Some(n) = nodes.get(&id) {
            stack.extend(n.children().iter().rev());
        }
    }
    let at = |id| order.iter().position(|&o| o == id).unwrap();
    assert!(
        at(above) < at(here) && at(here) < at(below),
        "out of document order"
    );
}

/// An edit that changes the height of a block above the view, with
/// the caret on the same line (so the caret sync does not move the
/// preview), leaves what the view shows where it was: the new model's
/// blocks are matched to the old ones and the first block in view is
/// kept in place while the edited block is measured (#387).
#[test]
fn edit_above_the_view_keeps_the_view_in_place() {
    measure_a_few_per_frame();
    let text = uneven_markdown();
    for measured in [true, false] {
        let mut shell = shell_with(&text);
        // The caret in the first section's paragraph.
        shell.editor_mut().go_to(2, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        let wheel = vec![
            Event::PointerMoved(egui::pos2(400.0, 200.0)),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -6000.0),
                phase: egui::TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            },
        ];
        preview_frame(&mut shell, &ctx, &mut time, wheel);
        // Frames until the wheel's smooth scroll has ended.
        let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let mut last = content_top(&ctx, id);
        for _ in 0..20 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            let now = content_top(&ctx, id);
            if now == last {
                break;
            }
            last = now;
        }
        while measured && !shell.md_layout[&(id, 0)].measured() {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        assert_eq!(shell.md_layout[&(id, 0)].measured(), measured);
        // The last heading drawn, and where.
        let k = (0..300)
            .rev()
            .find(|&k| heading_y(&update, k).is_some())
            .expect("a heading in view");
        assert!(k > 5, "not scrolled: heading {k}");
        let y = heading_y(&update, k).unwrap();
        let before = shell.md_layout[&(id, 0)].height(1);

        // Words typed into the first paragraph: it wraps to more lines.
        let at = shell.editor().document().rope().line_to_char(2);
        shell
            .editor_mut()
            .replace_range(at..at, &"more ".repeat(400));
        update = until_current(&mut shell, &ctx, &mut time);
        assert_eq!(heading_y(&update, k), Some(y), "moved by the new model");
        for _ in 0..400 {
            if shell.md_layout[&(id, 0)].measured() {
                break;
            }
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
            assert_eq!(heading_y(&update, k), Some(y), "moved while measuring");
        }
        for _ in 0..5 {
            update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        }
        assert_eq!(heading_y(&update, k), Some(y), "moved once measured");
        let after = shell.md_layout[&(id, 0)].height(1);
        if measured {
            assert!(
                after.unwrap() > before.unwrap() + 20.0,
                "{after:?} after {before:?}"
            );
        }
    }
}

/// Typing at the end of a paragraph that straddles the top of the view
/// (its first lines above it) leaves the text below it where it was:
/// the paragraph grows upwards (#387). On main the next heading moved
/// down by the paragraph's growth.
#[test]
fn edit_in_a_paragraph_across_the_top_keeps_the_view_in_place() {
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    // Section 2's paragraph (about a hundred words, no code block after
    // it): the caret sync puts it at the top of the view.
    let para = heading_line(&text, 2) + 2;
    shell.editor_mut().go_to(para, 0);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    while !shell.md_layout[&(id, 0)].measured() {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let synced = content_top(&ctx, id);
    // Down by 60 pt: the paragraph's first lines are above the view.
    let wheel = vec![
        Event::PointerMoved(egui::pos2(400.0, 200.0)),
        Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -60.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        },
    ];
    preview_frame(&mut shell, &ctx, &mut time, wheel);
    let mut update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    for _ in 0..20 {
        update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    }
    let down = synced - content_top(&ctx, id);
    assert!((59.0..=61.0).contains(&down), "scrolled {down} pt");
    assert!(heading_y(&update, 2).is_none(), "heading 2 still in view");
    let y = heading_y(&update, 3).expect("heading 3 in view");

    // Typed at the end of the paragraph, on the caret's line.
    let end = shell.editor().document().rope().line_to_char(para + 1) - 1;
    shell
        .editor_mut()
        .replace_range(end..end, &" more".repeat(150));
    update = until_current(&mut shell, &ctx, &mut time);
    assert_eq!(heading_y(&update, 3), Some(y), "moved by the new model");
    for _ in 0..10 {
        update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(heading_y(&update, 3), Some(y), "moved once measured");
    }
}

/// The caret sync (as after an outline jump) and heading links put
/// their block at the top of the view although the preview lays out
/// only the blocks in view and the blocks above it were never drawn
/// (#387); once measured, a frame lays out only a screenful.
#[test]
fn preview_scrolls_to_far_blocks_laying_out_only_the_view() {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let text = uneven_markdown();
    shell.editor_mut().replace_range(0..0, &text);
    let line = |k: usize| {
        let want = format!("## Heading {k}");
        text.lines().position(|l| l == want).unwrap()
    };
    // As an outline jump does: the caret to the heading's line, here
    // before the preview was ever drawn.
    shell.editor_mut().go_to(line(200), 0);
    let settle = |shell: &mut Shell, ctx: &egui::Context, time: &mut f64| {
        let mut update = until_current(shell, ctx, time);
        for _ in 0..20 {
            update = preview_frame(shell, ctx, time, Vec::new());
        }
        update
    };
    // Where the top of the view is: the first heading in a preview
    // that has not scrolled.
    let top = {
        let mut fresh = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        fresh.editor_mut().replace_range(0..0, &text);
        fresh.editor_mut().set_selection(0, 0);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        heading_y(&settle(&mut fresh, &ctx, &mut 0.0), 0).unwrap()
    };
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let update = settle(&mut shell, &ctx, &mut time);
    assert_heading_on_top(&update, 200, top);
    assert_text_in_document_order(&update, 200);

    // Every block gets measured a few at a time; then a frame lays
    // out only the blocks in view.
    let blocks = shell.md_cache[&id].1.len();
    assert!(blocks > 500, "{blocks} blocks");
    let few = (0..2000).any(|_| {
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        shell.md_layout[&(id, 0)].laid_out < 20
    });
    assert!(
        few,
        "{} blocks laid out",
        shell.md_layout[&(id, 0)].laid_out
    );
    assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 200, top);

    shell.editor_mut().go_to(line(50), 0);
    assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 50, top);
    shell.md_anchor.insert(id, "heading-250".to_owned());
    assert_heading_on_top(&settle(&mut shell, &ctx, &mut time), 250, top);
}

/// A large document's first preview is parsed off the UI thread
/// (#387): the frames until it is in draw the empty pane, then the
/// worker's model is shown.
#[test]
fn large_document_first_preview_is_parsed_in_the_background() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    // The opening frame waits; the next hands the text to the worker.
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert!(shell.md_parser.is_some(), "no worker");
    assert!(
        shell.md_requested.contains_key(&(id, false)),
        "not handed over"
    );
    let update = until_current(&mut shell, &ctx, &mut time);
    assert!(heading_y(&update, 0).is_some(), "the preview is not drawn");
    // A small document is still parsed in place, at once.
    let mut small = shell_with("# One\n\ntext\n");
    preview_frame(&mut small, &ctx, &mut time, Vec::new());
    preview_frame(&mut small, &ctx, &mut time, Vec::new());
    assert!(small.md_parser.is_none());
    let (model, text) = model_and_text(&small);
    assert_eq!(model, text);
}

/// A jump (outline, caret sync, Find) to a far heading before the
/// blocks above it are measured lays out about a view of blocks, not
/// every block above it, puts the heading at the top of the view and
/// keeps it exactly there while the blocks above are measured (#387).
#[test]
fn far_jump_before_measuring_stays_in_place() {
    measure_a_few_per_frame();
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let update = until_current(&mut shell, &ctx, &mut time);
    let top = heading_y(&update, 0).expect("heading 0 at the top");
    assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
    let jump = |shell: &mut Shell, time: &mut f64, k: usize| {
        shell.editor_mut().go_to(heading_line(&text, k), 0);
        preview_frame(shell, &ctx, time, Vec::new());
        let laid = shell.md_layout[&(id, 0)].laid_out;
        assert!(laid < 100, "{laid} blocks laid out for the jump");
        let update = preview_frame(shell, &ctx, time, Vec::new());
        assert_heading_on_top(&update, k, top);
        heading_y(&update, k).unwrap()
    };
    let y = jump(&mut shell, &mut time, 250);
    let mut frames = 0;
    while !shell.md_layout[&(id, 0)].measured() {
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(heading_y(&update, 250), Some(y), "moved while measuring");
        frames += 1;
    }
    assert!(frames > 1, "measured in one go");
    // And back up, once everything is measured.
    jump(&mut shell, &mut time, 20);

    // Find moves the caret to its match: the preview follows.
    let mut shell = shell_with(&text);
    until_current(&mut shell, &ctx, &mut time);
    shell.find.open(false, Some("Heading 180".to_owned()));
    let start = std::time::Instant::now();
    while shell.editor().selections().primary().range().is_empty() {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        shell.find_step(true);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    assert_heading_on_top(&update, 180, top);
}

/// A jump near the end before the blocks are measured, where the
/// estimates put the content's end further down than it is, never
/// leaves the view past the end: egui would spring back from there
/// for seconds, a frame each (#387).
#[test]
fn far_jump_near_the_end_never_scrolls_past_it() {
    let text = uneven_markdown();
    let mut shell = shell_with(&text);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    shell.editor_mut().go_to(heading_line(&text, 299), 0);
    let mut frames = 0;
    loop {
        let (update, again) = preview_frame_sized(&mut shell, &ctx, &mut time, Vec::new(), 800.0);
        frames += 1;
        assert!(frames < 2000, "never settled");
        // The last text never ends above the bottom of the view.
        if frames > 2 {
            let low = lowest_text(&update);
            assert!(low > 350.0, "past the end: the text ends at {low}");
        }
        if !again {
            break;
        }
    }
    assert!(shell.md_layout[&(id, 0)].measured());
}

/// Keyboard focus given to the preview of a large document before its
/// first parse is in (a preview-only tab) stays on it while the
/// worker parses, and the empty pane is already the named document
/// region (#387).
#[test]
fn preview_keeps_focus_while_the_first_parse_runs() {
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    let region = preview_focus_id(id, 0);
    ctx.memory_mut(|m| m.request_focus(region));
    let mut frames = 0;
    loop {
        let update = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        assert_eq!(ctx.memory(|m| m.focused()), Some(region), "focus lost");
        let named = update.nodes.iter().any(|(_, n)| {
            n.role() == egui::accesskit::Role::Document
                && n.label().is_some_and(|l| l.contains("Markdown Preview"))
        });
        assert!(named, "no document region");
        if shell.md_cache.contains_key(&id) {
            break;
        }
        frames += 1;
        assert!(frames < 10_000, "the preview never came");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(frames >= 2, "not parsed in the background");
}

/// Once every block is measured the preview stops asking for frames:
/// after a jump and after a width change, at 1 and 2 pixels per point.
/// A correction of half a pixel must not flip the view by a pixel back
/// and forth forever (#387).
#[test]
fn preview_goes_idle_after_jumps_and_width_changes() {
    let text = uneven_markdown();
    for ppp in [1.0, 2.0] {
        let mut shell = shell_with(&text);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        ctx.set_pixels_per_point(ppp);
        let mut time = 0.0;
        let id = shell.ws.active().id;
        until_current(&mut shell, &ctx, &mut time);
        // Frames at `width` until egui stops asking for one, which
        // must be soon once every block is measured.
        let idle = |shell: &mut Shell, time: &mut f64, width: f32, what: &str| {
            // The first frame sees the new caret line or width.
            preview_frame_sized(shell, &ctx, time, Vec::new(), width);
            // Frames that ask for another with every block measured,
            // in a row. (Fonts installed by a test running beside this
            // one measure every block again: that is not a loop.)
            let mut busy = 0;
            for frame in 0.. {
                assert!(frame < 10_000, "{what}: never idle");
                let measured = shell.md_layout[&(id, 0)].measured();
                let (_, again) = preview_frame_sized(shell, &ctx, time, Vec::new(), width);
                if !again {
                    break;
                }
                busy = if measured { busy + 1 } else { 0 };
                assert!(
                    busy < 10,
                    "{what} at {ppp} px/pt: still repainting: {:?}",
                    ctx.repaint_causes()
                );
            }
        };
        for k in [250, 120, 299] {
            shell.editor_mut().go_to(heading_line(&text, k), 0);
            idle(&mut shell, &mut time, 800.0, "jump");
        }
        for width in [700.0, 640.0, 800.0] {
            idle(&mut shell, &mut time, width, "width change");
            shell.editor_mut().go_to(heading_line(&text, 180), 0);
            idle(&mut shell, &mut time, width, "jump after a width change");
        }
    }
}

/// Page Down in the preview while blocks above the view are still
/// being measured moves the view a page: keeping the view in place
/// does not undo the key (#387).
#[test]
fn page_down_while_measuring_moves_a_page() {
    measure_a_few_per_frame();
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let id = shell.ws.active().id;
    until_current(&mut shell, &ctx, &mut time);
    ctx.memory_mut(|m| m.request_focus(preview_focus_id(id, 0)));
    // Somewhere below the blocks measured so far.
    shell
        .editor_mut()
        .go_to(heading_line(&uneven_markdown(), 200), 0);
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    preview_frame(&mut shell, &ctx, &mut time, Vec::new());
    for _ in 0..3 {
        assert!(!shell.md_layout[&(id, 0)].measured(), "measured too soon");
        let before = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        preview_frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![key(Key::PageDown, Modifiers::NONE)],
        );
        preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        let after = preview_frame(&mut shell, &ctx, &mut time, Vec::new());
        // The last line of text that started in view before the key
        // moved up by about a page.
        let tops = |u: &egui::accesskit::TreeUpdate| -> Vec<(egui::accesskit::NodeId, f64)> {
            u.nodes
                .iter()
                .filter(|(_, n)| n.role() == egui::accesskit::Role::Label)
                .filter_map(|(id, n)| n.bounds().map(|b| (*id, b.y0)))
                .collect()
        };
        let (node, y) = tops(&before)
            .into_iter()
            .filter(|(_, y)| *y < 400.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        let now = tops(&after)
            .into_iter()
            .find(|(id, _)| *id == node)
            .map(|(_, y)| y)
            .expect("the text is still drawn");
        assert!(y - now > 200.0, "moved {}", y - now);
    }
}

/// The preview's text out of view is screen reader nodes only, not
/// egui widgets (a widget each was most of the cost of a frame with
/// accessibility on, #474): still in document order, and a screen
/// reader moving to one still scrolls the preview to it.
#[test]
fn far_preview_text_is_nodes_not_widgets_and_scrolls_into_view() {
    use egui::accesskit::{Action, ActionRequest, Role, TreeId};
    let mut shell = shell_with(&uneven_markdown());
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    // The first model comes from the worker (#387).
    until_current(&mut shell, &ctx, &mut time);
    let mut settle = |shell: &mut Shell, events: Vec<Event>| {
        let mut update = preview_frame(shell, &ctx, &mut time, events);
        for _ in 0..20 {
            update = preview_frame(shell, &ctx, &mut time, Vec::new());
        }
        update
    };
    let mut update = settle(&mut shell, Vec::new());
    // Every block measured, so the scroll lands where the heading is
    // and not where it was estimated (a few blocks a frame under load).
    let tab = shell.ws.active().id;
    let start = std::time::Instant::now();
    while !shell.md_layout[&(tab, 0)].measured() {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        update = settle(&mut shell, Vec::new());
    }
    assert!(heading_y(&update, 250).is_none(), "Heading 250 in view");
    let (node, _) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Heading && n.label() == Some("Heading 250"))
        .expect("no node for Heading 250");
    // Gathered in a container that screen readers do not show.
    let parent = update
        .nodes
        .iter()
        .find(|(_, n)| n.children().contains(node))
        .map(|(_, n)| n.role());
    assert_eq!(parent, Some(Role::GenericContainer));
    // Platform adapters offer "scroll to visible" for it.
    let heading = update.nodes.iter().find(|(id, _)| id == node).unwrap();
    assert!(heading.1.supports_action(Action::ScrollIntoView));

    let request = Event::AccessKitActionRequest(ActionRequest {
        action: Action::ScrollIntoView,
        target_tree: TreeId::ROOT,
        target_node: *node,
        data: None,
    });
    let update = settle(&mut shell, vec![request]);
    assert!(
        heading_y(&update, 250).is_some(),
        "Heading 250 not scrolled into view"
    );
}

/// The row area is a named keyboard stop for screen readers.
#[test]
fn log_rows_are_a_named_focus_stop() {
    let mut h = Harness::log();
    h.focus_rows();
    let update = h.settle();
    let node = update
        .nodes
        .iter()
        .find(|(id, _)| *id == log_rows_id().accesskit_id())
        .map(|(_, n)| n)
        .expect("row area node");
    assert_eq!(node.role(), egui::accesskit::Role::Log);
    assert_eq!(node.label(), Some("Log lines"));
    assert_eq!(update.focus, log_rows_id().accesskit_id());
}

#[test]
fn a_log_is_a_read_only_tab_of_its_own() {
    let mut h = Harness::log();
    // The untouched untitled tab gave way.
    assert_eq!(h.shell.ws.len(), 1);
    assert!(h.shell.ws.active().viewer);
    assert_eq!(h.shell.display_name(), "app.log");
    assert_eq!(h.tab_labels(), ["app.log, log viewer, read-only"]);
    // Opening it again switches to it.
    let path = h.shell.active_log().unwrap().path.clone();
    let ctx = h.ctx.clone();
    h.shell.ws.new_tab();
    h.shell.open_log(&path, &ctx);
    assert_eq!(h.shell.ws.len(), 2);
    assert_eq!(h.shell.ws.active_index(), 0);
    // Document commands are off; the window's and Find stay.
    for a in [
        MenuAction::Undo,
        MenuAction::Paste,
        MenuAction::PinTab,
        MenuAction::Save,
    ] {
        assert!(!h.shell.enabled(a), "{a:?}");
    }
    for a in [MenuAction::CloseTab, MenuAction::Find, MenuAction::CopyPath] {
        assert!(h.shell.enabled(a), "{a:?}");
    }
    h.shell.dispatch(MenuAction::Find, &ctx);
    h.frame(Vec::new());
    assert_eq!(h.ctx.memory(|m| m.focused()), Some(log_filter_id()));
}

#[test]
fn a_comparison_is_a_tab_after_its_left_side() {
    let mut h = Harness::log();
    let ctx = h.ctx.clone();
    // Two documents after the log: a, b (empty, nothing to save).
    h.shell.ws.new_tab();
    h.shell.ws.new_tab();
    let a = h.shell.ws.tabs()[1].id;
    h.shell.ws.activate(1);
    // Two other documents would ask which; the log is not one.
    h.shell.dispatch(MenuAction::CompareTabs, &ctx);
    assert_eq!(h.shell.ws.active_index(), 2, "right after its left side");
    assert!(h.shell.ws.active().viewer);
    assert_eq!(h.shell.display_name(), "Untitled ↔ Untitled");
    let labels = h.tab_labels();
    assert!(
        labels
            .iter()
            .any(|l| l == "Untitled compared with Untitled"),
        "{labels:?}"
    );
    assert!(!h.shell.enabled(MenuAction::Find));
    // Again: back to the same tab, wherever it is.
    h.shell.ws.activate(1);
    h.shell.dispatch(MenuAction::CompareTabs, &ctx);
    assert_eq!(h.shell.ws.active_index(), 2);
    assert_eq!(h.shell.ws.len(), 4);
    // Closing a side closes its comparison.
    h.shell.request_close_tab(a, &ctx);
    assert_eq!(h.shell.ws.len(), 2);
    assert!(h.shell.compares.is_empty());
}

#[test]
fn find_and_replace_seed_only_from_a_selection() {
    let mut shell = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let ctx = egui::Context::default();
    shell.find.query.pattern = "previous".into();
    for (text, action) in [
        ("last line".to_owned(), MenuAction::Find),
        (format!("{}\n", "x".repeat(1_000_000)), MenuAction::Replace),
    ] {
        shell.editor_mut().execute(Command::SelectAll);
        shell.editor_mut().execute(Command::Insert(text));
        shell.editor_mut().execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        shell.dispatch(action, &ctx);
        assert_eq!(shell.find.query.pattern, "previous");
    }

    shell.editor_mut().select(0..4);
    shell.dispatch(MenuAction::Find, &ctx);
    assert_eq!(shell.find.query.pattern, "xxxx");
}
