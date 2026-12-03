//! Small controls shared by the find bar and the folder search panel
//! (#189): glyph toggles and buttons that screen readers announce by a
//! localized name, field names, and a debounced announcement of results.

use eframe::egui::{self, KeyboardShortcut, Response, Role, Ui, WidgetInfo};

/// A glyph toggle ("Aa", "W", ".*"): announced as a toggle button named
/// `name` that is pressed or not, with `name` as its tooltip.
pub fn toggle(ui: &mut Ui, on: &mut bool, glyph: &str, name: &str) -> Response {
    let r = ui
        .add(egui::Button::selectable(
            *on,
            egui::RichText::new(glyph).monospace(),
        ))
        .on_hover_text(name);
    if r.clicked() {
        *on = !*on;
    }
    let state = *on;
    r.widget_info(|| WidgetInfo::selected(Role::Button, true, state, name));
    // Tool-bar glyphs fill their 30 px row: the ring goes inside (#438).
    crate::theme::focus_ring_at(ui.ctx(), r.id, crate::theme::RingAt::Inside);
    r
}

/// A check box whose label may wrap (#438): the box sits on the first
/// line, as on macOS and Windows, and wrapped lines start at the label's
/// left edge. Otherwise egui's check box: its look, the whole label as the
/// click target, and one `CheckBox` node named by the label.
pub fn check_box(ui: &mut Ui, checked: &mut bool, text: impl Into<egui::WidgetText>) -> Response {
    let text: egui::WidgetText = text.into();
    let name = text.text().to_owned();
    let sp = ui.spacing();
    let (icon, gap, row) = (sp.icon_width, sp.icon_spacing, sp.interact_size.y);
    let galley = text.into_galley(
        ui,
        None,
        (ui.available_width() - icon - gap).max(0.0),
        egui::TextStyle::Body,
    );
    // The box and the first line centred in one row, as tall as the
    // larger of the two.
    let first = galley.rows.first().map_or(row, |r| r.height());
    let row = row.max(first);
    let text_top = (row - first) / 2.0;
    let size = egui::vec2(
        icon + gap + galley.size().x,
        row.max(text_top + galley.size().y),
    );
    let (rect, mut r) = ui.allocate_exact_size(size, egui::Sense::click());
    if r.clicked() {
        *checked = !*checked;
        r.mark_changed();
    }
    let on = *checked;
    r.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, &name));
    if ui.is_rect_visible(rect) {
        let v = ui.style().interact(&r);
        let center = egui::pos2(rect.left() + icon / 2.0, rect.top() + row / 2.0);
        let painter = ui.painter();
        paint_check_box(painter, center, icon, on, v, ui.spacing());
        let at = egui::pos2(rect.left() + icon + gap, rect.top() + text_top);
        painter.galley(at, galley, v.text_color());
    }
    r
}

/// Paint a check box `side` wide at `center`, checked or not, in the
/// colours of `v`: the one box drawing of the app (#453), used by
/// [`check_box`] and by the Markdown preview's task items. A box larger
/// than `icon_width` scales its check mark and corners with it, and its
/// lines too from 1.25 × `icon_width`, in whole physical pixels so their
/// edges stay sharp and never thinner (#460). Below that (the settings
/// check box, a slightly larger preview box) the lines are the theme's.
pub fn paint_check_box(
    painter: &egui::Painter,
    center: egui::Pos2,
    side: f32,
    on: bool,
    v: &egui::style::WidgetVisuals,
    sp: &egui::style::Spacing,
) {
    let icon = sp.icon_width;
    let k = side / icon;
    let boxed = egui::Rect::from_center_size(center, egui::Vec2::splat(side));
    let scale = |r: u8| (f32::from(r) * k).round() as u8;
    let radius = v.corner_radius.at_most((0.3 * icon).round() as u8);
    let radius = egui::CornerRadius {
        nw: scale(radius.nw),
        ne: scale(radius.ne),
        sw: scale(radius.sw),
        se: scale(radius.se),
    };
    let ppp = painter.pixels_per_point();
    let thick = |s: egui::Stroke| egui::Stroke::new(scaled_width(s.width, k, ppp), s.color);
    painter.rect(
        boxed,
        radius,
        v.bg_fill,
        thick(v.bg_stroke),
        egui::StrokeKind::Inside,
    );
    if on {
        let s = egui::Rect::from_center_size(
            boxed.center(),
            egui::Vec2::splat(sp.icon_width_inner * k),
        );
        painter.line(
            vec![
                egui::pos2(s.left(), s.center().y),
                egui::pos2(s.center().x, s.bottom()),
                egui::pos2(s.right(), s.top()),
            ],
            thick(v.fg_stroke),
        );
    }
}

/// A box this many times the default size or larger scales its lines
/// (#460); a smaller one keeps the theme's (the settings check box's).
const SCALE_LINES_FROM: f32 = 1.25;

/// A line `width` wide in a box `k` times the default size: as is below
/// [`SCALE_LINES_FROM`], else scaled in whole physical pixels (#460),
/// never thinner.
fn scaled_width(width: f32, k: f32, pixels_per_point: f32) -> f32 {
    if k < SCALE_LINES_FROM || width <= 0.0 {
        return width;
    }
    let px = (width * k * pixels_per_point)
        .round()
        .max((width * pixels_per_point).ceil());
    px / pixels_per_point
}

/// A glyph button ("↑", "↓", "×") announced as `name`. The tooltip adds the
/// shortcut in the platform's notation, which screen readers also get.
pub fn glyph_button(
    ui: &mut Ui,
    glyph: &str,
    name: &str,
    shortcut: Option<KeyboardShortcut>,
) -> Response {
    let keys = shortcut.map(|s| ui.ctx().format_shortcut(&s));
    let tip = match &keys {
        Some(k) => format!("{name} ({k})"),
        None => name.to_owned(),
    };
    let r = ui.button(glyph).on_hover_text(tip);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    crate::theme::focus_ring_at(ui.ctx(), r.id, crate::theme::RingAt::Inside);
    if let Some(k) = keys {
        ui.ctx()
            .accesskit_node_builder(r.id, |n| n.set_keyboard_shortcut(k));
    }
    r
}

/// One tool bar (#193): the find bar, folder search and outline headers,
/// and the log, comparison and CSV bars. Surface fill, 8 × 3 px margins
/// (a row with a 24 px target is 30 px, as tall as a tab), the full width, rows `item_spacing.y` apart with items centred, and a
/// 1 px border line under the last row.
pub fn toolbar<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = crate::theme::palette(ui.ctx());
    let r = egui::Frame::NONE
        .fill(p.surface)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        });
    let rect = r.response.rect;
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        egui::Stroke::new(1.0, p.border),
    );
    r
}

/// The width of a bar's text field: 40 % of the bar, 160 to 420 px, so
/// Find and Replace line up (#193).
pub fn field_width(ui: &Ui) -> f32 {
    (ui.available_width() * 0.4).clamp(160.0, 420.0)
}

/// A bar's × (#193): a 24 × 24 frameless target with a hover fill, named
/// `name` for screen readers and in its tooltip (with `shortcut`).
pub fn close_button(ui: &mut Ui, name: &str, shortcut: Option<KeyboardShortcut>) -> Response {
    let p = crate::theme::palette(ui.ctx());
    let keys = shortcut.map(|s| ui.ctx().format_shortcut(&s));
    let tip = match &keys {
        Some(k) => format!("{name} ({k})"),
        None => name.to_owned(),
    };
    let r = ui
        .add(
            egui::Button::new(egui::RichText::new("×").color(p.muted))
                .frame(false)
                .min_size(egui::vec2(24.0, 24.0)),
        )
        .on_hover_text(tip);
    if r.hovered() {
        ui.painter()
            .rect_filled(r.rect.shrink(2.0), 4.0, p.border.gamma_multiply(0.6));
        ui.painter().text(
            r.rect.center(),
            egui::Align2::CENTER_CENTER,
            "×",
            egui::TextStyle::Button.resolve(ui.style()),
            p.text,
        );
    }
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    crate::theme::focus_ring_at(ui.ctx(), r.id, crate::theme::RingAt::Inside);
    if let Some(k) = keys {
        ui.ctx()
            .accesskit_node_builder(r.id, |n| n.set_keyboard_shortcut(k));
    }
    r
}

/// Give a text field a name of its own, so it is announced even when its
/// placeholder is hidden by typed text.
pub fn name_field(ui: &Ui, field: &Response, name: &str) {
    ui.ctx()
        .accesskit_node_builder(field.id, |n| n.set_label(name.to_owned()));
}

/// How long a result must stay unchanged before it is read out while the
/// user is typing.
pub const SETTLE: f64 = 0.45;

/// Reads out a status line ("3 of 12", "No results") without announcing
/// every keystroke: a change is spoken once it has stayed the same for
/// [`SETTLE`] seconds, or at once after [`Announcer::now`] (moving between
/// matches). Empty text is never spoken.
#[derive(Default)]
pub struct Announcer {
    latest: String,
    changed_at: f64,
    spoken: String,
    /// Set by [`Announcer::now`]; the change that follows within a second
    /// is spoken at once (the new match number arrives a frame later).
    immediate: Option<f64>,
}

impl Announcer {
    /// The next change comes from navigation: speak it without waiting.
    pub fn now(&mut self) {
        self.immediate = Some(f64::NAN);
    }

    /// What screen readers were last given.
    #[cfg(test)]
    pub fn spoken(&self) -> &str {
        &self.spoken
    }

    /// Feed the current status and emit the live region.
    pub fn show(&mut self, ui: &mut Ui, id: egui::Id, text: &str) {
        let time = ui.input(|i| i.time);
        match self.immediate {
            Some(t) if t.is_nan() => self.immediate = Some(time),
            Some(t) if time - t > 1.0 => self.immediate = None,
            _ => {}
        }
        if text != self.latest {
            self.latest = text.to_owned();
            self.changed_at = time;
        }
        if !self.latest.is_empty() && self.latest != self.spoken {
            if self.immediate.take().is_some() || time - self.changed_at >= SETTLE {
                self.spoken = self.latest.clone();
            } else {
                let wait = SETTLE - (time - self.changed_at);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(wait.max(0.0)));
            }
        }
        let rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(1.0, 1.0));
        ui.interact(rect, id, egui::Sense::hover());
        let spoken = self.spoken.clone();
        ui.ctx().accesskit_node_builder(id, |n| {
            n.set_role(Role::Status);
            n.set_label(spoken);
            n.set_live(egui::accesskit::Live::Polite);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, time: f64, a: &mut Announcer, text: &str) {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            a.show(ui, egui::Id::unique("status"), text);
        });
        out.textures_delta.clear();
    }

    #[test]
    fn typing_fast_is_read_out_once() {
        let ctx = egui::Context::default();
        let mut a = Announcer::default();
        // One keystroke every 100 ms, each changing the count.
        for (i, text) in ["9 results", "5 results", "2 results", "1 result"]
            .iter()
            .enumerate()
        {
            frame(&ctx, i as f64 * 0.1, &mut a, text);
        }
        assert!(a.spoken().is_empty(), "nothing read out while typing");
        frame(&ctx, 0.3 + SETTLE + 0.01, &mut a, "1 result");
        assert_eq!(a.spoken(), "1 result");
    }

    #[test]
    fn navigation_is_read_out_at_once_and_empty_text_never() {
        let ctx = egui::Context::default();
        let mut a = Announcer::default();
        frame(&ctx, 0.0, &mut a, "");
        frame(&ctx, 5.0, &mut a, "");
        assert_eq!(a.spoken(), "");
        frame(&ctx, 6.0, &mut a, "1 of 3");
        frame(&ctx, 7.0, &mut a, "1 of 3");
        assert_eq!(a.spoken(), "1 of 3");
        // Enter: the frame that handles it still shows the old number.
        a.now();
        frame(&ctx, 7.1, &mut a, "1 of 3");
        frame(&ctx, 7.12, &mut a, "2 of 3");
        assert_eq!(a.spoken(), "2 of 3");
        // Typing afterwards waits again.
        frame(&ctx, 9.0, &mut a, "4 results");
        assert_eq!(a.spoken(), "2 of 3");
    }
}

#[cfg(test)]
mod toolbar_tests {
    use super::*;

    /// One tool bar row is as tall as the tab strip (30 px, #193, #195).
    #[test]
    fn a_toolbar_row_is_as_tall_as_a_tab() {
        let ctx = egui::Context::default();
        let mut height = 0.0;
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let r = toolbar(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut String::new());
                    close_button(ui, "Close", None);
                });
            });
            height = r.response.rect.height();
        });
        out.textures_delta.clear();
        assert_eq!(height, 30.0);
    }
}

#[cfg(test)]
mod check_box_tests {
    use super::*;

    /// #438: a wrapped label keeps the box on its first line, its other
    /// lines at the label's left edge, and one check box node named by the
    /// whole label; a single line looks as egui's check box does.
    #[test]
    fn a_wrapped_label_keeps_the_box_on_the_first_line() {
        let label = "Muista tallentamattomat muutokset, kun Text³ suljetaan";
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut on = true;
        let (mut wide, mut narrow) = (None, None);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                wide = Some(check_box(ui, &mut on, label).rect);
                ui.allocate_ui(egui::vec2(160.0, 200.0), |ui| {
                    narrow = Some(check_box(ui, &mut on, label));
                });
            });
        });
        out.textures_delta.clear();
        let (wide, narrow) = (wide.unwrap(), narrow.unwrap());
        let sp = egui::Style::default().spacing;
        let row = sp.interact_size.y;
        assert_eq!(wide.height(), row, "one line: one row");
        assert!(narrow.rect.height() > 2.0 * row, "wraps: {:?}", narrow.rect);
        assert!(narrow.rect.width() <= 160.0);

        let mut boxes = Vec::new();
        let mut texts = Vec::new();
        for s in &out.shapes {
            match &s.shape {
                egui::Shape::Rect(r) if r.rect.width() == sp.icon_width => boxes.push(r.rect),
                egui::Shape::Text(t) => texts.push((t.pos, t.galley.rows.len())),
                _ => {}
            }
        }
        let n = narrow.rect;
        let b = boxes.iter().find(|b| n.contains_rect(**b)).unwrap();
        assert_eq!(b.center().y, n.top() + row / 2.0, "box on the first line");
        let (pos, rows) = texts.iter().find(|(p, _)| n.contains(*p)).unwrap();
        assert!(*rows >= 3);
        assert_eq!(pos.x, n.left() + sp.icon_width + sp.icon_spacing);

        let update = out.platform_output.accesskit_update.unwrap();
        let (_, node) = update
            .nodes
            .iter()
            .find(|(id, _)| *id == narrow.id.accesskit_id())
            .unwrap();
        assert_eq!(node.role(), Role::CheckBox);
        assert_eq!(node.label(), Some(label));
        assert_eq!(node.toggled(), Some(egui::accesskit::Toggled::True));
    }

    /// #460: a box 1.25× the default size or larger draws its edge and
    /// check mark in whole physical pixels, never thinner than the theme's
    /// lines; at the default size (the settings box) and just above it the
    /// theme's widths are kept exactly, at every display scale.
    #[test]
    fn scaled_box_lines_are_whole_physical_pixels() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, egui::Theme::Light, &crate::theme::LIGHT);
        let style = ctx.style_of(egui::Theme::Light);
        let (theme, sp) = (style.visuals.widgets.inactive, style.spacing.clone());
        assert!(theme.bg_stroke.width > 0.0 && theme.fg_stroke.width > 0.0);
        for ppp in [1.0, 1.25, 1.5, 2.0] {
            let ctx = egui::Context::default();
            ctx.set_pixels_per_point(ppp);
            let slightly = sp.icon_width + 1.0;
            assert!(slightly / sp.icon_width < SCALE_LINES_FROM);
            for side in [sp.icon_width, slightly, sp.icon_width * 24.0 / 15.0, 30.0] {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    paint_check_box(
                        ui.painter(),
                        egui::pos2(40.0, 40.0),
                        side,
                        true,
                        &theme,
                        &sp,
                    );
                });
                out.textures_delta.clear();
                assert_eq!(out.pixels_per_point, ppp);
                let mut lines = Vec::new();
                for s in &out.shapes {
                    match &s.shape {
                        egui::Shape::Rect(r) => lines.push((r.stroke.width, theme.bg_stroke)),
                        egui::Shape::Path(p) => {
                            let egui::epaint::PathStroke { width, .. } = p.stroke;
                            lines.push((width, theme.fg_stroke));
                        }
                        _ => {}
                    }
                }
                assert_eq!(lines.len(), 2, "{side} at {ppp}");
                for (width, base) in lines {
                    if side <= slightly {
                        assert_eq!(width, base.width, "{side} at {ppp}: the theme's");
                    } else {
                        let px = width * ppp;
                        assert!((px - px.round()).abs() < 1e-4, "{side} at {ppp}: {px} px");
                        assert!(width >= base.width, "{side} at {ppp}: {width}");
                    }
                }
            }
        }
        assert_eq!(scaled_width(0.0, 2.0, 1.5), 0.0, "no line stays none");
        assert_eq!(scaled_width(1.0, 1.0, 1.5), 1.0);
        assert_eq!(scaled_width(1.0, 1.6, 1.0), 2.0);
        assert_eq!(scaled_width(1.0, 1.1, 1.25), 1.0, "a little larger: as is");
        assert_eq!(scaled_width(1.0, 1.3, 1.25), 1.6, "2 px at 1.25×");
        assert_eq!(scaled_width(1.4, 1.25, 1.5), 2.0, "3 px, never thinner");
    }
}
