use super::*;

fn shell(settings: Settings) -> Shell {
    Shell::new(
        Workspace::new(None),
        Localizer::new(&["en-US"]).unwrap(),
        Vec::new(),
        0,
        None,
        settings,
        None,
    )
}

fn labels(
    shell: &mut Shell,
    ctx: &egui::Context,
    time: &mut f64,
) -> Vec<(egui::accesskit::Role, String)> {
    let mut last = None;
    for _ in 0..2 {
        *time += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 700.0),
            )),
            time: Some(*time),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            shell.support_window(&ctx);
        });
        out.textures_delta.clear();
        last = out.platform_output.accesskit_update;
    }
    last.unwrap()
        .nodes
        .into_iter()
        .filter_map(|(_, n)| Some((n.role(), n.label().or_else(|| n.value())?.to_owned())))
        .collect()
}

/// The note offers the sponsor button only in direct builds (App Review
/// 3.1.1/3.2.1); every build keeps the star link and Done.
#[test]
fn note_has_sponsor_only_outside_stores() {
    let mut s = shell(Settings::default());
    s.support_open = true;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut time = 0.0;
    let nodes = labels(&mut s, &ctx, &mut time);
    let has = |name: &str| nodes.iter().any(|(_, l)| l == name);
    assert!(has("Support Text³"));
    assert!(has("Star on GitHub"));
    assert!(has("Done"));
    assert!(has("Don’t show this again"));
    assert_eq!(has("Sponsor on GitHub"), !text3_app::STORE);
    let body = if text3_app::STORE {
        "Text³ is free and works offline, with no ads or tracking."
    } else {
        "Text³ is free, works offline and has no ads or tracking. Sponsoring is how its development is funded."
    };
    assert!(has(body));
}

/// Closing the note saves the check box; the setting is the inverse of
/// the Settings check box.
#[test]
fn closing_saves_the_check_box() {
    let mut s = shell(Settings::default());
    s.support_open = true;
    s.support_off = true;
    s.support_answered();
    assert!(!s.support_open);
    assert!(s.settings.support_note_off);
    // Turned back on in Settings while the note was open: the note's
    // unticked box does not overwrite it.
    s.settings.support_note_off = false;
    s.support_open = true;
    s.support_off = false;
    s.support_answered();
    assert!(!s.settings.support_note_off);
}

/// Another floating window open: the note waits for the next launch and
/// the version is not recorded as seen.
#[test]
fn note_waits_while_another_window_is_open() {
    let settings = Settings {
        support_note_seen_version: Some("0.0.1".into()),
        ..Settings::default()
    };
    let mut s = shell(settings);
    s.about_open = true;
    s.offer_support_note();
    assert!(!s.support_open);
    assert_eq!(
        s.settings.support_note_seen_version.as_deref(),
        Some("0.0.1")
    );
    s.about_open = false;
    s.offer_support_note();
    assert!(s.support_open);
    assert_eq!(
        s.settings.support_note_seen_version.as_deref(),
        Some(env!("CARGO_PKG_VERSION"))
    );
}

/// A first install records the version and shows nothing.
#[test]
fn first_install_never_shows() {
    let mut s = shell(Settings::default());
    s.offer_support_note();
    assert!(!s.support_open);
    assert_eq!(
        s.settings.support_note_seen_version.as_deref(),
        Some(env!("CARGO_PKG_VERSION"))
    );
}
