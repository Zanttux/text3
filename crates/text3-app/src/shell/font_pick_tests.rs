use super::*;

#[test]
fn matching_ignores_case_and_spaces() {
    assert!(font_matches("JetBrains Mono", "jetbrainsmono"));
    assert!(font_matches("JetBrains Mono", "Brains m"));
    assert!(!font_matches("Fira Code", "mono"));
    assert!(font_matches("Anything", ""));
}

/// Open the list, type "fira", press Return: Fira Code is chosen, and
/// the filter field is named with the match count (#198).
#[test]
fn type_and_return_picks_the_first_match() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let list = text3_app::fonts::FontList {
        recommended: vec!["JetBrains Mono".into(), "Fira Code".into()],
        others: vec!["Menlo".into()],
    };
    let mut chosen: Option<String> = None;
    let mut pick = PickState::default();
    let count = |n: usize| format!("{n} fonts");
    let labels = FontPickLabels {
        name: "Font".into(),
        default: "Built-in monospace".into(),
        filter: "Filter fonts".into(),
        none: "No matching fonts".into(),
        count: &count,
    };
    let mut rect = egui::Rect::NOTHING;
    let mut last = None;
    let step = |events: Vec<egui::Event>,
                chosen: &mut Option<String>,
                pick: &mut PickState,
                rect: &mut egui::Rect| {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            *rect = font_picker(
                ui,
                "Built-in monospace".into(),
                &list,
                chosen,
                pick,
                &labels,
            )
            .rect;
        });
        out.textures_delta.clear();
        out.platform_output.accesskit_update
    };
    step(Vec::new(), &mut chosen, &mut pick, &mut rect);
    let at = rect.center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    step(
        vec![egui::Event::PointerMoved(at)],
        &mut chosen,
        &mut pick,
        &mut rect,
    );
    step(vec![button(true)], &mut chosen, &mut pick, &mut rect);
    step(vec![button(false)], &mut chosen, &mut pick, &mut rect);
    step(Vec::new(), &mut chosen, &mut pick, &mut rect);
    assert!(pick.open, "the list is open");
    step(
        vec![egui::Event::Text("fira".into())],
        &mut chosen,
        &mut pick,
        &mut rect,
    );
    for _ in 0..2 {
        last = step(Vec::new(), &mut chosen, &mut pick, &mut rect);
    }
    let update = last.expect("accesskit");
    let field = update
        .nodes
        .iter()
        .find(|(_, n)| n.label() == Some("Filter fonts"))
        .map(|(_, n)| n)
        .expect("the named filter field");
    assert_eq!(field.description(), Some("1 fonts"));
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    step(vec![enter], &mut chosen, &mut pick, &mut rect);
    assert_eq!(chosen.as_deref(), Some("Fira Code"));
}
