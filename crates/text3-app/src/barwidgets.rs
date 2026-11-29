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
    r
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
