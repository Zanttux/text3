use super::*;

struct Harness {
    shell: Shell,
    ctx: egui::Context,
    time: f64,
    width: f32,
    /// The status bar's rectangle in the last frame.
    panel: egui::Rect,
}

impl Harness {
    fn new(settings: Settings) -> Self {
        Self::with_locale(settings, "en-US")
    }

    fn with_locale(settings: Settings, locale: &str) -> Self {
        let shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            settings,
            None,
        );
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        Self {
            shell,
            ctx,
            time: 0.0,
            width: 1000.0,
            panel: egui::Rect::NOTHING,
        }
    }

    /// One frame of the status bar; returns the AccessKit update.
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
        let panel = &mut self.panel;
        let mut out = self.ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            *panel = shell.status_panel(ui);
            shell.focus.end_frame(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update
    }

    /// Frames until the counts arrive; the count item's spoken label.
    fn settle(&mut self) -> String {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        // In the harness's language: the Finnish tests waited for
        // nothing, and the count's name changed later (#562 on
        // Windows CI).
        let pending = self.shell.t("count-a11y-pending", &[]);
        loop {
            let update = self.frame(Vec::new());
            // Left to right: Ln/Col, then the count.
            let id = self.shell.focus.last.status[1];
            let label = update
                .and_then(|u| {
                    u.nodes
                        .into_iter()
                        .find(|(n, _)| *n == id.accesskit_id())
                        .and_then(|(_, node)| node.label().map(str::to_owned))
                })
                .unwrap_or_default();
            if !label.is_empty() && label != pending || std::time::Instant::now() > deadline {
                return label;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

#[test]
fn missing_file_dialog_message_keeps_its_full_accessible_name() {
    let mut h = Harness::new(Settings::default());
    h.width = 600.0;
    let message = h.shell.t("error-file-dialog-unavailable", &[]);
    h.shell.status = Some((message.clone(), true));
    let update = h.frame(Vec::new()).expect("status accessibility update");
    let labels: Vec<_> = update
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label().or(node.value()))
        .collect();
    assert!(
        labels.contains(&message.as_str()),
        "{message:?}: {labels:?}"
    );
}

#[test]
fn status_bar_shows_document_and_selection_counts() {
    let mut h = Harness::new(Settings::default());
    h.shell
        .editor_mut()
        .replace_range(0..0, "Hello world,\r\nhow are you today?\r\n");
    let label = h.settle();
    assert_eq!(label, "Characters: 30 · Words: 6");
    // Ln/Col, count, language, line endings, indentation, encoding.
    assert_eq!(h.shell.focus.last.status.len(), 6);
    h.shell.editor_mut().select(0..5);
    let label = h.settle();
    assert_eq!(label, "Characters: 5 of 30 · Words: 1 of 6");
}

/// Col counts characters as the caret steps over them: an emoji
/// sequence or a letter with an accent is one (#624); Go to Line with
/// a column lands on the same place.
#[test]
fn status_column_counts_emoji_sequences_as_one() {
    let mut h = Harness::new(Settings::default());
    let line = "a\u{2764}\u{fe0f}b👨\u{200d}👩\u{200d}👧e\u{301}c";
    h.shell.editor_mut().replace_range(0..0, line);
    h.settle();
    let id = h.shell.focus.last.status[0];
    let label = |h: &mut Harness| {
        h.frame(Vec::new())
            .and_then(|u| {
                u.nodes
                    .into_iter()
                    .find(|(n, _)| *n == id.accesskit_id())
                    .and_then(|(_, node)| node.label().map(str::to_owned))
            })
            .unwrap_or_default()
    };
    let expect = |h: &Harness, col: i64| {
        h.shell.t(
            "status-position",
            &[("line", 1.into()), ("column", col.into())],
        )
    };
    // a, ❤️, b, the family, é, c: the end is column 7.
    let end = line.chars().count();
    h.shell.editor_mut().select(end..end);
    assert!(
        label(&mut h).starts_with(&expect(&h, 7)),
        "{}",
        label(&mut h)
    );
    h.shell.editor_mut().select(3..3);
    assert!(label(&mut h).starts_with(&expect(&h, 3)), "after b");
    // Go to Line 1, column 5 (1-based): just after the family.
    h.shell.go_to_line_column(0, 4);
    assert_eq!(h.shell.editor().selections().primary().head, 9);
}

/// The Go to Line dialog takes the column as the status bar counts
/// it, and a line past the end keeps its column on the last line
/// (#624).
#[test]
fn go_to_line_dialog_counts_columns_as_the_status_bar() {
    let mut h = Harness::new(Settings::default());
    let ctx = h.ctx.clone();
    let text = "x\na\u{2764}\u{fe0f}b👨\u{200d}👩\u{200d}👧c\nlast line";
    h.shell.editor_mut().replace_range(0..0, text);
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let line2 = h.shell.editor().document().rope().line_to_char(1);
    let line3 = h.shell.editor().document().rope().line_to_char(2);
    for (query, head) in [
        // Column 4 on line 2: after a, ❤️ and b (four chars).
        ("2:4", line2 + 4),
        // Column 5: after the family (five chars more).
        ("2:5", line2 + 9),
        ("99:5", line3 + 4),
    ] {
        h.shell.dispatch(MenuAction::GoToLine, &ctx);
        h.shell.palette.set_query(query);
        // A frame of the dialog itself, Enter pressed.
        let input = egui::RawInput {
            events: vec![enter.clone()],
            ..Default::default()
        };
        let shell = &mut h.shell;
        let mut out = ctx.run_ui(input, |ui| shell.goto_palette(&ui.ctx().clone()));
        out.textures_delta.clear();
        assert_eq!(
            h.shell.editor().selections().primary().head,
            head,
            "{query}"
        );
    }
}

/// The status bar's column follows caret moves along a long line by
/// counting only what the caret passed, and agrees with a full count
/// (#624).
#[test]
fn status_column_follows_caret_moves() {
    let mut h = Harness::new(Settings::default());
    let line = "ab\u{2764}\u{fe0f}cd e\u{301} ".repeat(500);
    h.shell.editor_mut().replace_range(0..0, &line);
    let rope = h.shell.editor().document().rope().clone();
    let mut at = 0;
    for step in [7usize, 3, 900, 1, 40] {
        at = text3_core::grapheme::next_boundary(&rope, (at + step).min(rope.len_chars()));
        h.shell.editor_mut().select(at..at);
        assert_eq!(
            h.shell.caret_line_column(),
            text3_core::wrap::line_column(&rope, at)
        );
    }
    for step in [5usize, 300, 2] {
        at = text3_core::grapheme::prev_boundary(&rope, at.saturating_sub(step) + 1);
        h.shell.editor_mut().select(at..at);
        assert_eq!(
            h.shell.caret_line_column(),
            text3_core::wrap::line_column(&rope, at)
        );
    }
}

/// A caret placed inside a cluster (Find selects raw chars) and then
/// moved: the column is counted in full, not from the odd place.
#[test]
fn status_column_after_a_caret_inside_a_cluster() {
    let mut h = Harness::new(Settings::default());
    h.shell
        .editor_mut()
        .replace_range(0..0, "e\u{301}x e\u{301}y");
    let rope = h.shell.editor().document().rope().clone();
    // Find "e": the match ends inside "é".
    h.shell.editor_mut().select(0..1);
    assert_eq!(
        h.shell.caret_line_column(),
        text3_core::wrap::line_column(&rope, 1)
    );
    h.shell
        .editor_mut()
        .execute(text3_app::Command::Right { extend: false });
    let head = h.shell.editor().selections().primary().head;
    assert_eq!(
        h.shell.caret_line_column(),
        text3_core::wrap::line_column(&rope, head)
    );
    for at in [5usize, 6, 7, 2] {
        h.shell.editor_mut().select(at..at);
        assert_eq!(
            h.shell.caret_line_column(),
            text3_core::wrap::line_column(&rope, at),
            "at {at}"
        );
    }
}

/// Validating JSON names the column as the status bar counts it and
/// puts the caret there (#624).
#[test]
fn parser_errors_name_columns_as_the_status_bar() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.json");
    std::fs::write(&path, "{\"\u{2764}\u{fe0f}\u{2764}\u{fe0f}\": 1,, }\n").unwrap();
    let mut h = Harness::new(Settings::default());
    let ctx = h.ctx.clone();
    h.shell.open(&path);
    h.shell.dispatch(MenuAction::JsonValidate, &ctx);
    let (msg, error) = h.shell.status.clone().expect("a message");
    assert!(error);
    let (line, col) = h.shell.caret_line_column();
    assert_eq!(line, 0);
    assert!(
        msg.contains(&format!("{}", col + 1)),
        "{msg} (column {})",
        col + 1
    );
    // The parser's char column is two more than the clusters before.
    let head = h.shell.editor().selections().primary().head;
    let (_, chars) = text3_core::selection::line_col(h.shell.editor().document().rope(), head);
    assert_eq!(chars, col + 2, "{msg}");
}

#[test]
fn large_numbers_are_grouped() {
    let mut h = Harness::new(Settings::default());
    h.shell
        .editor_mut()
        .replace_range(0..0, &"word ".repeat(1500));
    assert_eq!(h.settle(), "Characters: 7,500 · Words: 1,500");
}

#[test]
fn clicking_the_count_opens_the_summary() {
    let mut h = Harness::new(Settings::default());
    h.shell.editor_mut().replace_range(0..0, "one two");
    h.settle();
    let id = h.shell.focus.last.status[1];
    let at = h.ctx.read_response(id).unwrap().rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.frame(vec![egui::Event::PointerMoved(at)]);
    h.frame(vec![button(true)]);
    h.frame(vec![button(false)]);
    h.frame(Vec::new());
    assert!(h.shell.counts_open, "the summary popup is open");
}

#[test]
fn the_setting_hides_the_count() {
    let settings = Settings {
        show_counts: false,
        ..Settings::default()
    };
    let mut h = Harness::new(settings);
    h.shell.editor_mut().replace_range(0..0, "one two");
    h.frame(Vec::new());
    h.frame(Vec::new());
    // Everything but the count.
    assert_eq!(h.shell.focus.last.status.len(), 5);
    assert!(!h.shell.counts_open);
}

fn click(h: &mut Harness, id: egui::Id) {
    let at = h.ctx.read_response(id).unwrap().rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.frame(vec![egui::Event::PointerMoved(at)]);
    h.frame(vec![button(true)]);
    h.frame(vec![button(false)]);
    h.frame(Vec::new());
}

#[test]
fn clicking_the_position_opens_go_to_line() {
    let mut h = Harness::new(Settings::default());
    h.shell.editor_mut().replace_range(0..0, "one\ntwo");
    h.frame(Vec::new());
    let id = h.shell.focus.last.status[0];
    let node = h.frame(Vec::new()).and_then(|u| {
        u.nodes
            .into_iter()
            .find(|(n, _)| *n == id.accesskit_id())
            .map(|(_, n)| n)
    });
    let node = node.expect("Ln/Col is in the accessibility tree");
    assert_eq!(node.role(), egui::accesskit::Role::Button);
    assert_eq!(node.label(), Some("Ln 2, Col 4"));
    click(&mut h, id);
    assert_eq!(h.shell.palette.mode, crate::palette::Mode::GoToLine);
}

fn nightly_found() -> Result<UpdateStatus, UpdateError> {
    Ok(UpdateStatus::NightlyAvailable(text3_app::update::Nightly {
        commit: "b34ca490123456789abcdef0123456789abcdef0".into(),
        published: 1_796_120_430,
        page: "https://github.com/Zanttux/text3/releases/tag/nightly".into(),
    }))
}

/// An automatic check that finds a newer build shows a status-bar
/// notice, not a dialog (#295): the last stop on the left, a button
/// announced politely, naming the nightly's date; clicking it opens
/// the Update dialog and removes it.
#[test]
fn automatic_update_check_shows_a_status_notice() {
    let mut h = Harness::new(Settings::default());
    h.shell.update_found(nightly_found(), false);
    assert!(h.shell.dialog.is_none(), "no dialog at start-up");
    h.frame(Vec::new());
    // After Ln/Col and the count, before the right-hand group (#549).
    let id = h.shell.focus.last.status[2];
    let node = h.frame(Vec::new()).and_then(|u| {
        u.nodes
            .into_iter()
            .find(|(n, _)| *n == id.accesskit_id())
            .map(|(_, n)| n)
    });
    let node = node.expect("the notice is in the accessibility tree");
    assert_eq!(node.role(), egui::accesskit::Role::Button);
    assert_eq!(
        node.label(),
        Some("A newer nightly build is available (2026-12-01)")
    );
    assert_eq!(node.live(), Some(egui::accesskit::Live::Polite));
    // Ln/Col, count, language, line endings, indentation, encoding
    // and the notice.
    assert_eq!(h.shell.focus.last.status.len(), 7);
    click(&mut h, id);
    assert!(h.shell.update_notice.is_none(), "gone once clicked");
    assert!(matches!(
        h.shell.dialog,
        Some(Dialog::Update(FoundUpdate::Nightly(ref d, _))) if d == "2026-12-01"
    ));
}

/// Check for Updates… keeps the dialog, and a release names its version.
#[test]
fn manual_update_check_opens_the_dialog() {
    let mut h = Harness::new(Settings::default());
    h.shell.update_found(nightly_found(), false);
    h.shell.update_found(nightly_found(), true);
    assert!(h.shell.update_notice.is_none());
    assert!(matches!(h.shell.dialog, Some(Dialog::Update(_))));
    let mut h = Harness::new(Settings::default());
    let release = text3_app::update::parse_release(
        r#"{"tag_name":"v9.1.0","html_url":"https://github.com/Zanttux/text3/releases/tag/v9.1.0"}"#,
    )
    .unwrap();
    h.shell
        .update_found(Ok(UpdateStatus::Available(release)), false);
    h.frame(Vec::new());
    let label = h
        .shell
        .t("update-status-available", &[("version", "9.1.0".into())]);
    let shown = h
        .frame(Vec::new())
        .is_some_and(|u| u.nodes.iter().any(|(_, n)| n.label() == Some(&label)));
    assert!(shown, "{label}");
    // Nothing found on an automatic check: nothing shown.
    let mut h = Harness::new(Settings::default());
    h.shell.update_found(Ok(UpdateStatus::UpToDate), false);
    h.shell
        .update_found(Err(UpdateError::Network("offline".into())), false);
    assert!(h.shell.update_notice.is_none() && h.shell.status.is_none());
    assert!(h.shell.dialog.is_none());
}

/// A manual check with automatic checks off asks about the channel the
/// build came from.
#[test]
fn check_channel_follows_the_build() {
    let mut h = Harness::new(Settings::default());
    h.shell.build = None;
    assert_eq!(h.shell.check_channel(), UpdateChannel::Stable);
    h.shell.build = Some(text3_app::update::Build {
        commit: "b34ca490123456789abcdef0123456789abcdef0",
        time: 0,
        nightly: true,
    });
    assert_eq!(h.shell.check_channel(), UpdateChannel::Nightly);
    h.shell.settings.update_channel = UpdateChannel::Stable;
    assert_eq!(h.shell.check_channel(), UpdateChannel::Stable);
}

/// The status bar's nodes in the AccessKit tree, left to right:
/// (name, description, x, width, height).
fn segments(h: &mut Harness) -> Vec<(String, Option<String>, f64, f64, f64)> {
    let update = h.frame(Vec::new()).expect("an AccessKit update");
    let mut out: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, n)| {
            matches!(
                n.role(),
                egui::accesskit::Role::Button | egui::accesskit::Role::Label
            )
        })
        .filter_map(|(_, n)| {
            let b = n.bounds()?;
            // egui names a label by its value.
            Some((
                n.label().or(n.value())?.to_owned(),
                n.description().map(str::to_owned),
                b.x0,
                b.x1 - b.x0,
                b.y1 - b.y0,
            ))
        })
        .collect();
    out.sort_by(|a, b| a.2.total_cmp(&b.2));
    out
}

/// #549: one row of flat 24 px segments, left to right: Ln/Col,
/// selections, counts, the message and the update notice; then
/// indentation, encoding, line endings and language, each menu named
/// by its text with its tooltip as the description. Tab walks them
/// in that order.
#[test]
fn status_bar_segments_follow_the_visual_order() {
    let mut h = Harness::new(Settings::default());
    h.shell.update_found(nightly_found(), false);
    h.shell.editor_mut().replace_range(0..0, "one two\nthree");
    h.shell
        .editor_mut()
        .execute(text3_app::editor::Command::AddCaret { at: 3 });
    h.shell.status = Some(("Saved notes.txt".into(), false));
    h.settle();
    let all = segments(&mut h);
    // 24 px of segments under a 1 px border line.
    let pos = h.ctx.read_response(h.shell.focus.last.status[0]);
    let pos = pos.unwrap().rect;
    assert_eq!(h.panel.y_range(), egui::Rangef::new(275.0, 300.0));
    assert_eq!(pos.y_range(), egui::Rangef::new(276.0, 300.0));
    let names: Vec<String> = all.iter().map(|s| s.0.clone()).collect();
    let t = |id: &str| h.shell.t(id, &[]);
    let tab = h.shell.ws.active().id;
    let indent = match h.shell.indent_of(tab) {
        (true, _) => t("status-indent-tabs"),
        (false, n) => h
            .shell
            .t("status-indent-spaces", &[("count", (n as i64).into())]),
    };
    assert_eq!(
        names,
        [
            "Ln 1, Col 4".to_owned(),
            "2 selections".into(),
            "Characters: 12 · Words: 3".into(),
            "Saved notes.txt".into(),
            "A newer nightly build is available (2026-12-01)".into(),
            indent.clone(),
            "UTF-8".into(),
            "LF".into(),
            t("language-plain"),
        ]
    );
    for (name, desc, _, _, height) in &all {
        assert_eq!(*height, 24.0, "{name} fills the bar");
        let tip = match name.as_str() {
            "UTF-8" => Some(t("status-encoding-choose")),
            "LF" => Some(t("status-line-ending-choose")),
            "Ln 1, Col 4" => Some(t("status-position-choose")),
            n if n == indent => Some(t("status-indent-choose")),
            n if n == t("language-plain") => Some(t("language-choose")),
            n if n.starts_with("Characters") => Some(t("count-choose")),
            _ => None,
        };
        assert_eq!(desc, &tip, "{name}");
    }
    // No gaps: each segment ends where the next begins, on the left.
    for pair in all[..5].windows(2) {
        assert_eq!(
            pair[0].2 + pair[0].3,
            pair[1].2,
            "{} | {}",
            pair[0].0,
            pair[1].0
        );
    }
    // The right-hand group ends 4 px from the window's edge.
    let last = all.last().unwrap();
    assert_eq!(last.2 + last.3, f64::from(h.width) - 4.0);
    // Tab: Ln/Col, count, notice, indentation, encoding, line endings,
    // language.
    let stops = h.shell.focus.last.status.clone();
    let x = |id: egui::Id| h.ctx.read_response(id).unwrap().rect.left();
    assert_eq!(stops.len(), 7);
    assert!(stops.windows(2).all(|w| x(w[0]) < x(w[1])), "left to right");
}

/// #549: the menus say whether they are open.
#[test]
fn status_bar_menus_expose_expanded() {
    let mut h = Harness::new(Settings::default());
    h.frame(Vec::new());
    // Ln/Col, count, indentation, encoding.
    let enc = h.shell.focus.last.status[3];
    let node = |h: &mut Harness| {
        h.frame(Vec::new()).and_then(|u| {
            u.nodes
                .into_iter()
                .find(|(n, _)| *n == enc.accesskit_id())
                .map(|(_, n)| n)
        })
    };
    let n = node(&mut h).expect("the encoding segment");
    assert_eq!(n.label(), Some("UTF-8"));
    assert_eq!(n.has_popup(), Some(egui::accesskit::HasPopup::Menu));
    assert_eq!(n.is_expanded(), Some(false));
    click(&mut h, enc);
    assert_eq!(node(&mut h).unwrap().is_expanded(), Some(true));
}

/// #549: in a narrow window the message elides first (its whole text
/// stays its name), then hides; then the counts, the
/// selections and the indentation give way. Position, encoding, line
/// endings and language stay, on one row.
#[test]
fn narrow_status_bar_gives_way_in_order() {
    let mut h = Harness::with_locale(Settings::default(), "fi");
    h.shell
        .editor_mut()
        .replace_range(0..0, "yksi kaksi\nkolme");
    h.shell
        .editor_mut()
        .execute(text3_app::editor::Command::AddCaret { at: 3 });
    let msg = "Tallennettu muistiinpanot-joulukuu-2026.txt".to_owned();
    h.shell.status = Some((msg.clone(), false));
    h.settle();
    let wide = segments(&mut h);
    // Counted before narrowing: the count keeps its name below.
    let pending = h.shell.t("count-a11y-pending", &[]);
    assert!(wide.iter().all(|s| s.0 != pending), "{wide:?}");
    let full = wide.iter().find(|s| s.0 == msg).unwrap().3;
    let has = |s: &[(String, Option<String>, f64, f64, f64)], name: &str| {
        s.iter().any(|x| x.0 == name && x.3 > 0.0)
    };
    // Narrow it until the message is elided: same (whole) name,
    // narrower, the name again in the tooltip but not as a
    // description.
    let mut width = h.width;
    let elided = loop {
        width -= 10.0;
        h.width = width;
        let s = segments(&mut h);
        let m = s.iter().find(|x| x.0 == msg).cloned().unwrap();
        if m.3 < full {
            break (s, m);
        }
    };
    assert_eq!(elided.1.1, None);
    assert_eq!(elided.0.len(), wide.len(), "only the message gave way");
    // Order of giving way, width by width.
    let mut gone: Vec<String> = Vec::new();
    let before: Vec<String> = wide.iter().map(|s| s.0.clone()).collect();
    while width > 150.0 {
        width -= 10.0;
        h.width = width;
        let s = segments(&mut h);
        for name in &before {
            if !has(&s, name) && !gone.contains(name) {
                gone.push(name.clone());
            }
        }
        // Never a second row.
        assert!(s.iter().all(|x| x.4 == 24.0));
    }
    // Left to right: Ln/Col, selections, counts, message, then
    // indentation, encoding, line endings, language.
    assert_eq!(before.len(), 8, "{before:?}");
    assert_eq!(
        gone,
        [
            msg.clone(),
            before[2].clone(),
            before[1].clone(),
            before[4].clone()
        ],
        "position, encoding, line endings and language stay"
    );
    // The message is still read out while hidden.
    let update = h.frame(Vec::new()).unwrap();
    assert!(
        update
            .nodes
            .iter()
            .any(|(_, n)| n.value() == Some(msg.as_str()))
    );
}

/// The status bar fits the window (#549 review): its last segment ends
/// 4 px from the right edge, and every keyboard stop lies wholly in
/// the bar. Returns the stops' names.
fn assert_fits(h: &mut Harness, what: &str) -> Vec<String> {
    let all = segments(h);
    let right = all
        .iter()
        .filter(|s| s.3 > 0.0)
        .map(|s| s.2 + s.3)
        .fold(0.0, f64::max);
    let edge = f64::from(h.width) - 4.0;
    assert!(
        right <= edge + 0.01,
        "{what}: ends at {right} > {edge}: {all:?}"
    );
    let names: Vec<String> = h
        .shell
        .focus
        .last
        .status
        .iter()
        .map(|id| {
            let rect = h.ctx.read_response(*id).unwrap().rect;
            assert!(
                h.panel.contains_rect(rect) && rect.width() > 0.0,
                "{what}: stop {rect:?} outside {:?}",
                h.panel
            );
            let x = f64::from(rect.left());
            all.iter()
                .find(|s| s.2 == x)
                .map_or_else(String::new, |s| s.0.clone())
        })
        .collect();
    names
}

/// #549 review: with a nightly's notice, long labels, macro recording
/// and narrow windows nothing is pushed off the bar: the notice elides
/// or hides after the message and the optional items, recording
/// collapses to its "●", then the language and encoding elide. Encoding, line endings and language stay stops.
#[test]
fn long_labels_and_the_notice_stay_in_the_bar() {
    for locale in ["fi-FI", "de-DE", "fr-FR"] {
        for width in [360.0, 420.0, 500.0] {
            let mut h = Harness::with_locale(Settings::default(), locale);
            h.width = width;
            h.shell.update_found(nightly_found(), false);
            h.shell.editor_mut().replace_range(0..0, "yksi kaksi");
            h.shell.status = Some(("Tallennettu muistiinpanot.txt".into(), false));
            h.settle();
            let stops = assert_fits(&mut h, &format!("{locale} at {width}"));
            assert!(stops.len() >= 4, "{locale} at {width}: {stops:?}");
            let enc = stops[stops.len() - 3].clone();
            assert!(enc.starts_with("UTF-8"), "{locale} at {width}: {stops:?}");
        }
    }
    // Recording a macro, on a five-digit line: the label collapses to
    // its "●" (still named in full) before any label elides.
    for (locale, width) in [
        ("en-US", 360.0),
        ("fi-FI", 360.0),
        ("el-GR", 360.0),
        ("ru-RU", 420.0),
    ] {
        let mut h = Harness::with_locale(Settings::default(), locale);
        h.width = width;
        h.shell.update_found(nightly_found(), false);
        let text = "x\n".repeat(12_344);
        h.shell.editor_mut().replace_range(0..0, &text);
        h.shell
            .editor_mut()
            .execute(text3_app::Command::PlaceCaret {
                at: text.len(),
                extend: false,
            });
        h.shell.editor_mut().start_recording();
        h.settle();
        let what = format!("recording, {locale} at {width}");
        let stops = assert_fits(&mut h, &what);
        assert!(stops[0].contains("12"), "{what}: {stops:?}");
        assert!(stops.len() >= 4, "{what}: {stops:?}");
        let recording = h.shell.t("macro-recording", &[]);
        let shown = segments(&mut h);
        let node = shown.iter().find(|s| s.0 == recording);
        assert!(node.is_some_and(|s| s.3 > 0.0), "{what}: {shown:?}");
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vanha.txt");
    std::fs::write(&path, b"caf\xe9\r\nna\xefve\nfin\r\n").unwrap();
    for locale in ["pl-PL", "fi-FI"] {
        let mut h = Harness::with_locale(Settings::default(), locale);
        h.width = 360.0;
        h.shell.update_found(nightly_found(), false);
        let legacy = text3_io::TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
        h.shell.ws.open_as(&path, legacy).unwrap();
        assert_eq!(h.shell.editor().line_ending(), LineEnding::Mixed);
        h.settle();
        let stops = assert_fits(&mut h, locale);
        // Encoding, line endings and language: still stops, named in
        // full.
        let n = stops.len();
        assert!(n >= 4, "{locale}: {stops:?}");
        let ids = h.shell.focus.last.status.clone();
        let names: Vec<String> = h
            .frame(Vec::new())
            .unwrap()
            .nodes
            .into_iter()
            .filter(|(id, _)| ids[n - 3..].iter().any(|s| s.accesskit_id() == *id))
            .filter_map(|(_, node)| node.label().map(str::to_owned))
            .collect();
        let mixed = h.shell.t("line-ending-mixed", &[]);
        assert!(
            names.contains(&"windows-1252".to_owned()),
            "{locale}: {names:?}"
        );
        assert!(names.contains(&mixed), "{locale}: {names:?}");
    }
}

/// #549 review: segments keep their ids as others appear, so the
/// message (a live region) is not read out again when a second
/// cursor shows the selections count, and an open menu stays open.
#[test]
fn status_segment_ids_are_stable() {
    let mut h = Harness::new(Settings::default());
    h.shell.editor_mut().replace_range(0..0, "one two\nthree");
    h.shell.status = Some(("Saved notes.txt".into(), false));
    h.settle();
    let id_of = |h: &mut Harness, name: &str| {
        h.frame(Vec::new())
            .unwrap()
            .nodes
            .into_iter()
            .find(|(_, n)| n.label().or(n.value()) == Some(name))
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("{name}"))
    };
    let message = id_of(&mut h, "Saved notes.txt");
    let enc = *h.shell.focus.last.status.iter().rev().nth(2).unwrap();
    click(&mut h, enc);
    assert!(egui::Popup::is_id_open(
        &h.ctx,
        egui::Popup::default_response_id(&h.ctx.read_response(enc).unwrap())
    ));
    h.shell
        .editor_mut()
        .execute(text3_app::editor::Command::AddCaret { at: 3 });
    h.settle();
    assert_eq!(id_of(&mut h, "Saved notes.txt"), message);
    assert!(segments(&mut h).iter().any(|s| s.0 == "2 selections"));
    assert_eq!(*h.shell.focus.last.status.iter().rev().nth(2).unwrap(), enc);
    assert!(egui::Popup::is_id_open(
        &h.ctx,
        egui::Popup::default_response_id(&h.ctx.read_response(enc).unwrap())
    ));
}

/// #549 review: the "…" of an elided status text has a glyph with the
/// fonts a Chinese interface installs (the system UI and CJK fonts,
/// egui's own fonts after them), so it never shows as a box.
#[test]
fn the_ellipsis_has_a_glyph_in_chinese() {
    let ctx = egui::Context::default();
    let fonts = UiFonts {
        ui: text3_app::fonts::ui_face(),
        cjk: text3_app::fonts::cjk_face("zh-CN"),
        cjk_more: Vec::new(),
    };
    apply_editor_font(&ctx, None, &fonts);
    let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
    out.textures_delta.clear();
    let font = egui::TextStyle::Body.resolve(&ctx.global_style());
    assert!(ctx.fonts_mut(|f| f.has_glyph(&font, '…')));
    let wrap = egui::text::TextWrapping::truncate_at_width(48.0);
    assert_eq!(wrap.overflow_character, Some('…'));
}

/// A Japanese or Chinese interface draws Korean with a Korean face,
/// and a Korean one kana with a Japanese face (#703): the other CJK
/// languages' faces come after the interface's.
#[test]
fn other_cjk_scripts_have_their_faces() {
    for (locale, c) in [("ja", '한'), ("zh-CN", '한'), ("ko", 'の')] {
        let Some(cjk) = text3_app::fonts::cjk_face(locale) else {
            continue;
        };
        let more = cjk_more(locale, Some(&cjk));
        if more.is_empty() {
            continue; // No other CJK system font here.
        }
        let ctx = egui::Context::default();
        let fonts = UiFonts {
            ui: text3_app::fonts::ui_face(),
            cjk: Some(cjk),
            cjk_more: more,
        };
        apply_editor_font(&ctx, None, &fonts);
        let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
        out.textures_delta.clear();
        let font = egui::TextStyle::Body.resolve(&ctx.global_style());
        assert!(ctx.fonts_mut(|f| f.has_glyph(&font, c)), "{locale}: {c}");
        // The interface's face stays first among them (but for the
        // kana-only face, #720).
        let order =
            ctx.fonts_mut(|f| f.definitions().families[&egui::FontFamily::Proportional].clone());
        let cjk: Vec<&String> = order
            .iter()
            .filter(|n| n.starts_with("text3-cjk") && n.as_str() != CJK_KANA)
            .collect();
        assert_eq!(cjk[0], "text3-cjk", "{locale}: {order:?}");
    }
    // Not in other interfaces.
    assert!(cjk_more("en-US", None).is_empty());
}

/// Each family has its own copy of the first CJK face, lowered onto
/// that family's first face (#711): the interface face for
/// proportional text, the editor font for monospaced text.
#[test]
fn cjk_faces_are_lowered_per_family() {
    let (Some(ui), Some(cjk)) = (
        text3_app::fonts::ui_face(),
        text3_app::fonts::cjk_face("ja"),
    ) else {
        return;
    };
    let m = text3_app::fonts::cjk_metrics(&cjk).expect("an ideograph");
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "text3-ui".into(),
        std::sync::Arc::new(egui::FontData::from_blob(ui.0.clone(), ui.1)),
    );
    if let Some(p) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        p.insert(0, "text3-ui".into());
    }
    let _ = install_cjk(&mut fonts, "text3-cjk", &cjk, None, None);
    let offset = |name: &str| fonts.font_data[name].tweak.y_offset_factor;
    let first = |family| {
        let name = fonts.families[&family][0].clone();
        let d = &fonts.font_data[&name];
        (d.font.clone(), d.index)
    };
    let want =
        |family| text3_app::fonts::cjk_first_offset(&first(family), &m).unwrap_or(CJK_Y_OFFSET);
    assert_eq!(offset("text3-cjk"), want(egui::FontFamily::Proportional));
    assert_eq!(
        offset(&mono_name("text3-cjk")),
        want(egui::FontFamily::Monospace)
    );
    assert_eq!(
        fonts.families[&egui::FontFamily::Proportional][1],
        "text3-cjk"
    );
    assert_eq!(
        fonts.families[&egui::FontFamily::Monospace][1],
        mono_name("text3-cjk")
    );
}

/// A Korean or Chinese interface takes kana from the Japanese face
/// (#720): a face of only its kana comes first among the CJK faces,
/// so the interface's face still gives Hanja and punctuation. Where
/// the Japanese face cannot be cut (CFF on macOS) or is the same file
/// (Linux), there is none.
#[test]
fn kana_come_from_the_japanese_face() {
    use skrifa::MetadataProvider;
    for locale in ["ko", "zh-CN"] {
        let Some(first) = text3_app::fonts::cjk_face(locale) else {
            continue;
        };
        let started = std::time::Instant::now();
        let more = cjk_more(locale, Some(&first));
        let took = started.elapsed();
        let Some((_, kana, _)) = more.iter().find(|(n, ..)| *n == CJK_KANA) else {
            continue;
        };
        println!(
            "{locale}: kana face {} bytes; faces in {took:?}",
            (*kana.0).as_ref().len()
        );
        let font = skrifa::FontRef::new((*kana.0).as_ref()).expect("a font");
        let map = font.charmap();
        assert!(
            map.map('の').is_some() && map.map('カ').is_some(),
            "{locale}"
        );
        assert!(
            map.map('漢').is_none() && map.map('。').is_none(),
            "{locale}"
        );
        let mut fonts = egui::FontDefinitions::default();
        let measured = install_cjk(&mut fonts, "text3-cjk", &first, None, None);
        for (name, face, own) in &more {
            install_cjk(&mut fonts, name, face, measured.as_ref(), *own);
        }
        assert_eq!(fonts.families[&egui::FontFamily::Proportional][1], CJK_KANA);
        assert_eq!(
            fonts.families[&egui::FontFamily::Monospace][1],
            mono_name(CJK_KANA)
        );
    }
}

/// The CJK faces after the interface's own, by interface language
/// (#707 review): a Traditional Chinese one is followed by the
/// Simplified Chinese face as well; Simplified Chinese, Japanese and
/// Korean by the two others.
#[test]
fn other_cjk_faces_follow_the_full_tag() {
    let langs = |locale| -> Vec<&str> {
        cjk_more_languages(locale)
            .into_iter()
            .map(|(_, l)| l)
            .collect()
    };
    assert_eq!(langs("zh-TW"), ["ja", "ko", "zh-CN"]);
    assert_eq!(langs("zh-CN"), ["ja", "ko"]);
    assert_eq!(langs("ja"), ["ko", "zh-CN"]);
    assert_eq!(langs("ko-KR"), ["ja", "zh-CN"]);
    assert!(langs("fi").is_empty());
    // No face of its own (macOS has no Traditional Chinese file in
    // the list): no others are mapped either.
    if text3_app::fonts::cjk_file("zh-TW").is_none() {
        assert!(cjk_more("zh-TW", text3_app::fonts::cjk_face("zh-TW").as_ref()).is_empty());
    }
}

/// Headless pictures of the preview with Japanese, Korean and Chinese
/// text and inline code, in Japanese, Chinese and Korean interfaces,
/// with only the interface's CJK face (before #703) and with the other
/// languages' faces after it. Not a check:
/// `TEXT3_SHOTS=<dir> cargo test -p text3-app --bin text3
/// cjk_preview_pictures -- --ignored --test-threads=1`.
#[test]
#[ignore = "writes pictures for review"]
fn cjk_preview_pictures() {
    let Some(dir) = std::env::var_os("TEXT3_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let md = "日本語のテキスト `コード` とテキスト。\n\n\
              한국어 `코드` 텍스트와 日本語。\n\n\
              正文里的行内代码 `代码` 和 `打印预览` 应保持完整宽度，`mixed 中文 code` 也一样。\n\n\
              Latin before `code` after text.\n\n\
              ```\nlet 名前 = \"日本語\"; // コメント HJ\nfn main() { println!(\"你好 世界\"); } // 中文\n```\n";
    let blocks = text3_markdown::parse(md);
    let untranslated = |s: &str| s.to_owned();
    let format = |id: &str, _: &[(&str, text3_i18n::FluentValue<'_>)]| id.to_owned();
    let image = |_: &str| crate::imagecache::ImageView::Note("image-remote");
    let st = crate::preview::Style {
        p: &theme::LIGHT,
        size: 14.0,
        untranslated: &untranslated,
        format: &format,
        image: &image,
        generation: 0,
        print: None,
    };
    for locale in ["ja", "ko", "zh-CN"] {
        let first = text3_app::fonts::cjk_face(locale);
        for (tag, more) in [
            ("before", Vec::new()),
            ("after", cjk_more(locale, first.as_ref())),
        ] {
            let ctx = egui::Context::default();
            let mut textures = test_render::Textures::default();
            theme::install(&ctx);
            theme::set_override(&ctx, Some(&theme::LIGHT));
            ctx.set_pixels_per_point(2.0);
            let fonts = UiFonts {
                ui: text3_app::fonts::ui_face(),
                cjk: text3_app::fonts::cjk_face(locale),
                cjk_more: more,
            };
            apply_editor_font(&ctx, None, &fonts);
            let size = egui::vec2(620.0, 260.0);
            let mut last = None;
            for i in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    time: Some(i as f64 * 0.05),
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE.fill(theme::LIGHT.canvas).inner_margin(12))
                        .show(ui, |ui| {
                            for b in &blocks {
                                crate::preview::print_block(ui, b, &st);
                            }
                        });
                });
                textures.apply(&mut out.textures_delta);
                last = Some(out);
            }
            let path = dir.join(format!("preview-cjk-{locale}-{tag}.png"));
            test_render::save(
                &ctx,
                last.unwrap(),
                size,
                theme::LIGHT.canvas,
                &textures,
                &path,
            );
            theme::set_override(&ctx, None);
        }
    }
}

/// #549 review: a log tab's status bar: the message and the notice at
/// the left, the line count and the encoding at the right; the notice
/// is its only keyboard stop; a long message elides, with its whole
/// text as its name and tooltip and no separate description.
#[test]
fn viewer_status_bar_uses_the_same_segments() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.log");
    std::fs::write(&path, "one\ntwo\nthree\n").unwrap();
    let mut h = Harness::new(Settings::default());
    let ctx = h.ctx.clone();
    h.shell.open_log(&path, &ctx);
    assert!(h.shell.active_log().is_some());
    h.shell.update_found(nightly_found(), false);
    let msg = "Reading the whole of a very long log file name takes a while.log".to_owned();
    h.shell.status = Some((msg.clone(), false));
    let mut names = Vec::new();
    for _ in 0..200 {
        names = segments(&mut h)
            .into_iter()
            .map(|s| s.0)
            .collect::<Vec<_>>();
        if names.iter().any(|n| n.contains("lines")) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let lines = names.iter().find(|n| n.contains("lines")).cloned().unwrap();
    assert_eq!(
        names,
        [
            msg.clone(),
            "A newer nightly build is available (2026-12-01)".to_owned(),
            lines,
            "UTF-8".into(),
        ]
    );
    let stops = h.shell.focus.last.status.clone();
    assert_eq!(stops.len(), 1, "the notice only");
    let notice = h.ctx.read_response(stops[0]).unwrap().rect;
    let all = segments(&mut h);
    assert_eq!(f64::from(notice.left()), all[1].2);
    // Narrow: the message elides first.
    let full = all[0].3;
    h.width = 560.0;
    let all = segments(&mut h);
    let m = all.iter().find(|s| s.0 == msg).unwrap();
    assert!(m.3 > 0.0 && m.3 < full, "{} < {full}", m.3);
    assert_eq!(m.1, None, "the tooltip says no more than the name");
    assert_eq!(all.len(), 4);
    assert_fits(&mut h, "log at 560");
}

#[test]
fn indentation_menu_overrides_this_tab_only() {
    let mut h = Harness::new(Settings::default());
    let tab = h.shell.ws.active().id;
    let default = h.shell.indent_of(tab);
    let ctx = h.ctx.clone();
    h.shell.dispatch(MenuAction::IndentTabs, &ctx);
    h.shell.dispatch(MenuAction::IndentWidth8, &ctx);
    assert_eq!(h.shell.indent_of(tab), (true, 8));
    assert!(h.shell.item_state(MenuAction::IndentTabs).checked);
    assert!(!h.shell.item_state(MenuAction::IndentDefault).checked);
    h.shell.editor_mut().replace_range(0..0, "a\n        b\n");
    h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
    assert_eq!(h.shell.editor().document().rope().to_string(), "a\n\tb\n");
    h.shell.dispatch(MenuAction::IndentSpaces, &ctx);
    assert_eq!(h.shell.indent_of(tab), (false, 8));
    h.shell.dispatch(MenuAction::IndentDefault, &ctx);
    assert_eq!(h.shell.indent_of(tab), default);
    assert!(h.shell.item_state(MenuAction::IndentDefault).checked);
}

/// A file's own indentation shows in the status bar and is what Tab
/// inserts, over the settings (#563); the file is saved byte for byte.
#[test]
fn indentation_follows_the_file() {
    let dir = tempfile::tempdir().unwrap();
    // A long continuation list and conditionals indented with spaces,
    // one recipe line: the lines alone would say spaces.
    let make_list = format!(
        "SRCS = main.c \\\n{}       last.c\n\nifdef DEBUG\n  CFLAGS += -g\n  LDFLAGS += -g\nelse\n  CFLAGS += -O2\nendif\n\nall:\n\tcc $(SRCS)\n",
        "       util.c \\\n".repeat(20)
    );
    assert!(matches!(
        text3_core::indent::guess(&ropey::Rope::from_str(&make_list)),
        Some(text3_core::indent::IndentGuess::Spaces(_))
    ));
    let samples: [(&str, &[u8], (bool, usize)); 7] = [
        (
            "main.rs",
            b"fn main() {\r\n    let x = 1;\r\n    if x > 0 {\r\n        go();\r\n    }\r\n}\r\n",
            (false, 4),
        ),
        (
            "app.py",
            b"def f(x):\n    if x:\n        return 1\n    return 2\n",
            (false, 4),
        ),
        (
            "ci.yml",
            b"jobs:\n  build:\n    steps:\n      - run: make\n",
            (false, 2),
        ),
        (
            "Makefile",
            b"all: app\n\napp: main.o\n\t$(CC) -o $@ $^\n",
            (true, 3),
        ),
        // Automake and configure templates too (#568).
        ("Makefile.am", make_list.as_bytes(), (true, 3)),
        // Makefiles: always tabs.
        ("rules.mk", make_list.as_bytes(), (true, 3)),
        (
            "main.go",
            b"package main\n\nfunc main() {\n\tfor {\n\t\tbreak\n\t}\n}\n",
            (true, 3),
        ),
    ];
    // Settings say spaces, 3 wide: what differs comes from the file.
    let mut h = Harness::new(Settings {
        insert_spaces: true,
        tab_width: 3,
        ..Settings::default()
    });
    let ctx = h.ctx.clone();
    for (name, bytes, want) in samples {
        let path = dir.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        h.shell.open(&path);
        let tab = h.shell.ws.active().id;
        // The status bar's first frame shows the file's indentation.
        assert_eq!(indent_label(&mut h), expected_label(&h, want), "{name}");
        assert_eq!(h.shell.indent_of(tab), want, "{name}");
        // Tab characters keep the settings' width.
        assert_eq!(h.shell.tab_width_of(tab), 3, "{name}");
        // Indent the first line as Tab does, save: every byte the user
        // did not change is kept.
        h.shell.dispatch(MenuAction::IndentLines, &ctx);
        let level = if want.0 {
            "\t".to_owned()
        } else {
            " ".repeat(want.1)
        };
        h.shell.dispatch(MenuAction::Save, &ctx);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            [level.as_bytes(), bytes].concat(),
            "{name}"
        );
    }
    // No indentation in the file: the settings.
    let flat = dir.path().join("notes.txt");
    std::fs::write(&flat, "one\ntwo\n").unwrap();
    h.shell.open(&flat);
    assert_eq!(indent_label(&mut h), expected_label(&h, (false, 3)));
    // `.editorconfig` comes before the file's indentation.
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    std::fs::write(
        sub.join(".editorconfig"),
        "root = true\n[*]\nindent_style = tab\n",
    )
    .unwrap();
    let rs = sub.join("lib.rs");
    std::fs::write(&rs, "fn f() {\n    g();\n}\n").unwrap();
    h.shell.open(&rs);
    assert_eq!(indent_label(&mut h), expected_label(&h, (true, 3)));
    // Converting the indentation guesses again.
    let py = dir.path().join("conv.py");
    std::fs::write(&py, "if x:\n    y()\n").unwrap();
    h.shell.open(&py);
    assert_eq!(indent_label(&mut h), expected_label(&h, (false, 4)));
    h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
    assert_eq!(indent_label(&mut h), expected_label(&h, (true, 3)));
    // So does Revert, which reads the file again in place.
    h.shell.dispatch(MenuAction::Save, &ctx);
    assert!(!h.shell.editor().document().is_dirty());
    std::fs::write(&py, "if x:\n  y()\n").unwrap();
    h.shell.dispatch(MenuAction::Revert, &ctx);
    assert_eq!(h.shell.editor().document().text(), "if x:\n  y()\n");
    assert_eq!(indent_label(&mut h), expected_label(&h, (false, 2)));
}

/// Convert to Spaces counts tabs at the width they are drawn, not at
/// the indentation width guessed from the file's spaces (#568): a
/// stray tab keeps its place. Only leading whitespace changes, line
/// breaks stay, and Undo restores every byte.
#[test]
fn convert_to_spaces_keeps_tabs_where_they_are_drawn() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("conf.yml");
    let bytes = "a:\r\n  b: 1\r\n  c:\r\n    d: 2\r\n\te: 3\r\n";
    std::fs::write(&path, bytes).unwrap();
    let mut h = Harness::new(Settings {
        tab_width: 8,
        ..Settings::default()
    });
    let ctx = h.ctx.clone();
    h.shell.open(&path);
    let tab = h.shell.ws.active().id;
    assert_eq!(indent_label(&mut h), expected_label(&h, (false, 2)));
    assert_eq!(h.shell.tab_width_of(tab), 8);
    h.shell.dispatch(MenuAction::IndentToSpaces, &ctx);
    assert_eq!(
        h.shell.editor().document().text(),
        "a:\r\n  b: 1\r\n  c:\r\n    d: 2\r\n        e: 3\r\n"
    );
    h.shell.dispatch(MenuAction::Undo, &ctx);
    assert_eq!(h.shell.editor().document().text(), bytes);
    h.shell.dispatch(MenuAction::Save, &ctx);
    assert_eq!(std::fs::read(&path).unwrap(), bytes.as_bytes());
}

/// View › Fold measures tabs at the width they are drawn, as the
/// gutter's fold does (#568), not the settings' width.
#[test]
fn menu_fold_uses_the_drawn_tab_width() {
    let mut h = Harness::new(Settings {
        tab_width: 8,
        ..Settings::default()
    });
    let ctx = h.ctx.clone();
    // Drawn 4 wide, line 1 (one tab) opens a fold over line 2 (six
    // spaces); at the settings' 8 it would not.
    h.shell.dispatch(MenuAction::IndentWidth4, &ctx);
    let tab = h.shell.ws.active().id;
    assert_eq!(h.shell.tab_width_of(tab), 4);
    h.shell
        .editor_mut()
        .replace_range(0..0, "a\n\tb\n      c\n\td\ne\n");
    h.shell.editor_mut().go_to(1, 1);
    assert!(h.shell.editor().is_fold_start(1, 4));
    assert!(!h.shell.editor().is_fold_start(1, 8));
    h.shell.dispatch(MenuAction::Fold, &ctx);
    assert!(h.shell.editor().is_folded(1), "line 1 not folded");
    assert!(!h.shell.editor().is_folded(0));
}

/// Undo and Redo over Convert Indentation guess the file's indentation
/// again, so the status bar and the Tab key follow the text (#568).
#[test]
fn undo_over_convert_indentation_guesses_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("conv.py");
    std::fs::write(&path, "if x:\n    y()\n").unwrap();
    let mut h = Harness::new(Settings {
        insert_spaces: true,
        tab_width: 3,
        ..Settings::default()
    });
    let ctx = h.ctx.clone();
    h.shell.open(&path);
    let spaces = expected_label(&h, (false, 4));
    let tabs = expected_label(&h, (true, 3));
    assert_eq!(indent_label(&mut h), spaces);
    h.shell.dispatch(MenuAction::IndentToTabs, &ctx);
    assert_eq!(indent_label(&mut h), tabs);
    h.shell.dispatch(MenuAction::Undo, &ctx);
    assert_eq!(h.shell.editor().document().text(), "if x:\n    y()\n");
    assert_eq!(indent_label(&mut h), spaces);
    h.shell.dispatch(MenuAction::Redo, &ctx);
    assert_eq!(h.shell.editor().document().text(), "if x:\n\ty()\n");
    assert_eq!(indent_label(&mut h), tabs);
    // An edit after it: the conversion stays and so does its guess.
    let end = h.shell.editor().document().rope().len_chars();
    h.shell.editor_mut().replace_range(end..end, "z\n");
    assert_eq!(indent_label(&mut h), tabs);
    h.shell.dispatch(MenuAction::Undo, &ctx);
    assert_eq!(indent_label(&mut h), tabs);
    h.shell.dispatch(MenuAction::Undo, &ctx);
    assert_eq!(indent_label(&mut h), spaces);
}

/// The status bar's indentation label after one frame.
fn indent_label(h: &mut Harness) -> String {
    let update = h.frame(Vec::new()).unwrap();
    // Left to right (#549): indentation, encoding, line endings,
    // language at the end.
    let stops = &h.shell.focus.last.status;
    let id = stops[stops.len() - 4];
    update
        .nodes
        .into_iter()
        .find(|(n, _)| *n == id.accesskit_id())
        .and_then(|(_, node)| node.label().map(str::to_owned))
        .unwrap_or_default()
}

fn expected_label(h: &Harness, (tabs, width): (bool, usize)) -> String {
    if tabs {
        h.shell.t("status-indent-tabs", &[])
    } else {
        h.shell
            .t("status-indent-spaces", &[("count", (width as i64).into())])
    }
}
