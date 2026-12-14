use super::*;
use text3_app::session::Session;

/// The whole window, headless.
fn frame(shell: &mut Shell, ctx: &egui::Context, frame: &mut eframe::Frame, time: &mut f64) {
    *time += 0.05;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 600.0),
        )),
        time: Some(*time),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| eframe::App::ui(shell, ui, frame));
    out.textures_delta.clear();
}

/// A shell with `left.rs` and `right.rs` (`right_bytes` long) side by
/// side, the left pane focused.
fn split_shell(dir: &std::path::Path, right_bytes: usize) -> (Shell, [TabId; 2]) {
    let left = dir.join("left.rs");
    let right = dir.join("right.rs");
    std::fs::write(&left, "fn main() {}\n").unwrap();
    let mut big = "// x\n".repeat(right_bytes / 5 + 1);
    big.truncate(right_bytes);
    std::fs::write(&right, big).unwrap();
    let mut ws = Workspace::new(None);
    let r = ws.open(&right).unwrap();
    let r = ws.tabs()[r].id;
    let l = ws.open(&left).unwrap();
    let l = ws.tabs()[l].id;
    let mut shell = Shell::new(
        ws,
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let mut split = Panes::new(l);
    split.split(Direction::Right, r);
    split.set_focus(0);
    shell.set_split(Some(split));
    assert_eq!(shell.ws.active().id, l);
    (shell, [l, r])
}

/// Runs only the highlighting step; whether it asked for a repaint.
fn syntax_frame(shell: &mut Shell, ctx: &egui::Context) -> bool {
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        shell.update_syntax(ui.ctx());
    });
    out.textures_delta.clear();
    out.viewport_output
        .values()
        .any(|v| v.repaint_delay != std::time::Duration::MAX)
}

/// A file too large to highlight stays plain without keeping the
/// window drawing frames, in an unfocused pane or the focused one.
#[test]
fn a_pane_too_large_to_highlight_lets_the_window_idle() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, [left, right]) = split_shell(dir.path(), MAX_BYTES + 1);
    let ctx = egui::Context::default();
    for focus in [left, right] {
        let i = shell.ws.position(focus).unwrap();
        shell.ws.activate(i);
        let pane = (focus == right) as usize;
        shell.split.as_mut().unwrap().set_focus(pane);
        // Frames until the left pane's colours are in (the worker
        // wakes the window for them) and no frame asks for another.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while syntax_frame(&mut shell, &ctx)
            | !shell.spans.get(&left).is_some_and(|(_, s)| !s.is_empty())
        {
            assert!(
                std::time::Instant::now() < deadline,
                "still asking for frames"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(!syntax_frame(&mut shell, &ctx));
        assert!(shell.spans.get(&left).is_some_and(|(_, s)| !s.is_empty()));
        assert!(!shell.spans.contains_key(&right));
        assert!(!shell.requested.contains_key(&right));
    }
}

/// The workload driver's readiness signal (#600): set once the
/// current text's highlighting is in, cleared by an edit until the
/// edited text's is; a tab too large to highlight never has it.
#[test]
fn highlighted_follows_the_latest_result() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, [left, right]) = split_shell(dir.path(), MAX_BYTES + 1);
    let ctx = egui::Context::default();
    assert!(!shell.highlighted(left));
    // The worker wakes the window when a result is in (#512), so
    // run frames until the tab is highlighted rather than until the
    // window stops asking for frames.
    let until_highlighted = |shell: &mut Shell| {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            syntax_frame(shell, &ctx);
            if shell.highlighted(left) {
                break;
            }
            assert!(std::time::Instant::now() < deadline, "never highlighted");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    until_highlighted(&mut shell);
    assert!(!shell.highlighted(right));
    shell.editor_mut().execute(Command::Insert("x".into()));
    assert!(!shell.highlighted(left));
    until_highlighted(&mut shell);
}

/// Panes hidden by distraction-free mode or a log viewer or
/// comparison in front are not highlighted until they are shown.
#[test]
fn hidden_panes_wait_until_the_split_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let (mut shell, [left, right]) = split_shell(dir.path(), 100);
    let ctx = egui::Context::default();
    shell.focus_mode = Some(false);
    syntax_frame(&mut shell, &ctx);
    assert!(shell.requested.contains_key(&left));
    assert!(!shell.requested.contains_key(&right));
    shell.focus_mode = None;
    let i = shell.ws.position(left).unwrap();
    shell.ws.tab_mut(i).unwrap().viewer = true;
    syntax_frame(&mut shell, &ctx);
    assert!(!shell.requested.contains_key(&right));
    shell.ws.tab_mut(i).unwrap().viewer = false;
    syntax_frame(&mut shell, &ctx);
    assert!(shell.requested.contains_key(&right));
}

/// A split session restored at start-up highlights the tab in every
/// pane, not only in the focused one, without the focus moving (#426).
#[test]
fn a_restored_split_highlights_every_pane() {
    for focus in [0, 1] {
        let dir = tempfile::tempdir().unwrap();
        let paths = ["left.rs", "right.rs"].map(|n| dir.path().join(n));
        for p in &paths {
            std::fs::write(p, "fn main() {\n    let x = 1; // one\n}\n").unwrap();
        }
        // The session as the previous run saved it.
        let mut before = Workspace::new(None);
        let ids = paths.each_ref().map(|p| {
            let i = before.open(p).unwrap();
            before.tabs()[i].id
        });
        let mut split = Panes::new(ids[0]);
        split.split(Direction::Right, ids[1]);
        split.set_focus(focus);
        let text = before.session(Some(&split)).encode();
        assert!(text.contains("split=right"), "{text}");

        let session = Session::decode(&text).unwrap();
        let mut ws = Workspace::new(None);
        let split = ws.restore_session(&session, true).unwrap();
        let mut shell = Shell::new(
            ws,
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            2,
            None,
            Settings::default(),
            None,
        );
        shell.set_split(Some(split));
        let tabs: Vec<TabId> = shell
            .split
            .as_ref()
            .unwrap()
            .panes()
            .map(|p| p.tab)
            .collect();
        assert_eq!(tabs.len(), 2);
        let focused = shell.split.as_ref().unwrap().focused().tab;
        assert_eq!(focused, tabs[focus]);

        let ctx = egui::Context::default();
        let mut eframe_frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let highlighted = |s: &Shell, id: TabId| {
            let i = s.ws.position(id).unwrap();
            let rev = s.ws.tabs()[i].editor.document().revision();
            let latest = s.requested.get(&id).filter(|a| a.revision == rev);
            s.spans.get(&id).is_some_and(|(seq, spans)| {
                latest.is_some_and(|a| a.seq == *seq) && !spans.is_empty()
            })
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            frame(&mut shell, &ctx, &mut eframe_frame, &mut time);
            if tabs.iter().all(|&id| highlighted(&shell, id)) {
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "focus={focus}: pane highlighted {:?}",
                tabs.iter()
                    .map(|&id| highlighted(&shell, id))
                    .collect::<Vec<_>>()
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        // Nothing moved the focus to get there.
        assert_eq!(shell.split.as_ref().unwrap().focused().tab, focused);
        assert_eq!(shell.ws.active().id, focused);
    }
}
