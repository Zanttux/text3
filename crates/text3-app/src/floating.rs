//! One floating-window pattern (#192): Settings, About, Default apps and
//! inspectors (a list with actions: Local History, Replace preview), plus
//! the encoding chooser with its preview. A title row with a 24 px ×,
//! 12 px margins, centred when first shown, the theme's subtle shadow, and
//! the keyboard: Escape and Cmd/Ctrl+W close the window that has focus.
//! Choosing one item is a quick-pick (the palette) and decisions are a
//! modal (`dialogs`), never a window (docs/UX.md rule 2).

use eframe::egui::{self, Key, Modifiers};

/// The default size of a kind of window, in one place.
#[derive(Debug, Clone, Copy)]
pub struct Size {
    pub width: f32,
    pub height: Option<f32>,
    pub resizable: bool,
    /// The narrowest a person can drag its body (the frame comes on
    /// top), or what the main window leaves when that is less (#445),
    /// less a margin on both sides.
    pub min_width: Option<f32>,
}

pub const SETTINGS: Size = Size {
    width: 680.0,
    // The Editor page in English fits without scrolling (#1132).
    height: Some(560.0),
    resizable: true,
    // Set from its layout by `Shell::settings_window`.
    min_width: None,
};
pub const INSPECTOR: Size = Size {
    width: 640.0,
    height: None,
    resizable: true,
    min_width: None,
};
pub const ENCODING: Size = Size {
    width: 520.0,
    height: None,
    resizable: false,
    min_width: None,
};
pub const ABOUT: Size = Size {
    width: 380.0,
    height: None,
    resizable: false,
    min_width: None,
};
pub const NOTICE: Size = Size {
    width: 460.0,
    height: None,
    resizable: false,
    min_width: None,
};

/// Where the window was last centred and whether the person has since
/// moved or resized it (then it stays where they put it).
#[derive(Debug, Clone, Copy)]
struct Placement {
    anchor: egui::Pos2,
    moved: bool,
}

/// True when the window's centre is no longer where it was placed.
fn moved_away(anchor: egui::Pos2, centre: egui::Pos2) -> bool {
    (anchor - centre).abs().max_elem() > 1.5
}

fn held_id() -> egui::Id {
    egui::Id::unique("text3-floating-held")
}

/// Whether something over the windows (the palette, a menu) has the keyboard
/// this frame: Escape is then for it. egui takes the focus from the field
/// before anyone sees the key, so the windows cannot tell (#1116).
pub fn hold_keys(ctx: &egui::Context, held: bool) {
    ctx.data_mut(|d| d.insert_temp(held_id(), held));
}

/// What happened to the window this frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct Shown {
    /// Closed with Escape: the caller returns focus to the editor.
    pub closed_by_key: bool,
    /// Keyboard focus is inside the window: Close Tab (Cmd/Ctrl+W) closes
    /// the window instead of a tab (the shell checks this in `dispatch`).
    pub focused: bool,
    /// The widget in the window that has it. `None` with `focused`: a click
    /// in the window took the focus from everything, or it just opened.
    pub at: Option<egui::Id>,
}

/// Show a floating window while `*open`. `close_name` names the ×
/// ("Close"); `keys` is false while the window's own UI wants Escape
/// (recording a shortcut). Returns the body's value and what happened.
#[allow(clippy::too_many_arguments)]
pub fn window<R>(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    size: Size,
    open: &mut bool,
    close_name: &str,
    keys: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (Option<R>, Shown) {
    let mut shown = Shown::default();
    if !*open {
        return (None, shown);
    }
    let mut close = false;
    // Escape closes a drop-down while the body is drawn: ask before.
    let popup = egui::Popup::is_any_open(ctx);
    let center = ctx.content_rect().center();
    let wid = egui::Id::unique(id);
    let place_id = wid.with("placement");
    // Until the person moves or resizes the window it stays centred in the
    // main window, also when that is resized (or restored) after the first
    // frame (#924).
    let mut place: Placement = ctx.data(|d| d.get_temp(place_id)).unwrap_or(Placement {
        anchor: center,
        moved: false,
    });
    let recentre = !place.moved && place.anchor != center;
    place.anchor = if place.moved { place.anchor } else { center };
    let frame = egui::Frame::window(&ctx.global_style()).inner_margin(12);
    let mut w = egui::Window::new(title)
        .id(wid)
        .title_bar(false)
        .collapsible(false)
        .resizable(size.resizable)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(center)
        .default_width(size.width)
        .frame(frame);
    if let Some(h) = size.height {
        w = w.default_height(h);
    }
    if recentre {
        w = w.current_pos(center);
    }
    // egui keeps the window's size within the main window; a minimum
    // larger than that would push it past the edges again (#445). It
    // keeps a margin's width clear of the main window's edges.
    if let Some(m) = size.min_width {
        let outer = m + frame.total_margin().sum().x;
        let room = ctx.content_rect().width() - 2.0 * f32::from(frame.inner_margin.left);
        w = w.min_width(outer.min(room));
    }
    let r = w.show(ctx, |ui| {
        let label = title.to_owned();
        ui.ctx().accesskit_node_builder(ui.unique_id(), |n| {
            n.set_role(egui::accesskit::Role::Window);
            n.set_label(label);
        });
        ui.horizontal(|ui| {
            ui.strong(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let esc = egui::KeyboardShortcut::new(Modifiers::NONE, Key::Escape);
                if crate::barwidgets::close_button(ui, close_name, Some(esc)).clicked() {
                    close = true;
                }
            });
        });
        ui.add_space(4.0);
        add(ui)
    });
    let Some(r) = r else {
        return (None, shown);
    };
    place.moved |= moved_away(place.anchor, r.response.rect.center());
    ctx.data_mut(|d| d.insert_temp(place_id, place));
    let layer = r.response.layer_id;
    let focused = ctx.memory(|m| m.focused());
    // Not `read_response`: that takes the focus from a widget that got it in
    // the frame of a click elsewhere (Find, chosen from a menu; #1116).
    let on = focused.and_then(|f| {
        ctx.viewport(|v| {
            let widget = v.this_pass.widgets.get(f);
            widget.or(v.prev_pass.widgets.get(f)).map(|w| w.layer_id)
        })
    });
    // Whose keys they are when nothing has the focus, or what had it is
    // gone: the window's from when it opens until something else gets the
    // focus or is clicked. egui takes the focus from everything on a
    // click, but only when the button is released: until then it is still
    // where it was, and says nothing of what was pressed.
    let (mine_id, pass) = (wid.with("mine"), ctx.cumulative_pass_nr());
    let last: Option<(bool, u64)> = ctx.data(|d| d.get_temp(mine_id));
    let mut mine = last.is_none_or(|(mine, then)| mine || pass > then + 1);
    let (pressed, busy) = ctx.input(|i| {
        let p = &i.pointer;
        let at = p.any_pressed().then(|| p.interact_pos()).flatten();
        (at, p.any_down() || p.any_released())
    });
    if let Some(pos) = pressed {
        let at = ctx.layer_id_at(pos);
        // A drop-down's own list, over the windows, changes nothing.
        if !(popup && at.is_some_and(|l| l.order == egui::Order::Foreground)) {
            mine = at == Some(layer);
        }
    } else if let Some(on) = on.filter(|_| !busy) {
        mine = on == layer;
    }
    ctx.data_mut(|d| d.insert_temp(mine_id, (mine, pass)));
    shown.focused = on.map_or(mine, |on| on == layer);
    shown.at = focused.filter(|_| on == Some(layer));
    // Escape: the innermost transient UI first (an open drop-down), then
    // the window, when the focus is in it or nowhere.
    let held = ctx.data(|d| d.get_temp(held_id()).unwrap_or(false));
    if keys
        && !held
        && (shown.focused || focused.is_none())
        && !popup
        && !egui::Popup::is_any_open(ctx)
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        close = true;
        shown.closed_by_key = true;
    }
    if close {
        *open = false;
    }
    (r.inner, shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ctx: &egui::Context, screen: egui::Vec2, open: &mut bool) -> egui::Rect {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, screen)),
            ..Default::default()
        };
        let mut rect = egui::Rect::NOTHING;
        let mut out = ctx.run_ui(input, |ui| {
            let c = ui.ctx().clone();
            let (_, _) = window(&c, "t924", "T", ABOUT, open, "Close", true, |ui| {
                rect = ui.min_rect();
                ui.label("x");
            });
        });
        out.textures_delta.clear();
        rect
    }

    #[test]
    fn stays_centred_when_main_window_resizes() {
        let ctx = egui::Context::default();
        let mut open = true;
        for _ in 0..3 {
            frame(&ctx, egui::vec2(800.0, 600.0), &mut open);
        }
        let a = frame(&ctx, egui::vec2(800.0, 600.0), &mut open);
        let mut b = a;
        for _ in 0..4 {
            b = frame(&ctx, egui::vec2(1600.0, 1200.0), &mut open);
        }
        assert!((a.center().x - 400.0).abs() < 20.0);
        assert!((b.center().x - 800.0).abs() < 20.0, "{b:?}");
        assert!((b.center().y - 600.0).abs() < 40.0, "{b:?}");
    }

    #[test]
    fn moved_window_is_left_alone() {
        assert!(moved_away(
            egui::pos2(400.0, 300.0),
            egui::pos2(450.0, 300.0)
        ));
        assert!(!moved_away(
            egui::pos2(400.0, 300.0),
            egui::pos2(400.5, 300.0)
        ));
    }
}
