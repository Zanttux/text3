use super::*;

/// Toggle, Next with wrap-around, and a mark gone with its line.
#[test]
fn toggle_next_and_follow_edits() {
    let ctx = egui::Context::default();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    );
    s.editor_mut().replace_range(0..0, "a\nb\nc\nd\n");
    s.editor_mut().go_to(1, 0);
    s.dispatch(MenuAction::ToggleBookmark, &ctx);
    assert_eq!(s.status.as_ref().unwrap().0, "Bookmark added on line 2.");
    s.editor_mut().go_to(3, 0);
    s.dispatch(MenuAction::ToggleBookmark, &ctx);
    s.dispatch(MenuAction::NextBookmark, &ctx);
    let line = |s: &Shell| {
        let ed = s.editor();
        ed.document()
            .rope()
            .char_to_line(ed.selections().primary().head)
    };
    assert_eq!(line(&s), 1, "wrapped to the first");
    assert_eq!(
        s.status.as_ref().unwrap().0,
        "Wrapped to the first bookmark."
    );
    // Delete line "b": its bookmark goes with it.
    s.editor_mut().replace_range(2..4, "");
    let tab = s.ws.active_mut();
    assert_eq!(tab.marks.lines(tab.editor.document()), [2]);
    s.dispatch(MenuAction::ClearBookmarks, &ctx);
    s.dispatch(MenuAction::NextBookmark, &ctx);
    assert_eq!(
        s.status.as_ref().unwrap().0,
        "This document has no bookmarks."
    );
}
