//! Grouped pickers for the font and theme settings (part of #772).

use super::*;

/// A grouped picker's filter and highlighted row (#198, #362).
#[derive(Debug, Default)]
pub(super) struct PickState {
    pub(super) query: String,
    pub(super) highlight: usize,
    /// The list was open last frame (a new opening resets the filter).
    pub(super) open: bool,
}

pub(super) struct FontPickLabels<'a> {
    /// The drop-down's accessible name ("Font").
    pub(super) name: String,
    pub(super) default: String,
    pub(super) filter: String,
    pub(super) none: String,
    pub(super) count: &'a dyn Fn(usize) -> String,
}

/// Whether `name` matches `query`: case and spaces ignored, so
/// "jetbrainsmono" finds "JetBrains Mono".
pub(super) fn font_matches(name: &str, query: &str) -> bool {
    let norm = |t: &str| -> String {
        t.chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect()
    };
    norm(name).contains(&norm(query))
}

/// What the Theme picker chooses (#190, #362): a Text³ theme, or a
/// colour theme that overrides it.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ThemePick {
    Builtin(ThemeChoice),
    Color(String),
}

/// The Theme picker's rows: the Text³ themes, the bundled themes in
/// THEMES.md order, then the user's own, each group after a separator.
pub(super) fn theme_rows(
    themes: &[crate::themes::ThemeEntry],
    l: &dyn Fn(&str) -> String,
) -> Vec<PickRow<ThemePick>> {
    let builtin: [(ThemeChoice, &str, Option<&'static theme::Palette>); 5] = [
        (ThemeChoice::System, "settings-theme-system", None),
        (
            ThemeChoice::Light,
            "settings-theme-light",
            Some(&theme::LIGHT),
        ),
        (ThemeChoice::Dark, "settings-theme-dark", Some(&theme::DARK)),
        (
            ThemeChoice::HighContrastLight,
            "settings-theme-high-contrast-light",
            Some(&theme::LIGHT_HIGH_CONTRAST),
        ),
        (
            ThemeChoice::HighContrast,
            "settings-theme-high-contrast",
            Some(&theme::HIGH_CONTRAST),
        ),
    ];
    let mut rows: Vec<PickRow<ThemePick>> = builtin
        .into_iter()
        .map(|(v, id, swatch)| PickRow {
            value: ThemePick::Builtin(v),
            label: l(id),
            group: 0,
            swatch,
        })
        .collect();
    rows.extend(themes.iter().map(|t| PickRow {
        value: ThemePick::Color(t.id.clone()),
        label: t.name.clone(),
        group: if t.id.starts_with("user:") { 2 } else { 1 },
        swatch: Some(t.palette),
    }));
    rows
}

/// Settings › Appearance's one preview (#362): a line of code in the
/// chosen font and size, in the chosen theme's colours (Settings apply
/// the theme live), cut at the frame's width so a large size does not
/// widen the page. Not a Tab stop.
pub(super) fn font_preview(ui: &mut egui::Ui, size: f32) {
    let p = theme::palette(ui.ctx());
    let font = egui::FontId::monospace(size);
    let x = &p.syntax;
    let mut job = egui::text::LayoutJob::default();
    for (t, c) in [
        ("fn", x.keyword),
        (" ", p.text),
        ("main", x.function),
        ("() { ", p.text),
        ("let", x.keyword),
        (" 0O = ", p.text),
        ("1", x.number),
        ("lI; } ", p.text),
        ("// äö → ≠", x.comment),
    ] {
        job.append(t, 0.0, egui::TextFormat::simple(font.clone(), c));
    }
    egui::Frame::new()
        .fill(p.canvas)
        .stroke(egui::Stroke::new(
            if p.high_contrast { 2.0 } else { 1.0 },
            p.control,
        ))
        .inner_margin(8)
        .corner_radius(ui.visuals().widgets.inactive.corner_radius)
        .show(ui, |ui| {
            let w = ui.available_width();
            ui.set_width(w);
            job.wrap = egui::text::TextWrapping::truncate_at_width(w);
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
            ui.painter().galley(rect.min, galley, p.text);
        });
}

/// One row of a [`grouped_picker`].
pub(super) struct PickRow<V> {
    pub(super) value: V,
    pub(super) label: String,
    /// Rows of one group follow each other; a separator divides groups.
    pub(super) group: u8,
    /// A colour sample drawn right of the name (themes).
    pub(super) swatch: Option<&'static theme::Palette>,
}

/// A theme's colours as a 54×16 sample: its canvas with text, keyword,
/// string and function dots, edged in the current `control` colour so a
/// light sample shows on a light list. Decorative: no AccessKit node.
pub(super) fn theme_swatch(ui: &egui::Ui, rect: egui::Rect, p: &theme::Palette) {
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, p.canvas);
    painter.rect_stroke(
        rect,
        3.0,
        egui::Stroke::new(1.0, theme::palette(ui.ctx()).control),
        egui::StrokeKind::Inside,
    );
    for (i, c) in [p.text, p.syntax.keyword, p.syntax.string, p.syntax.function]
        .into_iter()
        .enumerate()
    {
        let x = rect.left() + 6.0 + i as f32 * 12.0;
        painter.circle_filled(egui::pos2(x, rect.center().y), 4.0, c);
    }
}

/// Settings › Appearance › Font (#198, #362): the font rows (Default,
/// recommended, others) in a [`grouped_picker`] with a filter field.
pub(super) fn font_picker(
    ui: &mut egui::Ui,
    current: String,
    list: &text3_app::fonts::FontList,
    chosen: &mut Option<String>,
    pick: &mut PickState,
    labels: &FontPickLabels<'_>,
) -> egui::Response {
    let row = |value: Option<String>, label: String, group| PickRow {
        value,
        label,
        group,
        swatch: None,
    };
    let mut rows = vec![row(None, labels.default.clone(), 0)];
    rows.extend(
        list.recommended
            .iter()
            .map(|f| row(Some(f.clone()), f.clone(), 0)),
    );
    rows.extend(
        list.others
            .iter()
            .map(|f| row(Some(f.clone()), f.clone(), 1)),
    );
    grouped_picker(
        ui,
        "settings-font",
        &labels.name,
        current,
        &rows,
        chosen,
        pick,
        Some(labels),
    )
}

/// A drop-down of grouped rows (#198, #362), optionally starting with a
/// filter field. Typing keeps the matching rows in order; Up/Down move the
/// highlight, Return or a click picks it (so browsing does not apply
/// each row), Escape closes the list only. The drop-down is named `name`.
#[allow(clippy::too_many_arguments)]
pub(super) fn grouped_picker<V: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id_salt: &str,
    name: &str,
    current: String,
    rows: &[PickRow<V>],
    chosen: &mut V,
    pick: &mut PickState,
    filter: Option<&FontPickLabels<'_>>,
) -> egui::Response {
    // While the list is open, Return picks and Space does nothing: taken
    // before the drop-down's button sees them as a click that would close
    // the list (it keeps the focus when there is no filter field).
    let enter = pick.open
        && ui.input_mut(|i| {
            if filter.is_none() {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Space);
            }
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
        });
    // 240 px, or the rest of the row in a narrow main window (#445), where
    // a long name is cut with "…" (its whole name is the value read out);
    // the full width in a grid's sizing pass, which offers only a guess.
    let width = if ui.is_sizing_pass() {
        240.0
    } else {
        ui.available_width().clamp(120.0, 240.0)
    };
    let hint = current.clone();
    let r = egui::ComboBox::from_id_salt(id_salt)
        .selected_text(current)
        .width(width)
        .truncate()
        .height(320.0)
        .show_ui(ui, |ui| {
            let opened = !pick.open;
            if opened {
                pick.query.clear();
                pick.highlight = rows.iter().position(|r| r.value == *chosen).unwrap_or(0);
            }
            // Escape closes the list and goes no further (not Settings).
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                ui.close();
                return;
            }
            let field = filter.map(|labels| {
                let field = ui.add(
                    egui::TextEdit::singleline(&mut pick.query)
                        .hint_text(labels.filter.as_str())
                        .desired_width(f32::INFINITY),
                );
                if opened {
                    field.request_focus();
                }
                field
            });
            let shown: Vec<usize> = (0..rows.len())
                .filter(|&i| font_matches(&rows[i].label, &pick.query))
                .collect();
            if let (Some(field), Some(labels)) = (&field, filter) {
                // Named, with the number of matches as its description.
                let count = (labels.count)(shown.len());
                let name = labels.filter.clone();
                ui.ctx().accesskit_node_builder(field.id, |n| {
                    n.set_label(name);
                    n.set_description(count);
                });
            }
            // The highlight is a position in `shown`.
            let mut at = shown.iter().position(|&i| i == pick.highlight);
            if field.as_ref().is_some_and(egui::Response::changed) || at.is_none() {
                at = (!shown.is_empty()).then_some(0);
            }
            let (down, up) = ui.input_mut(|i| {
                use egui::{Key, Modifiers as M};
                (
                    i.consume_key(M::NONE, Key::ArrowDown),
                    i.consume_key(M::NONE, Key::ArrowUp),
                )
            });
            let mut scroll = opened;
            if let Some(a) = at.as_mut() {
                if down && *a + 1 < shown.len() {
                    *a += 1;
                    scroll = true;
                }
                if up && *a > 0 {
                    *a -= 1;
                    scroll = true;
                }
            }
            if let Some(field) = &field
                && (down || up || enter)
            {
                field.request_focus();
            }
            pick.highlight = at.map_or(usize::MAX, |a| shown[a]);
            if enter && let Some(a) = at {
                *chosen = rows[shown[a]].value.clone();
                ui.close();
                return;
            }
            if shown.is_empty()
                && let Some(labels) = filter
            {
                let p = theme::palette(ui.ctx());
                ui.colored_label(p.muted, &labels.none);
            }
            let mut last_group = None;
            for (k, &i) in shown.iter().enumerate() {
                let row = &rows[i];
                if last_group.is_some_and(|g| g != row.group) {
                    ui.separator();
                }
                last_group = Some(row.group);
                let selected = at == Some(k);
                let r = match row.swatch {
                    None => ui.selectable_label(selected, &row.label),
                    Some(p) => {
                        let swatch = egui::Atom::paint(egui::vec2(54.0, 16.0), move |ui, a| {
                            theme_swatch(ui, a.rect, p);
                        });
                        ui.add(egui::Button::selectable(
                            selected,
                            (row.label.as_str(), egui::Atom::grow(), swatch),
                        ))
                    }
                };
                if scroll && selected {
                    r.scroll_to_me(Some(egui::Align::Center));
                }
                if r.clicked() {
                    *chosen = row.value.clone();
                    ui.close();
                }
            }
        });
    let was_open = pick.open;
    let r = r.response;
    // Already false on the frame a key or click closes the list.
    pick.open = egui::ComboBox::is_open(ui.ctx(), r.id);
    if filter.is_none() && (pick.open || was_open) && r.has_focus() {
        // No filter field to hold the focus: while the list is open, the
        // arrows move the highlight, not the focus to the next control.
        // Closing it gives them back (#391).
        let keys = if pick.open {
            egui::EventFilter {
                vertical_arrows: true,
                escape: true,
                ..Default::default()
            }
        } else {
            egui::EventFilter::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, keys));
    }
    let name = name.to_owned();
    ui.ctx().accesskit_node_builder(r.id, |n| n.set_label(name));
    cut_hint(ui, r, &hint)
}
