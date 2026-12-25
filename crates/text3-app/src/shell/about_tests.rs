use super::*;

fn frame(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<egui::Event>,
) -> Option<egui::accesskit::TreeUpdate> {
    *time += 0.05;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1000.0, 700.0),
        )),
        time: Some(*time),
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        shell.about_window(&ctx);
    });
    out.textures_delta.clear();
    out.platform_output.accesskit_update
}

/// Both About links are links a screen reader can name and activate,
/// and each asks before leaving the app with its own address (#226).
#[test]
fn about_links_to_source_and_privacy_policy() {
    let mut links = vec![
        (
            "Source code and issues on GitHub",
            "https://github.com/Zanttux/text3",
        ),
        ("Privacy policy", PRIVACY_POLICY_URL),
        ("Star Text³ on GitHub", "https://github.com/Zanttux/text3"),
    ];
    // Store builds leave the sponsor link out (App Review 3.1.1/3.2.1).
    if !text3_app::STORE {
        links.push((
            "Sponsor Text³ on GitHub",
            "https://github.com/sponsors/Zanttux",
        ));
    }
    for (label, url) in links {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.about_open = true;
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut time = 0.0;
        frame(&mut shell, &ctx, &mut time, Vec::new());
        let update = frame(&mut shell, &ctx, &mut time, Vec::new()).unwrap();
        let target_node = update
            .nodes
            .into_iter()
            .find_map(|(id, n)| {
                (n.role() == egui::accesskit::Role::Link && n.label() == Some(label)).then_some(id)
            })
            .unwrap_or_else(|| panic!("no link {label:?}"));
        frame(
            &mut shell,
            &ctx,
            &mut time,
            vec![egui::Event::AccessKitActionRequest(
                egui::accesskit::ActionRequest {
                    action: egui::accesskit::Action::Click,
                    target_tree: egui::accesskit::TreeId::ROOT,
                    target_node,
                    data: None,
                },
            )],
        );
        match &shell.dialog {
            Some(Dialog::OpenLink(u)) => assert_eq!(u, url),
            other => panic!("{label:?}: expected the link confirmation, got {other:?}"),
        }
    }
}

/// About shows the light wordmark in dark themes and the ink one in
/// light themes, each transparent (no white plate, #725).
#[test]
fn about_lockup_follows_the_theme() {
    // Mean brightness of the opaque wordmark pixels (right of the icon).
    let wordmark = |dark: bool| {
        let img = image::load_from_memory(about_lockup_png(dark))
            .unwrap()
            .into_rgba8();
        assert_eq!(img.get_pixel(0, 0)[3], 0, "transparent corner");
        let (mut sum, mut n) = (0u64, 0u64);
        for (x, _, p) in img.enumerate_pixels() {
            if x > img.width() / 2 && p[3] == 255 && p[0].abs_diff(p[2]) < 8 {
                sum += u64::from(p[0]);
                n += 1;
            }
        }
        sum / n.max(1)
    };
    assert!(wordmark(true) > 200, "light wordmark on dark");
    assert!(wordmark(false) < 60, "ink wordmark on light");
    for dark in [false, true] {
        let mut shell = Shell::new(
            Workspace::new(None),
            Localizer::new(&["en-US"]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        );
        shell.about_open = true;
        let ctx = egui::Context::default();
        ctx.set_visuals(if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let mut time = 0.0;
        frame(&mut shell, &ctx, &mut time, Vec::new());
        assert!(shell.about_logo[usize::from(dark)].is_some(), "{dark}");
        assert!(shell.about_logo[usize::from(!dark)].is_none(), "{dark}");
    }
}
