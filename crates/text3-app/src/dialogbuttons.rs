//! The button row of a modal dialog (#186): platform order, a default
//! button that has focus and answers Return, Escape for Cancel, and a
//! warning colour for buttons that discard or overwrite.

use eframe::egui::{self, Color32, Key, Modifiers};

use crate::theme::Palette;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The action the dialog is about (Save, Save As, Open).
    Primary,
    /// Discards, overwrites or deletes (Don't Save, Overwrite, Purge).
    Destructive,
    /// Leaves everything as it was; Escape picks it.
    Cancel,
}

/// Left-to-right order of `roles` on this platform. macOS and Linux
/// (Apple HIG, GNOME HIG): the destructive button first, apart, then
/// Cancel and the primary button on the right. Windows: primary,
/// destructive, Cancel on the right. The returned bool marks where a
/// gap separates the first group (macOS and Linux only).
pub fn order(roles: &[Role], windows: bool) -> Vec<(usize, bool)> {
    let rank = |r: Role| match (windows, r) {
        (true, Role::Primary) => 0,
        (true, Role::Destructive) => 1,
        (true, Role::Cancel) => 2,
        (false, Role::Destructive) => 0,
        (false, Role::Cancel) => 1,
        (false, Role::Primary) => 2,
    };
    let mut idx: Vec<usize> = (0..roles.len()).collect();
    idx.sort_by_key(|&i| rank(roles[i]));
    let mut out = Vec::with_capacity(idx.len());
    let mut prev_left = false;
    for (n, &i) in idx.iter().enumerate() {
        let left = !windows && roles[i] == Role::Destructive;
        out.push((i, n > 0 && prev_left && !left));
        prev_left = left;
    }
    out
}

/// What a key press in the dialog picks, before the buttons are drawn.
/// Escape picks `cancel`. Return picks `default`: on macOS always (Space
/// presses the focused button), elsewhere only when no button of the
/// dialog has focus, since then Enter presses the focused one. The key is
/// consumed so it cannot also press a button or reach the editor.
pub fn keys(
    ctx: &egui::Context,
    default: usize,
    cancel: usize,
    buttons: &[egui::Id],
    mac: bool,
) -> Option<usize> {
    // Read before locking the input: the context's locks do not nest.
    let focused = ctx.memory(|m| m.focused());
    let on_button = focused.is_some_and(|f| buttons.contains(&f));
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::Escape) {
            return Some(cancel);
        }
        if (mac || !on_button) && i.consume_key(Modifiers::NONE, Key::Enter) {
            return Some(default);
        }
        None
    })
}

/// Text colour on the default button: the palette's text or surface,
/// whichever is easier to read on the accent.
pub fn on_accent(p: &Palette) -> Color32 {
    if contrast(p.text, p.accent) >= contrast(p.surface, p.accent) {
        p.text
    } else {
        p.surface
    }
}

/// WCAG relative luminance of a colour.
pub fn luminance(c: Color32) -> f32 {
    let ch = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

/// WCAG contrast ratio of two relative luminances.
pub fn contrast_of(x: f32, y: f32) -> f32 {
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// WCAG contrast ratio of two colours.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    contrast_of(luminance(a), luminance(b))
}

/// One button of the row.
pub struct Button {
    pub label: String,
    pub role: Role,
    /// Takes no click, key or focus for now.
    pub disabled: bool,
}

/// The gap that sets the destructive button apart.
const GAP: f32 = 24.0;

/// Whether the buttons do not fit on one line and are stacked (#1102).
fn stacked(ui: &egui::Ui, buttons: &[Button]) -> bool {
    let roles: Vec<Role> = buttons.iter().map(|b| b.role).collect();
    let gaps = order(&roles, cfg!(windows)).iter().filter(|x| x.1).count();
    let space = ui.spacing().item_spacing.x;
    let labels: f32 = buttons
        .iter()
        .map(|b| label_size(ui, b, f32::INFINITY).x + 2.0 * ui.spacing().button_padding.x)
        .sum();
    let between = buttons.len().saturating_sub(1) as f32 * space + gaps as f32 * (GAP + space);
    labels + between > ui.available_width()
}

fn label_size(ui: &egui::Ui, b: &Button, width: f32) -> egui::Vec2 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    ui.painter()
        .layout(b.label.clone(), font, Color32::PLACEHOLDER, width)
        .size()
}

/// How tall [`row`] will be in `ui`.
pub fn height(ui: &egui::Ui, buttons: &[Button]) -> f32 {
    let line = ui.spacing().interact_size.y;
    if !stacked(ui, buttons) {
        return line;
    }
    let pad = ui.spacing().button_padding;
    let width = ui.available_width() - 2.0 * pad.x;
    let all: f32 = buttons
        .iter()
        .map(|b| (label_size(ui, b, width).y + 2.0 * pad.y).max(line))
        .sum();
    all + buttons.len().saturating_sub(1) as f32 * ui.spacing().item_spacing.y
}

/// Draw the row right-aligned and return the index of the pressed button,
/// from a click, Space/Enter on a focused button, or [`keys`]. `default`
/// takes focus the first frame the dialog shows (`first`). Buttons that do
/// not fit on one line are stacked, full width, with the primary action on
/// top and Cancel last.
pub fn row(
    ui: &mut egui::Ui,
    p: &Palette,
    buttons: &[Button],
    default: usize,
    first: bool,
) -> Option<usize> {
    let roles: Vec<Role> = buttons.iter().map(|b| b.role).collect();
    let cancel = roles
        .iter()
        .position(|r| *r == Role::Cancel)
        .unwrap_or(default);
    // Last frame's button ids, for the key check below.
    let keys_of: Vec<egui::Id> = (0..buttons.len())
        .map(|i| egui::Id::unique("text3-dialog-button").with(i))
        .collect();
    let ids: Vec<egui::Id> = keys_of
        .iter()
        .map(|k| ui.ctx().data(|d| d.get_temp::<egui::Id>(*k)).unwrap_or(*k))
        .collect();
    let mut picked = keys(ui.ctx(), default, cancel, &ids, cfg!(target_os = "macos"));
    let mut draw = |ui: &mut egui::Ui, i: usize| {
        let b = &buttons[i];
        let mut text = egui::RichText::new(&b.label);
        let mut button = egui::Button::new(text.clone());
        if i == default {
            text = text.color(on_accent(p));
            button = egui::Button::new(text).fill(p.accent);
        } else if b.role == Role::Destructive {
            button = egui::Button::new(text.color(p.error));
        }
        let r = ui
            .push_id(("text3-dialog-button", i), |ui| {
                ui.add_enabled(!b.disabled, button)
            })
            .inner;
        // The id the next frame's key check looks for.
        ui.ctx().data_mut(|d| d.insert_temp(keys_of[i], r.id));
        if first && i == default {
            r.request_focus();
        }
        if r.clicked() {
            picked = Some(i);
        }
    };
    if stacked(ui, buttons) {
        ui.with_layout(
            egui::Layout::top_down_justified(egui::Align::Center),
            |ui| {
                // Windows' order, primary first, on every platform.
                for (i, _) in order(&roles, true) {
                    draw(ui, i);
                }
            },
        );
        return picked;
    }
    let visual = order(&roles, cfg!(windows));
    // One row tall: a right-to-left layout on its own would take
    // all the height the window could grow to.
    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(
        row,
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            for &(i, gap_before) in visual.iter().rev() {
                draw(ui, i);
                if gap_before {
                    ui.add_space(GAP);
                }
            }
        },
    );
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use Role::*;

    fn visual(roles: &[Role], windows: bool) -> Vec<Role> {
        order(roles, windows)
            .iter()
            .map(|&(i, _)| roles[i])
            .collect()
    }

    #[test]
    fn platform_order() {
        let unsaved = [Primary, Destructive, Cancel];
        assert_eq!(visual(&unsaved, false), [Destructive, Cancel, Primary]);
        assert_eq!(visual(&unsaved, true), [Primary, Destructive, Cancel]);
        // The gap separates "Don't Save" from Cancel · Save on macOS/Linux.
        let gaps: Vec<bool> = order(&unsaved, false).iter().map(|x| x.1).collect();
        assert_eq!(gaps, [false, true, false]);
        assert!(order(&unsaved, true).iter().all(|x| !x.1));
        assert_eq!(visual(&[Destructive, Cancel], false), [Destructive, Cancel]);
        assert_eq!(visual(&[Primary, Cancel], true), [Primary, Cancel]);
    }

    #[test]
    fn readable_default_and_warning_buttons() {
        for (name, p) in [
            ("light", &crate::theme::LIGHT),
            ("dark", &crate::theme::DARK),
            ("high contrast", &crate::theme::HIGH_CONTRAST),
        ] {
            assert!(contrast(on_accent(p), p.accent) >= 4.5, "{name} default");
            let ctx = egui::Context::default();
            let theme = if p.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            };
            crate::theme::apply(&ctx, theme, p);
            let fill = ctx.style_of(theme).visuals.widgets.inactive.weak_bg_fill;
            assert!(
                contrast(p.error, fill) >= 4.5,
                "{name} destructive on {fill:?}"
            );
        }
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;
    use egui::Event;

    /// Return on the focused default button presses it once, not once by
    /// egui and once by [`keys`].
    #[test]
    fn return_presses_once() {
        let ctx = egui::Context::default();
        let buttons = [
            Button {
                label: "Save".into(),
                role: Role::Primary,
                disabled: false,
            },
            Button {
                label: "Cancel".into(),
                role: Role::Cancel,
                disabled: false,
            },
        ];
        let mut picks = Vec::new();
        for (n, events) in [
            Vec::new(),
            Vec::new(),
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            Vec::new(),
        ]
        .into_iter()
        .enumerate()
        {
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                if let Some(i) = row(ui, &crate::theme::LIGHT, &buttons, 0, n == 0) {
                    picks.push(i);
                }
            });
            out.textures_delta.clear();
        }
        assert_eq!(picks, [0]);
    }
}
