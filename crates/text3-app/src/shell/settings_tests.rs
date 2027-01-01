use super::*;

fn shell() -> Shell {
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

/// Reading the themes folder again shows the edits to the theme in
/// use without choosing it again (#394), and leaves a theme alone
/// whose file did not change.
#[test]
fn reloading_themes_reapplies_an_edited_current_theme() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("themes")).unwrap();
    let file = d.path().join("themes/ocean.theme");
    std::fs::write(&file, "name = Ocean\ncanvas = #001122\n").unwrap();
    let mut s = Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        Some(d.path().to_path_buf()),
    );
    s.settings.color_theme = Some("user:ocean".to_owned());
    s.reload_themes();
    let key = (s.settings.theme, s.settings.color_theme.clone(), None);
    s.applied_theme = Some(key.clone());

    s.reload_themes();
    assert_eq!(s.applied_theme, Some(key.clone()), "unchanged file");

    std::fs::write(&file, "name = Ocean\ncanvas = #334455\n").unwrap();
    s.reload_themes();
    assert_eq!(s.applied_theme, None, "the edited theme is applied again");

    // A removed file keeps the look in use (#933).
    std::fs::remove_file(&file).unwrap();
    s.applied_theme = Some(key.clone());
    s.reload_themes();
    assert_eq!(s.applied_theme, Some(key.clone()), "the look stays");
}

fn frame(
    ctx: &egui::Context,
    shell: &mut Shell,
    system_theme: Option<egui::Theme>,
) -> egui::accesskit::TreeUpdate {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(900.0, 700.0),
        )),
        system_theme,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        shell.settings_window(&ctx);
    });
    out.textures_delta.clear();
    out.platform_output.accesskit_update.unwrap()
}

/// Settings › Editor › "Show example recipes" (#1028): a check box found
/// by its name, on by default.
#[test]
fn example_recipes_check_box_is_named_and_on() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::Editor;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let name = shell.t("settings-editor-example-recipes", &[]);
    assert_eq!(name, "Show example recipes");
    let (_, node) = update
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(name.as_str()))
        .expect("the check box");
    assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
    assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
}

/// View › Show › Invisible Characters and its check box after Show minimap
/// (#1130): off by default, said in the status bar, read as a check box.
#[test]
fn invisible_characters_are_off_and_told_when_shown() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    for on in [false, true] {
        assert_eq!(shell.settings.invisibles, on);
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let find = |label: &str| {
            let node = update.nodes.iter().find(|(_, n)| n.label() == Some(label));
            node.map(|(_, n)| n.clone()).expect("a check box")
        };
        let node = find(&shell.t("settings-invisibles", &[]));
        assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(node.toggled(), Some(on.into()));
        let above = find(&shell.t("settings-minimap", &[]));
        assert!(node.bounds().unwrap().y0 > above.bounds().unwrap().y0);
        shell.dispatch(MenuAction::InvisibleCharacters, &ctx);
        let said = if on { "hidden" } else { "shown" };
        let status = shell.status.as_ref().unwrap();
        assert_eq!(status.0, format!("Invisible characters {said}."));
    }
}

/// Indent guides (#1157): on, one setting under two names, only in code,
/// configuration and data files, one level as wide as the file's indent.
#[test]
fn indent_guides_setting_menu_and_files() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    for on in [true, false] {
        assert_eq!(shell.settings.indent_guides, on);
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let label = shell.t("settings-indent-guides", &[]);
        let mut nodes = update.nodes.iter().map(|(_, n)| n);
        let node = nodes.find(|n| n.label() == Some(label.as_str())).unwrap();
        assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(node.toggled(), Some(on.into()));
        assert_eq!(
            node.description(),
            Some("In code, configuration and data files.")
        );
        shell.dispatch(MenuAction::IndentGuides, &ctx);
        let said = if on { "hidden" } else { "shown" };
        let status = shell.status.as_ref().unwrap();
        assert_eq!(status.0, format!("Indent guides {said}."));
    }
    let d = tempfile::tempdir().unwrap();
    for (name, text, step) in [
        ("a.py", "a:\n  b\n  c:\n    d\n", Some(2)),
        ("a.go", "a {\n\tb\n\tc\n}\n", Some(4)),
        ("a.md", "- a\n  - b\n", None),
        ("a.txt", "a\n    b\n", None),
    ] {
        let path = d.path().join(name);
        std::fs::write(&path, text).unwrap();
        shell.open(&path);
        let id = shell.ws.active().id;
        let (indent, tab) = shell.tab_indent(id);
        shell.settings.indent_guides = true;
        assert_eq!(shell.indent_guide_step(id, &indent, tab), step, "{name}");
        shell.settings.indent_guides = false;
        assert_eq!(shell.indent_guide_step(id, &indent, tab), None);
    }
    // The editor draws them.
    shell.settings_open = false;
    shell.open(&d.path().join("a.py"));
    let mut frame = eframe::Frame::_new_kittest();
    let mut upright = |shell: &mut Shell| {
        let mut drawn = 0;
        for _ in 0..4 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                eframe::App::ui(shell, ui, &mut frame)
            });
            out.textures_delta.clear();
            let line = |c: &&egui::epaint::ClippedShape| {
                matches!(&c.shape, egui::Shape::LineSegment { points, .. }
                    if points[0].x == points[1].x)
            };
            drawn = out.shapes.iter().filter(line).count();
        }
        drawn
    };
    let without = upright(&mut shell);
    shell.settings.indent_guides = true;
    assert_eq!(upright(&mut shell), without + 4);
    shell.dispatch(MenuAction::New, &ctx);
    let id = shell.ws.active().id;
    assert_eq!(shell.indent_guide_step(id, "\t", 4), None, "untitled");
}

/// Settings › View › "Show color swatches" (#1158): on, for files where
/// colours are likely.
#[test]
fn color_swatches_setting_and_files() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let mut nodes = update.nodes.iter().map(|(_, n)| n);
    let node = nodes
        .find(|n| n.label() == Some("Show color swatches"))
        .unwrap();
    assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
    let d = tempfile::tempdir().unwrap();
    for (name, on) in [
        ("a.css", true),
        ("a.svg", true),
        ("a.py", false),
        ("a.md", false),
    ] {
        let path = d.path().join(name);
        std::fs::write(&path, "x").unwrap();
        shell.open(&path);
        let id = shell.ws.active().id;
        assert_eq!(shell.swatches(id).is_some(), on, "{name}");
        shell.settings.color_swatches = false;
        assert_eq!(shell.swatches(id), None);
        shell.settings.color_swatches = true;
    }
}

/// Settings › View › "Mark other places of the selected word" (#1135).
#[test]
fn mark_selected_word_check_box_is_on() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let label = shell.t("settings-mark-word", &[]);
    let mut nodes = update.nodes.iter().map(|(_, n)| n);
    let node = nodes.find(|n| n.label() == Some(label.as_str())).unwrap();
    assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
    assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
}

/// The column guide (#1136): off, its column named and disabled until it
/// is on, and `max_line_length` moves or hides it but never turns it on.
#[test]
fn column_guide_setting_and_editorconfig() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    for on in [false, true] {
        assert_eq!(shell.settings.column_guide, on);
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let label = shell.t("settings-guide-column", &[]);
        let (name, _) = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == egui::accesskit::Role::Label && n.value() == Some(&label))
            .expect("the name");
        let (_, field) = update
            .nodes
            .iter()
            .find(|(_, n)| n.labelled_by().contains(name))
            .expect("the field");
        assert_eq!(field.role(), egui::accesskit::Role::SpinButton);
        assert_eq!(field.is_disabled(), !on);
        shell.dispatch(MenuAction::ColumnGuide, &ctx);
    }
    let d = tempfile::tempdir().unwrap();
    let config = "root = true\n[*.py]\nmax_line_length = 79\n[*.md]\nmax_line_length = off\n";
    std::fs::write(d.path().join(".editorconfig"), config).unwrap();
    for (name, guide) in [("a.py", Some(79)), ("a.md", None), ("a.txt", Some(80))] {
        let path = d.path().join(name);
        std::fs::write(&path, "x").unwrap();
        shell.open(&path);
        let id = shell.ws.active().id;
        shell.tab_indent(id);
        shell.settings.column_guide = false;
        assert_eq!(shell.guide_of(id), None);
        shell.settings.column_guide = true;
        assert_eq!(shell.guide_of(id), guide, "{name}");
    }
    // A saved change of the file counts at once.
    let text_tab = shell.ws.active().id;
    shell.open(&d.path().join(".editorconfig"));
    shell
        .editor_mut()
        .execute(Command::Insert("[*]\nmax_line_length = 60\n".into()));
    shell.dispatch(MenuAction::Save, &ctx);
    shell.tab_indent(text_tab);
    assert_eq!(shell.guide_of(text_tab), Some(60));
}

/// Settings › Editor › "Suggest words while typing in code" (#465):
/// a check box after Wrap long lines, on by default, its detail as its
/// description.
#[test]
fn suggest_words_check_box_is_on_and_described() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::Editor;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let find = |label: &str| {
        update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|(_, n)| n.clone())
    };
    let wrap = find(&shell.t("settings-word-wrap", &[])).expect("Wrap long lines");
    // So is "Close brackets and quotes automatically" (#1132).
    for key in ["settings-suggest-words", "settings-close-pairs"] {
        let node = find(&shell.t(key, &[])).expect("the check box");
        assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
        assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
        let detail = shell.t(&format!("{key}-detail"), &[]);
        assert_eq!(node.description(), Some(detail.as_str()));
        let (b, m) = (node.bounds().unwrap(), wrap.bounds().unwrap());
        assert!(b.y0 > m.y0, "after Wrap long lines");
    }
}

/// Settings › View › "Mark changed lines in the gutter" (#466): a
/// check box after Show minimap, on by default.
#[test]
fn change_marks_check_box_is_on_after_minimap() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::View;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let find = |label: &str| {
        update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|(_, n)| n.clone())
    };
    let node = find(&shell.t("settings-change-marks", &[])).expect("the check box");
    assert_eq!(node.role(), egui::accesskit::Role::CheckBox);
    assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
    let minimap = find(&shell.t("settings-minimap", &[])).expect("Show minimap");
    assert!(node.bounds().unwrap().y0 > minimap.bounds().unwrap().y0);
}

/// The explanation under a setting is visible and is the check box's
/// accessible description (#190).
#[test]
fn setting_details_are_shown_and_described() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let detail = shell.t("settings-hot-exit-detail", &[]);
    let hot_exit = shell.t("settings-hot-exit", &[]);
    let node = update
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some(hot_exit.as_str()))
        .map(|(_, n)| n)
        .expect("the hot exit check box");
    assert_eq!(node.description(), Some(detail.as_str()));
    let shown = update.nodes.iter().any(|(_, n)| {
        n.role() == egui::accesskit::Role::Label && n.value() == Some(detail.as_str())
            || n.label() == Some(detail.as_str())
    });
    assert!(shown, "the detail is drawn as text");
}

/// A detail that wraps to several lines pushes the next row down
/// instead of drawing over it (#318), in English and in the longest
/// languages, in every settings tab that has details.
#[test]
fn wrapped_details_push_the_next_row_down() {
    use egui::accesskit::Role;
    let details = [
        (SettingsTab::General, "settings-hot-exit-detail"),
        (SettingsTab::General, "settings-local-history-detail"),
        (SettingsTab::General, "settings-check-updates-detail"),
        (SettingsTab::Editor, "settings-suggest-words-detail"),
        (SettingsTab::Editor, "settings-close-pairs-detail"),
        (SettingsTab::View, "settings-indent-guides-detail"),
        (SettingsTab::Appearance, "settings-theme-system-detail"),
        (SettingsTab::Appearance, "settings-tab-scroll-arrows-detail"),
    ];
    for locale in ["en-US", "fi-FI", "de-DE"] {
        let mut wrapped = false;
        for (tab, id) in details {
            if text3_app::STORE && id == "settings-check-updates-detail" {
                continue;
            }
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
            shell.settings_open = true;
            shell.settings_tab = tab;
            // Grid row heights settle on the frame after the first.
            for _ in 0..3 {
                frame(&ctx, &mut shell, None);
            }
            let update = frame(&ctx, &mut shell, None);
            let text = shell.t(id, &[]);
            let rect = |n: &egui::accesskit::Node| n.bounds().expect("laid out");
            let detail = update
                .nodes
                .iter()
                .map(|(_, n)| n)
                .find(|n| n.value() == Some(text.as_str()) || n.label() == Some(text.as_str()))
                .map(rect)
                .unwrap_or_else(|| panic!("{locale}: {id} is shown"));
            wrapped |= detail.height() > 30.0;
            // The next row: the nearest control or text starting below
            // the detail's top, not a container around it.
            let next = update
                .nodes
                .iter()
                .map(|(_, n)| n)
                .filter(|n| {
                    matches!(
                        n.role(),
                        Role::Label
                            | Role::CheckBox
                            | Role::RadioButton
                            | Role::Button
                            | Role::ComboBox
                    )
                })
                .filter_map(|n| n.bounds())
                .filter(|b| b.y0 > detail.y0 + 1.0 && b.x0 < detail.x1 && b.x1 > detail.x0)
                .min_by(|a, b| a.y0.total_cmp(&b.y0));
            if let Some(next) = next {
                assert!(
                    detail.y1 <= next.y0,
                    "{locale}: {id} ends at {} but the next row starts at {}",
                    detail.y1,
                    next.y0
                );
            }
        }
        assert!(
            wrapped,
            "{locale}: some detail wraps, or the test proves nothing"
        );
    }
}

/// Settings › General: one combo box named "Check for updates" (#295),
/// whose description follows the channel; nightly says untested (and
/// nothing about signing). Choosing an item from the keyboard or a screen reader
/// sets the channel.
#[test]
fn update_channel_combo_box() {
    if text3_app::STORE {
        return;
    }
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    let name = shell.t("settings-check-updates", &[]);
    let find = |u: &egui::accesskit::TreeUpdate, label: &str| {
        u.nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|(id, n)| (*id, n.clone()))
    };
    frame(&ctx, &mut shell, None);
    let update = frame(&ctx, &mut shell, None);
    let (combo, node) = find(&update, &name).expect("the combo box, by its name");
    assert_eq!(node.role(), egui::accesskit::Role::ComboBox);
    assert_eq!(
        node.description(),
        Some(shell.t("settings-check-updates-detail", &[]).as_str())
    );
    assert_eq!(
        node.value(),
        Some(shell.t("settings-updates-off", &[]).as_str())
    );
    // Open it as a screen reader would, then pick Nightly builds.
    let click = |target_node| {
        vec![egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node,
                data: None,
            },
        )]
    };
    let run = |shell: &mut Shell, events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.settings_window(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    };
    run(&mut shell, click(combo));
    let update = run(&mut shell, Vec::new());
    let nightly = shell.t("settings-updates-nightly", &[]);
    let (item, _) = find(&update, &nightly).expect("the open list");
    run(&mut shell, click(item));
    run(&mut shell, Vec::new());
    assert_eq!(shell.settings.update_channel, UpdateChannel::Nightly);
    let update = run(&mut shell, Vec::new());
    let (_, node) = find(&update, &name).unwrap();
    let detail = shell.t("settings-updates-nightly-detail", &[]);
    assert_eq!(node.description(), Some(detail.as_str()));
    assert!(detail.contains("not tested") && !detail.contains("sign"));
}

/// One frame of Settings in `locale`; returns the AccessKit update and
/// the text drawn, as (text, rect).
fn frame_with_text(
    ctx: &egui::Context,
    shell: &mut Shell,
) -> (egui::accesskit::TreeUpdate, Vec<(String, egui::Rect)>) {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(900.0, 700.0),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        shell.settings_window(&ctx);
    });
    out.textures_delta.clear();
    let mut texts = Vec::new();
    for c in &out.shapes {
        if let egui::Shape::Text(t) = &c.shape {
            texts.push((
                t.galley.text().to_owned(),
                t.galley.rect.translate(t.pos.to_vec2()),
            ));
        }
    }
    (out.platform_output.accesskit_update.unwrap(), texts)
}

fn localized_shell(locale: &str) -> Shell {
    let mut shell = localized_shell_bare(locale);
    // Settings › Extensions (#945): a package with long names and an
    // error, and a folder that is none.
    shell.ext.packages = vec![crate::extensions::Package {
        id: "long".into(),
        manifest: crate::extensions::Manifest {
            name: "Languages and colours for every day".into(),
            version: "2026.12.30-beta.1".into(),
            description: String::new(),
            author: "The people who made these languages and colours".into(),
            commands: Vec::new(),
        },
        recipes: Vec::new(),
        counts: [12, 34, 56],
        hash: Some(Some([0xab; 32])),
        #[cfg(feature = "extension-code")]
        code: None,
    }];
    shell.ext.broken = vec![crate::extensions::Broken {
        package: "a-folder-with-a-name-of-32-chars".into(),
        removable: true,
    }];
    for package in ["long", "a-folder-with-a-name-of-32-chars"] {
        shell.ext.errors.push(crate::extensions::ExtError {
            package: package.into(),
            reason: crate::extensions::Reason::BadId,
        });
    }
    shell
}

fn localized_shell_bare(locale: &str) -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&[locale]).unwrap(),
        Vec::new(),
        0,
        None,
        Settings::default(),
        None,
    )
}

/// The section list is left-aligned (#361): every tab starts at the
/// same left edge, its text sits 8 px in and vertically centred, and
/// the list is wide enough for the longest name (Greek), so no text
/// runs past its tab.
#[test]
fn section_list_is_left_aligned_and_fits_its_names() {
    for locale in ["en-US", "el-GR", "fi-FI", "ja-JP"] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.settings_open = true;
        for _ in 0..2 {
            frame_with_text(&ctx, &mut shell);
        }
        let (update, texts) = frame_with_text(&ctx, &mut shell);
        let tabs: Vec<_> = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Tab)
            .map(|(_, n)| {
                let b = n.bounds().expect("laid out");
                let label = n.label().or(n.value()).unwrap_or_default().to_owned();
                (label, b)
            })
            .collect();
        assert_eq!(tabs.len(), 7, "{locale}: seven sections");
        for (label, b) in &tabs {
            assert!(
                (b.x0 - tabs[0].1.x0).abs() < 0.5,
                "{locale}: {label} shares the left edge"
            );
            assert!(
                b.height() >= 24.0,
                "{locale}: {label} row is {}",
                b.height()
            );
            let (_, text) = texts
                .iter()
                .find(|(t, _)| t == label)
                .unwrap_or_else(|| panic!("{locale}: {label} is drawn"));
            let inset = f64::from(text.left()) - b.x0;
            assert!(
                (inset - 8.0).abs() < 1.0,
                "{locale}: {label} text starts {inset} px in"
            );
            assert!(
                f64::from(text.right()) <= b.x1,
                "{locale}: {label} text ends inside its tab"
            );
            let dy = f64::from(text.center().y) - (b.y0 + b.y1) / 2.0;
            assert!(dy.abs() < 2.0, "{locale}: {label} is centred ({dy})");
        }
    }
}

/// The shortcut table's columns line up across all menu groups and
/// the command names wrap instead of pushing the keys over (#363), in
/// the longest languages and with the narrowest page. The names keep
/// one column gap from the keys: 16 px, or 8 px where Reset stacks
/// under Change (#450).
#[test]
fn shortcut_columns_line_up_and_names_wrap() {
    for locale in ["en-US", "fi-FI", "el-GR", "uk-UA"] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Shortcuts;
        // One customised row without keys shows where Reset goes.
        let custom = MenuAction::ALL
            .into_iter()
            .find(|a| a.shortcut(&shell.settings.keymap).is_none())
            .unwrap();
        shell
            .settings
            .keymap
            .custom
            .insert(custom.command_id().to_owned(), None);
        for _ in 0..3 {
            frame(&ctx, &mut shell, None);
        }
        let update = frame(&ctx, &mut shell, None);
        let command = shell.t(custom.label_id(), &[]);
        let command = command.trim_end_matches('…').to_owned();
        let button = |id: &str| {
            let name = shell.t(id, &[("command", command.clone().into())]);
            update
                .nodes
                .iter()
                .find(|(_, n)| {
                    n.role() == egui::accesskit::Role::Button && n.label() == Some(&name)
                })
                .and_then(|(_, n)| n.bounds())
                .unwrap_or_else(|| panic!("{locale}: {name}"))
        };
        let (change, reset) = (
            button("a11y-shortcut-change"),
            button("a11y-shortcut-reset"),
        );
        let stacked = reset.y0 >= change.y1;
        let gap = if stacked {
            SHORTCUT_COL_GAP / 2.0
        } else {
            SHORTCUT_COL_GAP
        };
        eprintln!("{locale}: stacked {stacked}");
        let bounds = |text: &str| {
            update
                .nodes
                .iter()
                .map(|(_, n)| n)
                .filter(|n| n.role() == egui::accesskit::Role::Label)
                .find(|n| n.value() == Some(text) || n.label() == Some(text))
                .and_then(|n| n.bounds())
        };
        let mut keys_x = None;
        let mut groups = std::collections::BTreeSet::new();
        let mut wrapped = 0;
        for a in MenuAction::ALL {
            let Some(k) = a.shortcut(&shell.settings.keymap) else {
                continue;
            };
            let keys = ctx.format_shortcut(&k);
            let label = shell.t(a.label_id(), &[]);
            let label = label.trim_end_matches('…');
            let key_b = bounds(&keys).unwrap_or_else(|| panic!("{locale}: {keys} shown"));
            let name_b = bounds(label).unwrap_or_else(|| panic!("{locale}: {label} shown"));
            let x = *keys_x.get_or_insert(key_b.x0);
            assert!(
                (key_b.x0 - x).abs() < 0.5,
                "{locale}: {label}: keys at {} not {x}",
                key_b.x0
            );
            assert!(
                name_b.x1 + f64::from(gap) - 0.5 <= key_b.x0,
                "{locale}: {label} ends at {} into the keys at {}",
                name_b.x1,
                key_b.x0
            );
            groups.insert(a.command_id().split('.').next().unwrap_or_default());
            if name_b.height() > 24.0 {
                wrapped += 1;
            }
        }
        assert!(groups.len() > 3, "{locale}: rows from several groups");
        eprintln!("{locale}: {wrapped} names wrapped");
        if locale == "fi-FI" {
            assert!(wrapped > 0, "a long name wraps, or the test proves nothing");
        }
        // While a row waits for a chord, its prompt wraps inside the
        // keys column instead of moving it.
        shell.recording = Some(MenuAction::Save);
        for _ in 0..3 {
            frame(&ctx, &mut shell, None);
        }
        let update = frame(&ctx, &mut shell, None);
        let prompt = shell.t("settings-shortcut-press", &[]);
        let find = |text: &str| {
            update
                .nodes
                .iter()
                .map(|(_, n)| n)
                .filter(|n| n.role() == egui::accesskit::Role::Label)
                .find(|n| n.value() == Some(text) || n.label() == Some(text))
                .and_then(|n| n.bounds())
        };
        let p = find(&prompt).expect("the prompt");
        let x = keys_x.unwrap();
        assert!(
            (p.x0 - x).abs() < 0.5,
            "{locale}: the prompt is in the column"
        );
        let other = MenuAction::Open.shortcut(&shell.settings.keymap).unwrap();
        let other = find(&ctx.format_shortcut(&other)).unwrap();
        assert!((other.x0 - x).abs() < 0.5, "{locale}: the column stays put");
    }
}

/// Settings › Appearance (#362): Theme, the tab scroll arrows' check
/// box (#550), Font and Font size are found by
/// their names in that focus order after the section tabs, Match
/// system's explanation is the Theme picker's description, and Dark
/// is chosen with Down and Return; browsing alone changes nothing.
#[test]
fn appearance_controls_are_named_and_keyboard_usable() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.settings_open = true;
    shell.settings_tab = SettingsTab::Appearance;
    shell.font_families = Some(text3_app::fonts::FontList {
        recommended: vec!["Menlo".into()],
        others: Vec::new(),
    });
    let run = |shell: &mut Shell, events: Vec<egui::Event>| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 700.0),
            )),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.settings_window(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    };
    let find = |u: &egui::accesskit::TreeUpdate, label: &str| {
        u.nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|(id, n)| (*id, n.clone()))
    };
    let key = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    run(&mut shell, Vec::new());
    let update = run(&mut shell, Vec::new());
    let theme_l = shell.t("settings-theme", &[]);
    let names = [
        theme_l.clone(),
        shell.t("settings-theme-open-folder", &[]),
        shell.t("settings-theme-import", &[]),
        shell.t("settings-icons", &[]),
        shell.t("settings-tab-scroll-arrows", &[]),
        shell.t("settings-font", &[]),
        shell.t("settings-font-size", &[]),
    ];
    let ids: Vec<_> = names
        .iter()
        .map(|n| find(&update, n).unwrap_or_else(|| panic!("{n} by its name")))
        .collect();
    assert_eq!(ids[0].1.role(), egui::accesskit::Role::ComboBox);
    assert_eq!(ids[3].1.role(), egui::accesskit::Role::ComboBox);
    assert_eq!(ids[4].1.role(), egui::accesskit::Role::CheckBox);
    assert_eq!(
        ids[4].1.description(),
        Some(shell.t("settings-tab-scroll-arrows-detail", &[]).as_str())
    );
    assert_eq!(ids[5].1.role(), egui::accesskit::Role::ComboBox);
    assert_eq!(
        ids[0].1.description(),
        Some(shell.t("settings-theme-system-detail", &[]).as_str())
    );
    // Tab order: the selected section tab, Theme, Open Themes Folder,
    // Import theme, Icons, Show arrows to scroll the tabs, Font, Font size.
    shell.settings_focus = true;
    run(&mut shell, Vec::new());
    for (n, (id, _)) in names.iter().zip(&ids) {
        let update = run(&mut shell, vec![key(egui::Key::Tab)]);
        assert_eq!(update.focus, *id, "Tab reaches {n} next");
    }
    // From the keyboard alone: Tab to Theme, Space opens the list,
    // Down twice browses (nothing changes yet), Return picks Dark.
    shell.settings_focus = true;
    run(&mut shell, Vec::new());
    let update = run(&mut shell, vec![key(egui::Key::Tab)]);
    assert_eq!(update.focus, ids[0].0, "Theme has the focus");
    run(&mut shell, vec![key(egui::Key::Space)]);
    run(&mut shell, Vec::new());
    assert!(egui::Popup::is_any_open(&ctx), "Space opens the list");
    run(&mut shell, vec![key(egui::Key::ArrowDown)]);
    run(&mut shell, vec![key(egui::Key::ArrowDown)]);
    assert_eq!(shell.settings.theme, ThemeChoice::System, "browsing");
    let update = run(&mut shell, Vec::new());
    assert_eq!(update.focus, ids[0].0, "the arrows keep the focus on Theme");
    run(&mut shell, vec![key(egui::Key::Enter)]);
    run(&mut shell, Vec::new());
    assert_eq!(shell.settings.theme, ThemeChoice::Dark);
    assert_eq!(shell.settings.color_theme, None);
    let update = run(&mut shell, Vec::new());
    let (_, node) = find(&update, &theme_l).unwrap();
    assert_eq!(node.description(), None, "the detail is Match system's");
    assert_eq!(
        node.value(),
        Some(shell.t("settings-theme-dark", &[]).as_str())
    );
    // Escape closes the list and leaves the focus on Theme.
    run(&mut shell, vec![key(egui::Key::Space)]);
    run(&mut shell, Vec::new());
    assert!(egui::Popup::is_any_open(&ctx));
    run(&mut shell, vec![key(egui::Key::Escape)]);
    let update = run(&mut shell, Vec::new());
    assert!(!egui::Popup::is_any_open(&ctx), "Escape closes the list");
    assert!(shell.settings_open, "and not Settings");
    assert_eq!(update.focus, ids[0].0, "the focus stays on Theme");
    // Once the list is closed, the arrows move the focus again (#391),
    // from the very next frame, whichever key closed it.
    for close in [egui::Key::Escape, egui::Key::Enter] {
        shell.settings_focus = true;
        run(&mut shell, Vec::new());
        run(&mut shell, vec![key(egui::Key::Tab)]);
        run(&mut shell, vec![key(egui::Key::Space)]);
        run(&mut shell, Vec::new());
        assert!(egui::Popup::is_any_open(&ctx));
        run(&mut shell, vec![key(close)]);
        assert!(!egui::Popup::is_any_open(&ctx), "{close:?} closes the list");
        run(&mut shell, vec![key(egui::Key::ArrowDown)]);
        let update = run(&mut shell, Vec::new());
        assert_ne!(update.focus, ids[0].0, "Down leaves Theme after {close:?}");
    }
}

/// No translation widens or lengthens Settings (#362, #390): on every
/// page and in every language, opened there or reached from Keyboard
/// Shortcuts, the window ends where English Keyboard Shortcuts ends
/// and is as tall, its default size; a long page scrolls. With
/// Greek's widest section list the
/// page is the narrowest the layout allows (440 px plus the
/// separator), where the shortcut table still lines up (#363). Long
/// check boxes and the language note wrap instead: in Greek, Restore
/// session takes more than one line and keeps its whole name, and the
/// note is the Language list's description.
#[test]
fn long_translations_do_not_widen_settings() {
    use egui::accesskit::Role;
    let locales: std::collections::BTreeSet<&str> = text3_i18n::tags().collect();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let folders: std::collections::BTreeSet<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .map(|p| p.file_name().unwrap().to_str().unwrap().to_owned())
        .collect();
    assert!(
        folders
            .iter()
            .map(String::as_str)
            .eq(locales.iter().copied()),
        "locales/ {folders:?} is not text3_i18n::tags() {locales:?}"
    );
    let tabs = [
        SettingsTab::Shortcuts,
        SettingsTab::General,
        SettingsTab::Editor,
        SettingsTab::View,
        SettingsTab::Appearance,
        SettingsTab::Toolbar,
        SettingsTab::Extensions,
    ];
    // Settings opened on the first page, then each next page shown.
    let visit = |locale: &str, pages: &[SettingsTab]| {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.settings_open = true;
        // No font scan: Editor and Appearance list these.
        shell.font_families = Some(text3_app::fonts::FontList {
            recommended: vec!["Menlo".into()],
            others: Vec::new(),
        });
        let mut update = None;
        for &tab in pages {
            shell.settings_tab = tab;
            for _ in 0..4 {
                update = Some(frame(&ctx, &mut shell, None));
            }
        }
        (update.unwrap(), shell)
    };
    let render = |locale: &str, tab: SettingsTab| visit(locale, &[tab]);
    let height = |update: &egui::accesskit::TreeUpdate| {
        let b = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Window)
            .find_map(|(_, n)| n.bounds())
            .expect("the Settings window");
        b.y1 - b.y0
    };
    let edges = |update: &egui::accesskit::TreeUpdate| {
        let right = update
            .nodes
            .iter()
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.x1)
            .fold(0.0, f64::max);
        // The page: from the section list to the right edge.
        let list = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Tab)
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.x1)
            .fold(0.0, f64::max);
        (right, right - list)
    };
    let (en_shortcuts, _) = render("en-US", SettingsTab::Shortcuts);
    let (first, _) = edges(&en_shortcuts);
    let tall = height(&en_shortcuts);
    let mut wrong = Vec::new();
    for &locale in &locales {
        for tab in tabs {
            for (how, pages) in [
                ("opened", &[tab][..]),
                ("from Shortcuts", &[SettingsTab::Shortcuts, tab][..]),
            ] {
                let (update, _) = visit(locale, pages);
                let (right, page) = edges(&update);
                let h = height(&update);
                // Greek has the widest section list, so the narrowest page.
                let narrow = locale != "el-GR" || page < 500.0;
                if (right - first).abs() >= 0.5 || (h - tall).abs() >= 0.5 || !narrow {
                    wrong.push(format!(
                        "{locale} {tab:?} {how}: ends at {right}, {h} px tall, page {page}"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "en-US Shortcuts ends at {first} and is {tall} px tall; not so: {wrong:#?}"
    );

    // English needs no scrolling: the first layout pass of a page does
    // not wrap at a narrow column and leave it tall.
    for tab in [SettingsTab::General, SettingsTab::Editor, SettingsTab::View] {
        let (update, _) = render("en-US", tab);
        let window = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Window)
            .find_map(|(_, n)| n.bounds())
            .unwrap();
        let bottom = update
            .nodes
            .iter()
            // The window and its resize handles are not content.
            .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.y1)
            .fold(0.0, f64::max);
        assert!(bottom <= window.y1, "{tab:?} ends at {bottom}: {window:?}");
    }

    // Wrapped, not cut: the Greek check box is taller and named in full.
    let restore = |locale: &str| {
        let (update, shell) = render(locale, SettingsTab::General);
        let name = shell.t("settings-restore-session", &[]);
        let node = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(name.as_str()))
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| panic!("{locale}: Restore session by its whole name"));
        let b = node.bounds().unwrap();
        b.y1 - b.y0
    };
    let (en, el) = (restore("en-US"), restore("el-GR"));
    assert!(el > en + 1.0, "Greek wraps: {el} px, English {en} px");

    // Each row is as tall as its wrapped text: the narrow first layout
    // pass leaves no gap under the Greek Keep unsaved changes detail.
    let (update, shell) = render("el-GR", SettingsTab::General);
    let bounds = |key: &str| {
        let text = shell.t(key, &[]);
        update
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(text.as_str()) || n.value() == Some(text.as_str()))
            .and_then(|(_, n)| n.bounds())
            .unwrap_or_else(|| panic!("{key} is shown"))
    };
    for (detail, next) in [
        ("settings-hot-exit-detail", "settings-auto-save"),
        ("settings-auto-save-detail", "settings-local-history"),
    ] {
        let gap = bounds(next).y0 - bounds(detail).y1;
        assert!((gap - 10.0).abs() < 1.0, "{gap} px under {detail}");
    }

    // The language note describes the Language list.
    let (update, shell) = render("el-GR", SettingsTab::General);
    let note = shell.t("settings-language-note", &[]);
    let system = shell.t("settings-language-system", &[]);
    let combo = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == Role::ComboBox && n.value() == Some(system.as_str()))
        .map(|(_, n)| n)
        .expect("the Language list");
    assert_eq!(combo.description(), Some(note.as_str()));
}

/// Tab brings a control below the fold into view (#390, G3): in Greek
/// General is longer than the window, and Tab to Default apps scrolls
/// the page until the button is inside it.
#[test]
fn tab_scrolls_the_focused_setting_into_view() {
    use egui::accesskit::Role;
    if text3_app::STORE {
        return; // No Default apps row in the App Store build.
    }
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = localized_shell("el-GR");
    shell.settings_open = true;
    shell.settings_focus = true;
    let mut time = 0.0;
    let mut run = |shell: &mut Shell, events: Vec<egui::Event>| {
        time += 0.5;
        let input = egui::RawInput {
            // Lower than the window opens, so that the page scrolls.
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 500.0),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.settings_window(&ctx);
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    };
    let tab = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let name = shell.t("settings-default-apps-button", &[]);
    let bounds = |u: &egui::accesskit::TreeUpdate, role: Role, label: Option<&str>| {
        u.nodes
            .iter()
            .find(|(_, n)| n.role() == role && (label.is_none() || n.label() == label))
            .and_then(|(id, n)| n.bounds().map(|b| (*id, b)))
    };
    for _ in 0..4 {
        run(&mut shell, Vec::new());
    }
    let update = run(&mut shell, Vec::new());
    let (button, below) = bounds(&update, Role::Button, Some(&name)).unwrap();
    // The scroll bar spans the page's visible height.
    let (_, page) = bounds(&update, Role::ScrollBar, None).expect("the page scrolls");
    assert!(
        below.y1 > page.y1,
        "the button starts below the fold: {below:?} {page:?}"
    );
    let mut focused = false;
    for _ in 0..12 {
        let update = run(&mut shell, vec![tab.clone()]);
        if update.focus == button {
            focused = true;
            break;
        }
    }
    assert!(focused, "Tab reaches Default apps");
    let mut update = run(&mut shell, Vec::new());
    for _ in 0..8 {
        update = run(&mut shell, Vec::new());
    }
    let (_, shown) = bounds(&update, Role::Button, Some(&name)).unwrap();
    let (_, page) = bounds(&update, Role::ScrollBar, None).unwrap();
    assert!(
        shown.y0 >= page.y0 && shown.y1 <= page.y1,
        "the focused button is inside the page: {shown:?} {page:?}"
    );
}

/// The Theme list has three groups (#362): the Text³ themes (Match
/// system without a swatch), the bundled themes, then the user's own.
#[test]
fn theme_rows_are_grouped() {
    let (themes, _) = crate::themes::all(None);
    let mut with_user = themes.clone();
    with_user.push(crate::themes::ThemeEntry {
        id: "user:mine".into(),
        name: "Mine".into(),
        palette: &theme::DARK,
        low_contrast: None,
    });
    let rows = theme_rows(&with_user, &|id: &str| id.to_owned());
    assert_eq!(rows.len(), 5 + themes.len() + 1);
    assert_eq!(rows[0].value, ThemePick::Builtin(ThemeChoice::System));
    assert!(rows[0].swatch.is_none());
    assert!(rows[1..].iter().all(|r| r.swatch.is_some()));
    let groups: Vec<u8> = rows.iter().map(|r| r.group).collect();
    assert!(groups.is_sorted(), "groups follow each other: {groups:?}");
    assert_eq!(groups[4..7], [0, 1, 1]);
    assert_eq!(rows.last().unwrap().group, 2);
}

/// The Font size box shows its number with the locale's own unit (#388),
/// as a screen reader reads it.
#[test]
fn font_size_unit_is_localized() {
    for locale in text3_i18n::tags() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Appearance;
        shell.settings.font_size = 17.0;
        frame(&ctx, &mut shell, None);
        let update = frame(&ctx, &mut shell, None);
        let name = shell.t("settings-font-size", &[]);
        let shown = shell.t("settings-font-size-value", &[("size", "17.0".into())]);
        assert!(
            shown.contains("17.0") && shown != "17.0",
            "{locale}: {shown}"
        );
        let (_, node) = update
            .nodes
            .iter()
            .find(|(_, n)| {
                n.label() == Some(name.as_str()) && n.role() == egui::accesskit::Role::SpinButton
            })
            .unwrap_or_else(|| panic!("{locale}: {name} by its name"));
        assert_eq!(node.value(), Some(shown.as_str()), "{locale}");
    }
}

/// The preview is cut at its frame, so 40 pt does not widen Settings
/// (#362).
#[test]
fn large_font_preview_does_not_widen_the_page() {
    let width = |size: f32| {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = shell();
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Appearance;
        shell.settings.font_size = size;
        for _ in 0..3 {
            frame(&ctx, &mut shell, None);
        }
        let update = frame(&ctx, &mut shell, None);
        // The right edge of everything drawn.
        update
            .nodes
            .iter()
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.x1)
            .fold(0.0, f64::max)
    };
    let normal = width(13.0);
    let large = width(text3_app::settings::FONT_SIZE_MAX);
    assert!(normal > 0.0 && large <= normal + 0.5, "{large} > {normal}");
}

/// Settings stays inside a narrow main window (#445): at 560 × 400 pt
/// and at the smallest main window, on every page in English and in
/// Greek (the widest section list), the window is inside the screen.
/// At 560 pt nothing on a page runs past the window either: the
/// section list gives way, names and rows wrap, drop-downs narrow and
/// long pages scroll; only the smallest window scrolls sideways.
#[test]
fn settings_fits_a_narrow_main_window() {
    use egui::accesskit::Role;
    let mut wrong = Vec::new();
    for size in [
        egui::vec2(560.0, 400.0),
        egui::Vec2::from(text3_app::screenfit::MIN_INNER),
    ] {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        // Every language at 560 pt; at the smallest window English
        // and Greek, the widest section list.
        let locales: Vec<&str> = if size.x >= 560.0 {
            text3_i18n::tags().collect()
        } else {
            vec!["en-US", "el-GR"]
        };
        for &locale in &locales {
            for tab in [
                SettingsTab::General,
                SettingsTab::Editor,
                SettingsTab::View,
                SettingsTab::Appearance,
                SettingsTab::Toolbar,
                SettingsTab::Shortcuts,
                SettingsTab::Extensions,
            ] {
                let ctx = egui::Context::default();
                ctx.enable_accesskit();
                let mut shell = localized_shell(locale);
                shell.settings_open = true;
                shell.settings_tab = tab;
                shell.font_families = Some(text3_app::fonts::FontList {
                    recommended: vec!["Menlo".into()],
                    others: Vec::new(),
                });
                let mut update = None;
                for _ in 0..4 {
                    let input = egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    };
                    let mut out = ctx.run_ui(input, |ui| {
                        let ctx = ui.ctx().clone();
                        shell.settings_window(&ctx);
                    });
                    out.textures_delta.clear();
                    update = out.platform_output.accesskit_update;
                }
                let update = update.unwrap();
                let window = update
                    .nodes
                    .iter()
                    .filter(|(_, n)| n.role() == Role::Window)
                    .find_map(|(_, n)| n.bounds())
                    .expect("the Settings window");
                let inside = |b: egui::accesskit::Rect| {
                    b.x0 >= -0.5
                        && b.y0 >= -0.5
                        && b.x1 <= f64::from(size.x) + 0.5
                        && b.y1 <= f64::from(size.y) + 0.5
                };
                // Clear of the main window's edges, too.
                let clear = window.x0 >= 4.0 && window.x1 <= f64::from(size.x) - 4.0;
                if !inside(window) || !clear {
                    wrong.push(format!("{size:?} {locale} {tab:?}: window {window:?}"));
                }
                let right = update
                    .nodes
                    .iter()
                    .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
                    .filter_map(|(_, n)| n.bounds())
                    .map(|b| b.x1)
                    .fold(0.0, f64::max);
                // At 560 pt every page fits without sideways
                // scrolling: nothing runs into the window's 12 px
                // margin and 1 px stroke.
                if size.x >= 560.0 && right > window.x1 - 13.0 + 0.5 {
                    wrong.push(format!(
                        "{size:?} {locale} {tab:?}: content to {right}, window {window:?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "outside: {wrong:#?}");
}

/// In a low main window the section list scrolls (#1157), and the
/// arrow keys bring the last section into view.
#[test]
fn the_last_section_is_reached_in_a_low_window() {
    let smallest = egui::Vec2::from(text3_app::screenfit::MIN_INNER);
    for height in [smallest.y, 330.0, 360.0, 400.0] {
        let size = egui::vec2(smallest.x, height);
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell("el-GR");
        shell.settings_open = true;
        shell.settings_focus = true;
        let show = |shell: &mut Shell, keys: &[egui::Key]| {
            let key = |&key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events: keys.iter().map(key).collect(),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        for _ in 0..4 {
            show(&mut shell, &[]);
        }
        show(&mut shell, &[egui::Key::End]);
        assert_eq!(shell.settings_tab, SettingsTab::Extensions);
        for _ in 0..30 {
            show(&mut shell, &[]);
        }
        let update = show(&mut shell, &[]);
        let last = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Tab)
            .find(|(_, n)| n.is_selected() == Some(true))
            .and_then(|(_, n)| n.bounds())
            .unwrap();
        assert!(
            last.y0 >= 0.0 && last.y1 <= f64::from(size.y),
            "{height}: {last:?}"
        );
    }
}

/// Dragged narrower in a wide main window, Settings stops at its
/// layout's natural width (#445): the section list, the separator and
/// the 440 px page, so Change buttons and rows never need sideways
/// scrolling there. The Preset row stays one line of label height.
#[test]
fn settings_drag_stops_at_its_natural_width() {
    use egui::accesskit::Role;
    for locale in ["en-US", "hu-HU", "el-GR"] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Shortcuts;
        let mut step = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 700.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        let mut update = step(Vec::new());
        for _ in 0..3 {
            update = step(Vec::new());
        }
        let edge = update
            .nodes
            .iter()
            .find(|(_, n)| {
                n.role() == Role::Splitter && n.label().is_some_and(|l| l.contains("right edge"))
            })
            .and_then(|(_, n)| n.bounds())
            .expect("the right resize edge");
        let y = ((edge.y0 + edge.y1) / 2.0) as f32;
        let at = egui::pos2(((edge.x0 + edge.x1) / 2.0) as f32, y);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        step(vec![egui::Event::PointerMoved(at)]);
        step(vec![button(at, true)]);
        for x in [at.x - 100.0, at.x - 300.0, 0.0] {
            step(vec![egui::Event::PointerMoved(egui::pos2(x, y))]);
        }
        step(vec![button(egui::pos2(0.0, y), false)]);
        for _ in 0..3 {
            update = step(Vec::new());
        }
        let window = update
            .nodes
            .iter()
            .filter(|(_, n)| n.role() == Role::Window)
            .find_map(|(_, n)| n.bounds())
            .expect("the Settings window");
        let names = [
            "settings-tab-general",
            "settings-tab-editor",
            "settings-tab-appearance",
            "settings-shortcuts",
        ]
        .map(|id| shell.t(id, &[]));
        // The body plus the 12 px margin and 1 px stroke on both sides.
        let natural = settings_list_width(&ctx, names.into_iter())
            + settings_separator(&ctx.global_style())
            + SETTINGS_PAGE
            + 26.0;
        let width = (window.x1 - window.x0) as f32;
        assert!(
            (width - natural).abs() < 1.5,
            "{locale}: dragged to {width} px, natural {natural}"
        );
        let right = update
            .nodes
            .iter()
            .filter(|(_, n)| !matches!(n.role(), Role::Window | Role::Splitter))
            .filter_map(|(_, n)| n.bounds())
            .map(|b| b.x1)
            .fold(0.0, f64::max);
        assert!(
            right <= window.x1 - 12.5,
            "{locale}: content to {right}: {window:?}"
        );
        let preset = shell.t("settings-keymap-preset", &[]);
        let label = update
            .nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Label && n.value() == Some(preset.as_str()))
            .and_then(|(_, n)| n.bounds())
            .expect("the Preset label");
        assert!(label.y1 - label.y0 < 18.0, "{locale}: Preset is {label:?}");
    }
}

/// Settings › Editor names the spelling dictionaries, not their codes
/// (#451): the combo box is named "Spelling language" and shows the
/// chosen dictionary's name, the list names each one (with the region
/// where two share a language), and choosing one keeps its code.
#[test]
fn spelling_languages_are_named() {
    use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
    const UK: &str = "English (United Kingdom)";
    const US: &str = "English (United States)";
    for locale in ["en-US", "fi-FI"] {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut shell = localized_shell(locale);
        shell.spell.langs = Some(vec!["en_US".into(), "en_GB".into(), "fi_FI".into()]);
        shell.settings.spelling_language = Some("en_GB".into());
        shell.settings_open = true;
        shell.settings_tab = SettingsTab::Editor;
        let run = |shell: &mut Shell, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(900.0, 1000.0),
                )),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let ctx = ui.ctx().clone();
                shell.settings_window(&ctx);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.unwrap()
        };
        let click = |target_node| {
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_tree: TreeId::ROOT,
                target_node,
                data: None,
            })]
        };
        let find = |u: &TreeUpdate, label: &str| {
            u.nodes
                .iter()
                .find(|(_, n)| n.label() == Some(label))
                .map(|(id, n)| (*id, n.clone()))
        };
        let no_codes = |u: &TreeUpdate| {
            for (_, n) in &u.nodes {
                for text in [n.label(), n.value()].into_iter().flatten() {
                    for code in ["en_US", "en_GB", "fi_FI"] {
                        assert!(!text.contains(code), "{locale}: {code} shown in {text:?}");
                    }
                }
            }
        };
        let name = shell.t("settings-spelling-language", &[]);
        run(&mut shell, Vec::new());
        let update = run(&mut shell, Vec::new());
        let (combo, node) =
            find(&update, &name).unwrap_or_else(|| panic!("{locale}: the combo box"));
        assert_eq!(node.role(), Role::ComboBox);
        assert_eq!(node.value(), Some(UK), "{locale}: the selected text");
        no_codes(&update);
        run(&mut shell, click(combo));
        let update = run(&mut shell, Vec::new());
        no_codes(&update);
        let match_l = shell.t("settings-spelling-match", &[]);
        for item in [match_l.as_str(), US, UK, "Suomi"] {
            assert!(find(&update, item).is_some(), "{locale}: {item} listed");
        }
        let (suomi, _) = find(&update, "Suomi").unwrap();
        run(&mut shell, click(suomi));
        run(&mut shell, Vec::new());
        assert_eq!(
            shell.settings.spelling_language.as_deref(),
            Some("fi_FI"),
            "{locale}: the setting keeps the code"
        );
        let update = run(&mut shell, Vec::new());
        let (_, node) = find(&update, &name).unwrap();
        assert_eq!(node.value(), Some("Suomi"), "{locale}");
        // A stored dictionary this system lacks keeps its region, and
        // a new list is named again.
        shell.spell.langs = Some(vec!["en_US".into(), "fi_FI".into()]);
        shell.settings.spelling_language = Some("en_GB".into());
        run(&mut shell, Vec::new());
        let update = run(&mut shell, Vec::new());
        let (_, node) = find(&update, &name).unwrap();
        assert_eq!(node.value(), Some(UK), "{locale}: a missing code");
        let named: Vec<&str> = shell
            .spell_language_names()
            .iter()
            .map(|(_, n)| n.as_str())
            .collect();
        assert_eq!(named, ["English", "Suomi"], "{locale}");
    }
}

/// The shortcut list scrolls like the other Settings pages (#450):
/// at 560 × 420 pt and at the default main window, in English and
/// Hungarian, its thin handle shows at rest while the list overflows,
/// the last row scrolls fully into view with the 10 px inset below
/// it, and every Change button ends at the content edge, where the
/// search field and the row stripes end.
#[test]
fn shortcut_list_scrolls_and_aligns_to_the_content_edge() {
    use egui::accesskit::Role;
    let mut wrong = Vec::new();
    for size in [
        egui::vec2(560.0, 420.0),
        egui::Vec2::from(text3_app::screenfit::DEFAULT_INNER),
    ] {
        for locale in ["en-US", "hu-HU"] {
            let ctx = egui::Context::default();
            ctx.enable_accesskit();
            let mut shell = localized_shell(locale);
            shell.settings_open = true;
            shell.settings_tab = SettingsTab::Shortcuts;
            let mut time = 0.0;
            let mut step = |shell: &mut Shell, events: Vec<egui::Event>| {
                time += 0.5;
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    let ctx = ui.ctx().clone();
                    shell.settings_window(&ctx);
                });
                out.textures_delta.clear();
                (out.platform_output.accesskit_update.unwrap(), out.shapes)
            };
            for _ in 0..4 {
                step(&mut shell, Vec::new());
            }
            let (update, shapes) = step(&mut shell, Vec::new());
            let find = |u: &egui::accesskit::TreeUpdate, role: Role, label: Option<&str>| {
                u.nodes
                    .iter()
                    .filter(|(_, n)| n.role() == role)
                    .filter(|(_, n)| label.is_none() || n.label() == label)
                    .find_map(|(_, n)| n.bounds())
            };
            let at = format!("{size:?} {locale}");
            let search_name = shell.t("settings-shortcut-search", &[]);
            let search = find(&update, Role::TextInput, Some(&search_name))
                .unwrap_or_else(|| panic!("{at}: the search field"));
            // The vertical bar; the list never scrolls sideways.
            let bars = |u: &egui::accesskit::TreeUpdate| {
                let all: Vec<_> = u
                    .nodes
                    .iter()
                    .filter(|(_, n)| n.role() == Role::ScrollBar)
                    .filter_map(|(_, n)| n.bounds())
                    .collect();
                let sideways = all.iter().any(|b| b.width() > b.height());
                (all.into_iter().find(|b| b.height() > b.width()), sideways)
            };
            let (bar, sideways) = bars(&update);
            let bar = bar.unwrap_or_else(|| panic!("{at}: the list overflows and has a bar"));
            if sideways {
                wrong.push(format!("{at}: the list scrolls sideways"));
            }
            // The thin handle is drawn at rest, not only on hover.
            let handle = shapes.iter().any(|c| match &c.shape {
                egui::Shape::Rect(r) => {
                    f64::from(r.rect.min.x) >= bar.x0 - 0.5
                        && f64::from(r.rect.max.x) <= bar.x1 + 0.5
                        && r.rect.height() > 8.0
                        && r.fill.a() > 0
                }
                _ => false,
            });
            if !handle {
                wrong.push(format!("{at}: no handle at rest"));
            }
            // Every Change button's accessible name.
            // In the list's order: grouped by menu, in menu order.
            let rows = ["file", "edit", "view", "tools", "window", "app"]
                .into_iter()
                .flat_map(|g| {
                    MenuAction::ALL
                        .into_iter()
                        .filter(move |a| a.command_id().split('.').next() == Some(g))
                        .filter(|a| menu::purchases() || *a != MenuAction::Support)
                        .filter(|a| menu::prints() || *a != MenuAction::Print)
                        .filter(|a| menu::exports() || *a != MenuAction::ExportPdf)
                });
            let rows: Vec<MenuAction> = rows.collect();
            let last_action = *rows.last().unwrap();
            let change_names: Vec<String> = rows
                .iter()
                .copied()
                .map(|a| {
                    let label = shell.t(a.label_id(), &[]);
                    let label = label.trim_end_matches('…').to_owned();
                    match a.shortcut(&shell.settings.keymap) {
                        Some(k) => shell.t(
                            "a11y-shortcut-change-current",
                            &[
                                ("command", label.into()),
                                ("keys", ctx.format_shortcut(&k).into()),
                            ],
                        ),
                        None => shell.t("a11y-shortcut-change", &[("command", label.into())]),
                    }
                })
                .collect();
            let stripes = |shapes: &[egui::epaint::ClippedShape]| {
                let fill = ctx.global_style().visuals.faint_bg_color;
                shapes
                    .iter()
                    .filter_map(|c| match &c.shape {
                        egui::Shape::Rect(r) if r.fill == fill => {
                            let shown = r.rect.intersect(c.clip_rect);
                            shown.is_positive().then_some(shown)
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            };
            let shown = stripes(&shapes);
            if shown.is_empty() {
                wrong.push(format!("{at}: no row stripes"));
            }
            for s in &shown {
                if (f64::from(s.max.x) - search.x1).abs() > 0.5
                    || (f64::from(s.min.x) - search.x0).abs() > 0.5
                {
                    wrong.push(format!("{at}: stripe {s:?}, search {search:?}"));
                    break;
                }
            }
            let mut seen = 0;
            for name in &change_names {
                if let Some(b) = find(&update, Role::Button, Some(name))
                    && b.y1 <= bar.y1
                {
                    seen += 1;
                    if (b.x1 - search.x1).abs() > 0.5 {
                        wrong.push(format!(
                            "{at}: {name} ends at {}, search at {}",
                            b.x1, search.x1
                        ));
                        break;
                    }
                }
            }
            if seen == 0 {
                wrong.push(format!("{at}: no Change button in view"));
            }
            // Wheel to the end of the list.
            let over = egui::pos2(
                ((search.x0 + search.x1) / 2.0) as f32,
                ((search.y1 + bar.y1) / 2.0) as f32,
            );
            let wheel = || {
                vec![
                    egui::Event::PointerMoved(over),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -1.0e5),
                        phase: egui::TouchPhase::Move,
                        modifiers: egui::Modifiers::NONE,
                        source: egui::MouseWheelSource::Wheel,
                    },
                ]
            };
            for _ in 0..3 {
                step(&mut shell, wheel());
            }
            for _ in 0..3 {
                step(&mut shell, Vec::new());
            }
            let (update, _) = step(&mut shell, Vec::new());
            let window = find(&update, Role::Window, None).expect("the Settings window");
            let bar = bars(&update).0.expect("the bar");
            let last = change_names.last().unwrap();
            let Some(b) = find(&update, Role::Button, Some(last)) else {
                wrong.push(format!("{at}: the last Change button is not drawn"));
                continue;
            };
            // Inside the page with the 10 px inset below, and inside
            // the window and the screen.
            if b.y1 > bar.y1 - 10.0 + 0.5
                || b.y0 < bar.y0
                || b.y1 > window.y1 - 13.0 + 0.5
                || b.y1 > f64::from(size.y)
            {
                wrong.push(format!(
                    "{at}: last Change {b:?}, page {bar:?}, window {window:?}"
                ));
            }
            if (b.x1 - search.x1).abs() > 0.5 {
                wrong.push(format!(
                    "{at}: last Change ends at {}, search at {}",
                    b.x1, search.x1
                ));
            }
            // A customised last row shows Reset beside Change, or under
            // it in a narrow page; Change stays at the edge, and both
            // stay in view at the end of the list.
            let a = last_action;
            shell
                .settings
                .keymap
                .custom
                .insert(a.command_id().to_owned(), None);
            for _ in 0..3 {
                step(&mut shell, wheel());
            }
            for _ in 0..3 {
                step(&mut shell, Vec::new());
            }
            let (update, _) = step(&mut shell, Vec::new());
            let label = shell.t(a.label_id(), &[]);
            let label = label.trim_end_matches('…').to_owned();
            let change = shell.t("a11y-shortcut-change", &[("command", label.clone().into())]);
            let reset = shell.t("a11y-shortcut-reset", &[("command", label.into())]);
            let bar = bars(&update).0.expect("the bar");
            let (Some(c), Some(r)) = (
                find(&update, Role::Button, Some(&change)),
                find(&update, Role::Button, Some(&reset)),
            ) else {
                wrong.push(format!("{at}: Change and Reset of a customised row"));
                continue;
            };
            // Under Change at the same width in a narrow page, beside
            // it otherwise. The headless context spells modifiers out,
            // like Windows and Linux (Ctrl+Shift+PageDown), and there
            // Hungarian stacks at 960 pt too, which keeps its longest
            // names to two lines.
            let narrow = size.x < 600.0;
            let stacked = narrow || locale == "hu-HU";
            let placed = if stacked {
                r.y0 >= c.y1 && (r.x0 - c.x0).abs() < 0.5 && (r.x1 - c.x1).abs() < 0.5
            } else {
                r.x1 <= c.x0 && (r.y0 - c.y0).abs() < 0.5
            };
            if !placed || (c.x1 - search.x1).abs() > 0.5 || r.y1 > bar.y1 - 10.0 + 0.5 {
                wrong.push(format!("{at}: Change {c:?}, Reset {r:?}, page {bar:?}"));
            }
            // PM decision on PR #469: at 960 pt names wrap to two lines
            // at most; at 560 pt more lines of a long name are accepted
            // (the narrow edge case; keys wrapping in every row would
            // be worse). At any size names break only between words or
            // after a hyphen, shortcuts only after "+", and every row's
            // text stays in its own cell.
            let label_at = |text: &str| {
                update
                    .nodes
                    .iter()
                    .filter(|(_, n)| n.role() == Role::Label && n.value() == Some(text))
                    .filter_map(|(_, n)| n.bounds())
                    .find(|b| b.x0 >= search.x0 - 0.5)
            };
            let body = egui::TextStyle::Body.resolve(&ctx.global_style());
            let line = ctx.fonts_mut(|f| {
                f.layout_no_wrap("Ag".into(), body.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .y
            });
            let mut prev: Option<(egui::accesskit::Rect, egui::accesskit::Rect)> = None;
            for &a in &rows {
                let name = shell.t(a.label_id(), &[]);
                let name = name.trim_end_matches('…').to_owned();
                let keys = a
                    .shortcut(&shell.settings.keymap)
                    .map(|k| ctx.format_shortcut(&k))
                    .unwrap_or_default();
                let change_name = if keys.is_empty() {
                    shell.t("a11y-shortcut-change", &[("command", name.clone().into())])
                } else {
                    shell.t(
                        "a11y-shortcut-change-current",
                        &[
                            ("command", name.clone().into()),
                            ("keys", keys.clone().into()),
                        ],
                    )
                };
                let (Some(n), Some(c)) = (
                    label_at(&name),
                    find(&update, Role::Button, Some(&change_name)),
                ) else {
                    wrong.push(format!("{at}: row {name} not found"));
                    continue;
                };
                if !narrow && n.height() > 2.0 * f64::from(line) + 0.5 {
                    wrong.push(format!(
                        "{at}: {name} is {} tall, one line {line}",
                        n.height()
                    ));
                }
                // Laid out at the column's width: each line ends at a
                // break point, and nothing is wider than the column.
                let breaks_well = |text: &str, w: f64, style: egui::TextStyle, after: char| {
                    let font = style.resolve(&ctx.global_style());
                    let g = ctx.fonts_mut(|f| {
                        f.layout(text.to_owned(), font, egui::Color32::PLACEHOLDER, w as f32)
                    });
                    let chars: Vec<char> = text.chars().collect();
                    let mut i: usize = 0;
                    let mut ok = g.size().x <= w as f32 + 0.5;
                    for row in &g.rows[..g.rows.len().saturating_sub(1)] {
                        i += row.char_count_including_newline().0;
                        let before = chars.get(i.wrapping_sub(1));
                        let next = chars.get(i);
                        ok &= before.is_some_and(|c| c.is_whitespace() || *c == after)
                            || next.is_some_and(|c| c.is_whitespace());
                    }
                    ok
                };
                if !breaks_well(&name, n.width(), egui::TextStyle::Body, '-') {
                    wrong.push(format!(
                        "{at}: {name} breaks inside a word at {}",
                        n.width()
                    ));
                }
                // In its cell: the name ends before the keys, the keys
                // before the buttons; rows do not overlap.
                let right = if keys.is_empty() {
                    c.x0
                } else {
                    let Some(k) = label_at(&keys) else {
                        wrong.push(format!("{at}: keys {keys} not found"));
                        continue;
                    };
                    if !breaks_well(&keys, k.width(), egui::TextStyle::Monospace, '+') {
                        wrong.push(format!("{at}: {keys} breaks inside a key"));
                    }
                    if k.x1 > c.x0 + 0.5 || k.x0 < n.x1 - 0.5 {
                        wrong.push(format!("{at}: keys {k:?} overlap {n:?} or {c:?}"));
                    }
                    k.x0
                };
                if n.x1 > right + 0.5 {
                    wrong.push(format!("{at}: {name} {n:?} runs into {right}"));
                }
                if let Some((pn, pc)) = prev
                    && (n.y0 < pn.y1 - 0.5 || c.y0 < pc.y1 - 0.5)
                    && n.y0 > pn.y0
                {
                    wrong.push(format!("{at}: {name} overlaps the row above"));
                }
                prev = Some((n, c));
            }
            // Tab from the top of the list reaches both buttons in the
            // order they are on screen and scrolls each into view.
            let id_of = |u: &egui::accesskit::TreeUpdate, name: &str| {
                u.nodes
                    .iter()
                    .find(|(_, n)| n.role() == Role::Button && n.label() == Some(name))
                    .map(|(id, _)| *id)
            };
            let order = if stacked {
                [change.clone(), reset.clone()]
            } else {
                [reset.clone(), change.clone()]
            };
            let up = egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 1.0e5),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
                source: egui::MouseWheelSource::Wheel,
            };
            step(&mut shell, vec![egui::Event::PointerMoved(over), up]);
            shell.settings_focus = true;
            for _ in 0..3 {
                step(&mut shell, Vec::new());
            }
            let tab = egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let mut next = 0;
            for _ in 0..400 {
                let (u, _) = step(&mut shell, vec![tab.clone()]);
                if id_of(&u, &order[next]) == Some(u.focus) {
                    let mut u = u;
                    for _ in 0..6 {
                        u = step(&mut shell, Vec::new()).0;
                    }
                    let b = find(&u, Role::Button, Some(&order[next])).unwrap();
                    let bar = bars(&u).0.expect("the bar");
                    if b.y0 < bar.y0 - 0.5 || b.y1 > bar.y1 + 0.5 {
                        wrong.push(format!("{at}: Tab to {} left it at {b:?}", order[next]));
                    }
                    next += 1;
                    if next == order.len() {
                        break;
                    }
                } else if order[next..]
                    .iter()
                    .skip(1)
                    .any(|n| id_of(&u, n) == Some(u.focus))
                {
                    wrong.push(format!("{at}: Tab out of order"));
                    break;
                }
            }
            if next < order.len() {
                wrong.push(format!("{at}: Tab did not reach {}", order[next]));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// "Match system" follows the system's contrast setting (#190, #246).
#[test]
fn match_system_follows_system_contrast() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut shell = shell();
    shell.os_high_contrast = true;
    // Off Windows the appearance picks the variant (#246); on Windows
    // the high-contrast scheme does.
    if !cfg!(windows) {
        frame(&ctx, &mut shell, Some(egui::Theme::Dark));
        assert_eq!(shell.system_high_contrast(&ctx), Some(egui::Theme::Dark));
        frame(&ctx, &mut shell, Some(egui::Theme::Light));
        assert_eq!(shell.system_high_contrast(&ctx), Some(egui::Theme::Light));
    }
    shell.settings.theme = ThemeChoice::Light;
    frame(&ctx, &mut shell, Some(egui::Theme::Dark));
    assert_eq!(
        shell.system_high_contrast(&ctx),
        None,
        "an explicit choice wins"
    );
}

/// #966: a user theme that is hard to read has one line under the picker,
/// also as the picker's description; a readable one has none.
#[test]
fn a_faint_user_theme_has_a_contrast_line() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("themes")).unwrap();
    let put = |name: &str, text: &str| {
        let body = format!("name = {name}\ncanvas = #101010\ntext = {text}\n");
        std::fs::write(d.path().join(format!("themes/{name}.theme")), body).unwrap();
    };
    put("faint", "#555555");
    put("clear", "#EEEEEE");
    let labels = |chosen: &str| {
        let mut s = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings {
                color_theme: Some(chosen.to_owned()),
                ..Settings::default()
            },
            Some(d.path().to_path_buf()),
        );
        s.reload_themes();
        s.settings_open = true;
        s.settings_tab = SettingsTab::Appearance;
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.enable_accesskit();
        let mut nodes = Vec::new();
        for _ in 0..3 {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let ctx = ui.ctx().clone();
                s.settings_window(&ctx);
            });
            out.textures_delta.clear();
            nodes = out.platform_output.accesskit_update.unwrap().nodes;
        }
        let picker = s.t("settings-theme", &[]);
        let described = nodes
            .iter()
            .find(|(_, n)| {
                n.label() == Some(&picker) && n.role() == egui::accesskit::Role::ComboBox
            })
            .and_then(|(_, n)| n.description().map(str::to_owned));
        let shown = nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::accesskit::Role::Label)
            .filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned))
            .find(|t| t.starts_with("Low contrast"));
        (shown, described)
    };
    let (shown, described) = labels("user:faint");
    let plain: String = shown
        .clone()
        .unwrap()
        .chars()
        .filter(|c| !matches!(c, '\u{2068}' | '\u{2069}'))
        .collect();
    assert_eq!(
        plain,
        "Low contrast: “text” on “canvas” is 2.5:1. At least 4.5:1 is recommended."
    );
    assert_eq!(described, shown);
    assert_eq!(labels("user:clear"), (None, None));
    assert_eq!(labels("nord"), (None, None));
}
