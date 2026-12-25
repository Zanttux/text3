use super::*;

/// Edit › Markdown formats Markdown source, and does nothing in other
/// files (its shortcuts insert nothing there).
#[test]
fn bold_in_markdown_only() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.md");
    let txt = dir.path().join("a.txt");
    std::fs::write(&md, "a word\n").unwrap();
    std::fs::write(&txt, "a word\n").unwrap();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    s.open(&md);
    s.editor_mut().select(3..3);
    s.dispatch(MenuAction::MdBold, &ctx);
    assert_eq!(s.editor().document().rope().to_string(), "a **word**\n");
    s.dispatch(MenuAction::MdHeading, &ctx);
    assert_eq!(s.editor().document().rope().to_string(), "# a **word**\n");
    assert_eq!(
        s.status.as_ref().map(|m| m.0.as_str()),
        Some("Heading level 1.")
    );
    s.open(&txt);
    assert!(!s.enabled(MenuAction::MdBold));
    s.dispatch(MenuAction::MdBold, &ctx);
    assert_eq!(s.editor().document().rope().to_string(), "a word\n");
}

/// A 200 KiB Markdown file, above the old 64 KiB limit, opens with the
/// preview beside it; one of 300 KiB opens as the source (#436).
#[test]
fn markdown_up_to_256_kib_opens_split() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = md_shell();
    for (kib, split) in [(200, true), (300, false)] {
        let path = dir.path().join(format!("{kib}.md"));
        std::fs::write(&path, "word ".repeat(kib * 1024 / 5)).unwrap();
        s.open(&path);
        let id = s.ws.active().id;
        let want = if split {
            PaneContent::EditorAndPreview
        } else {
            PaneContent::Editor
        };
        assert_eq!(s.pane_mode(id, Some(1200.0)), want, "{kib} KiB");
    }
}

/// Files in the new default range (#436) open in Split and their edits
/// are parsed on the worker: the frame of an edit still shows the last
/// model, a later one the edit.
#[test]
fn split_markdown_up_to_the_limit_parses_edits_in_the_background() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let mut s = md_shell();
    for kib in [100, 200, 250] {
        let path = dir.path().join(format!("{kib}.md"));
        let section = "## Section\n\nSome *text* and a [link](https://example.org).\n\n";
        let text = section.repeat(kib * 1024 / section.len());
        assert!(text.len() <= DEFAULT_SPLIT_MAX_BYTES);
        std::fs::write(&path, &text).unwrap();
        s.open(&path);
        let id = s.ws.active().id;
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
        let current = |s: &Shell| {
            let rev = s.ws.active().editor.document().revision();
            s.md_cache.get(&id).is_some_and(|m| m.0 == rev)
        };
        let until_current = |s: &mut Shell| {
            let start = std::time::Instant::now();
            while !current(s) {
                assert!(start.elapsed().as_secs() < 20, "{kib} KiB: no model");
                draw_pane(s, &ctx, 1200.0);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            draw_pane(s, &ctx, 1200.0);
        };
        until_current(&mut s);
        s.editor_mut().replace_range(0..0, "# Edited\n\n");
        draw_pane(&mut s, &ctx, 1200.0);
        assert!(!current(&s), "{kib} KiB: parsed on the UI thread");
        until_current(&mut s);
        assert!(
            matches!(
                &*s.md_cache[&id].1[0].kind,
                text3_markdown::BlockKind::Heading { level: 1, .. }
            ),
            "{kib} KiB: the edit is not in the model"
        );
        assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
    }
}

/// Markdown opens with source and preview side by side (#364); other
/// files, new tabs and Markdown above `DEFAULT_SPLIT_MAX_BYTES` show
/// the editor, and a mode picked for a tab stays.
#[test]
fn markdown_opens_split_unless_picked_or_too_large() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.markdown");
    let txt = dir.path().join("a.txt");
    let big = dir.path().join("big.md");
    std::fs::write(&md, "# Title\n").unwrap();
    std::fs::write(&txt, "# Title\n").unwrap();
    std::fs::write(&big, "a\n".repeat(DEFAULT_SPLIT_MAX_BYTES / 2 + 1)).unwrap();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    let untitled = s.ws.active().id;
    assert_eq!(s.pane_mode(untitled, None), PaneContent::Editor);
    s.open(&md);
    let id = s.ws.active().id;
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
    assert!(s.item_state(MenuAction::MarkdownSplit).checked);
    // Too narrow for two columns: the source until it is wider.
    assert_eq!(s.pane_mode(id, Some(500.0)), PaneContent::Editor);
    s.dispatch(MenuAction::MarkdownSource, &ctx);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    assert!(s.item_state(MenuAction::MarkdownSource).checked);
    s.open(&txt);
    assert_eq!(
        s.pane_mode(s.ws.active().id, Some(1200.0)),
        PaneContent::Editor
    );
    // The picked mode is still there on going back.
    s.open(&md);
    assert_eq!(s.ws.active().id, id);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    s.open(&big);
    let big_id = s.ws.active().id;
    assert_eq!(s.pane_mode(big_id, Some(1200.0)), PaneContent::Editor);
    // Picked explicitly, it is shown.
    s.dispatch(MenuAction::MarkdownSplit, &ctx);
    assert_eq!(
        s.pane_mode(big_id, Some(1200.0)),
        PaneContent::EditorAndPreview
    );
}

fn md_shell() -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    )
}

/// Draws the active tab in one pane `width` points wide, in a window
/// 1400 points wide (as with the sidebar or outline open).
fn draw_pane(s: &mut Shell, ctx: &egui::Context, width: f32) {
    let id = s.ws.active().id;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1400.0, 600.0),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        ui.allocate_ui(egui::vec2(width, 600.0), |ui| {
            ui.set_max_width(width);
            s.pane_area(ui, id, 0);
        });
    });
    out.textures_delta.clear();
}

/// A Markdown file that grows past the split limit switches to the
/// source and stays there when it shrinks back, so the preview does not
/// turn off and on while editing at the limit; picking a mode clears it.
#[test]
fn markdown_past_the_split_limit_stays_source() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.md");
    let body = "a\n".repeat(DEFAULT_SPLIT_MAX_BYTES / 2);
    std::fs::write(&md, &body).unwrap();
    let mut s = md_shell();
    s.open(&md);
    let id = s.ws.active().id;
    draw_pane(&mut s, &ctx, 1200.0);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
    let end = body.len();
    s.editor_mut().replace_range(end..end, "b");
    draw_pane(&mut s, &ctx, 1200.0);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    s.editor_mut().replace_range(end..end + 1, "");
    draw_pane(&mut s, &ctx, 1200.0);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    // Picking a mode wins and forgets it.
    s.dispatch(MenuAction::MarkdownSplit, &ctx);
    assert!(!s.md_auto_source.contains(&id));
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
}

/// View › Markdown checks what the focused pane shows: the source in a
/// pane too narrow for two columns, though the window is wide.
#[test]
fn markdown_check_mark_follows_a_narrow_pane() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.md");
    std::fs::write(&md, "# Title\n").unwrap();
    let mut s = md_shell();
    s.open(&md);
    draw_pane(&mut s, &ctx, 500.0);
    assert!(s.item_state(MenuAction::MarkdownSource).checked);
    assert!(!s.item_state(MenuAction::MarkdownSplit).checked);
    // Two columns of 320 pt and the gap between them fit.
    let gap = ctx.global_style().spacing.item_spacing.x;
    draw_pane(&mut s, &ctx, 2.0 * MIN_MD_COLUMN + gap);
    assert!(s.item_state(MenuAction::MarkdownSplit).checked);
}

/// The split limit is remembered for Markdown only: a text file that was
/// once above it opens its preview when saved as Markdown (#389).
#[test]
fn large_text_file_is_not_kept_as_source_when_it_becomes_markdown() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let txt = dir.path().join("a.txt");
    let body = "a\n".repeat(DEFAULT_SPLIT_MAX_BYTES / 2 + 1);
    std::fs::write(&txt, &body).unwrap();
    let mut s = md_shell();
    s.open(&txt);
    let id = s.ws.active().id;
    draw_pane(&mut s, &ctx, 1200.0);
    s.editor_mut().replace_range(0..body.len(), "# Title\n");
    let md = dir.path().join("a.md");
    assert!(matches!(s.editor_mut().save_as(&md), SaveOutcome::Saved));
    draw_pane(&mut s, &ctx, 1200.0);
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
}

/// Distraction-free mode draws the active tab in slot 0 even when another
/// pane of the split is focused: the check mark follows its width (#389).
#[test]
fn markdown_check_mark_follows_distraction_free_width() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.md");
    std::fs::write(&md, "# Title\n").unwrap();
    let mut s = md_shell();
    s.open(&md);
    draw_pane(&mut s, &ctx, 500.0);
    s.split_pane(Direction::Right);
    s.cycle_pane(true);
    assert_ne!(s.split.as_ref().unwrap().focused().slot, 0);
    s.open(&md);
    // Another pane than the focused one leaves the width alone.
    draw_pane(&mut s, &ctx, 1200.0);
    assert!(s.item_state(MenuAction::MarkdownSource).checked);
    s.dispatch(MenuAction::DistractionFree, &ctx);
    draw_pane(&mut s, &ctx, 1200.0);
    assert!(s.item_state(MenuAction::MarkdownSplit).checked);
}

/// Saving a file as Markdown shows the preview beside it; saving
/// Markdown as another type shows the editor alone.
#[test]
fn save_as_to_and_from_markdown() {
    let dir = tempfile::tempdir().unwrap();
    let txt = dir.path().join("a.txt");
    std::fs::write(&txt, "# Title\n").unwrap();
    let mut s = md_shell();
    s.open(&txt);
    let id = s.ws.active().id;
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
    let md = dir.path().join("a.md");
    assert!(matches!(s.editor_mut().save_as(&md), SaveOutcome::Saved));
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::EditorAndPreview);
    let back = dir.path().join("b.txt");
    assert!(matches!(s.editor_mut().save_as(&back), SaveOutcome::Saved));
    assert_eq!(s.pane_mode(id, Some(1200.0)), PaneContent::Editor);
}

/// A tab's first preview waits a frame, so opening shows the text
/// without the parse and layout; the next frame has it (#364).
#[test]
fn first_preview_of_a_tab_waits_one_frame() {
    let ctx = egui::Context::default();
    let dir = tempfile::tempdir().unwrap();
    let md = dir.path().join("a.md");
    std::fs::write(&md, "# Title\n\ntext\n").unwrap();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    s.open(&md);
    let id = s.ws.active().id;
    let frame = |s: &mut Shell| {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| s.preview_area(ui, id, 0));
        out.textures_delta.clear();
        out.viewport_output
            .values()
            .any(|v| v.repaint_delay.is_zero())
    };
    assert!(frame(&mut s), "asks for the next frame");
    assert!(!s.md_cache.contains_key(&id));
    frame(&mut s);
    assert!(s.md_cache.contains_key(&id));
}
