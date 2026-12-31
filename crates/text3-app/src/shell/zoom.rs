//! Zoom with Ctrl/Cmd and the wheel, and with a pinch (#1193): this
//! frame's input as whole steps of the zoom the commands change.

use super::*;
use crate::surface::Surface;
use egui::{Event, MouseWheelSource, MouseWheelUnit, TouchPhase};

/// Input this long apart is another gesture, and the settings file is
/// written this long after the last of it (seconds).
const SETTLE: f64 = 0.5;

#[derive(Debug, Default)]
pub(super) struct Zoom {
    /// Turned short of a whole step, in wheel notches.
    notches: f32,
    /// Pinched short of a whole step, as the logarithm of the factor.
    pinch: f32,
    /// When the last zoom input came.
    last: f64,
    /// The size changed and the settings file does not have it yet.
    pub(super) unsaved: bool,
    /// The fingers' scroll zoomed: its momentum is not to scroll.
    drop_momentum: bool,
}

impl Zoom {
    /// Before egui reads the input: after fingers that zoomed, the
    /// system's momentum is dropped, so letting go of the key does not
    /// turn the rest of the gesture into a scroll.
    pub(super) fn filter(&mut self, raw: &mut egui::RawInput, key: egui::Modifiers) {
        raw.events.retain(|e| {
            let Event::MouseWheel {
                source,
                phase,
                modifiers,
                ..
            } = e
            else {
                return true;
            };
            if *source == MouseWheelSource::Momentum {
                return !self.drop_momentum;
            }
            match phase {
                TouchPhase::Start => self.drop_momentum = false,
                TouchPhase::Move => self.drop_momentum |= modifiers.matches_any(key),
                TouchPhase::End | TouchPhase::Cancel => {}
            }
            true
        });
    }
}

/// This frame's zoom input.
#[derive(Default)]
struct Turned {
    notches: f32,
    pinch: f32,
    ended: bool,
}

/// `key` is the zoom modifier, `notch` the points a wheel notch scrolls.
fn turned(i: &egui::InputState, key: egui::Modifiers, notch: f32) -> Turned {
    let mut t = Turned::default();
    for event in &i.events {
        match event {
            Event::Zoom(factor) if factor.is_finite() && *factor > 0.0 => t.pinch += factor.ln(),
            Event::MouseWheel {
                unit,
                delta,
                phase,
                source,
                modifiers,
            } => match phase {
                TouchPhase::Move
                    if *source != MouseWheelSource::Momentum && modifiers.matches_any(key) =>
                {
                    let d = delta.y;
                    t.notches += match unit {
                        // macOS gives a slow notch as a fraction of a line and
                        // a fast one as many: one step an event.
                        MouseWheelUnit::Line
                            if cfg!(target_os = "macos")
                                && *source == MouseWheelSource::Wheel
                                && d != 0.0 =>
                        {
                            d.signum()
                        }
                        MouseWheelUnit::Line => d,
                        MouseWheelUnit::Point => d / notch.max(1.0),
                        MouseWheelUnit::Page => d,
                    };
                }
                TouchPhase::End | TouchPhase::Cancel => t.ended = true,
                _ => {}
            },
            _ => {}
        }
    }
    t
}

/// The whole steps in `x`, allowing for rounding in a sum of parts.
fn whole(x: f32) -> f32 {
    (x + 1e-3 * x.signum()).trunc()
}

/// `carry` with `more`; a turn the other way drops what was carried.
fn carried(carry: f32, more: f32) -> f32 {
    if carry * more < 0.0 {
        more
    } else {
        carry + more
    }
}

/// The view under the pointer.
enum Target {
    Editor(usize, TabId),
    Log(TabId),
    Preview(TabId, usize),
}

impl Shell {
    /// Once a frame, before anything is drawn.
    pub(super) fn zoom_input(&mut self, ctx: &egui::Context) {
        let (key, notch) = ctx.options(|o| {
            let input = &o.input_options;
            (input.zoom_modifier, input.line_scroll_speed)
        });
        let (now, t) = ctx.input(|i| (i.time, turned(i, key, notch)));
        if t.notches != 0.0 || t.pinch != 0.0 {
            self.zoom_by(ctx, now, &t);
        }
        if t.ended {
            (self.zoom.notches, self.zoom.pinch) = (0.0, 0.0);
        }
        if self.zoom.unsaved {
            let left = self.zoom.last + SETTLE - now;
            if left <= 0.0 {
                self.save_settings();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
    }

    fn zoom_by(&mut self, ctx: &egui::Context, now: f64, t: &Turned) {
        if now - self.zoom.last > SETTLE {
            (self.zoom.notches, self.zoom.pinch) = (0.0, 0.0);
        }
        self.zoom.last = now;
        let Some((target, pos)) = self.zoom_target(ctx) else {
            (self.zoom.notches, self.zoom.pinch) = (0.0, 0.0);
            return;
        };
        let before = self.settings.font_size;
        self.zoom.notches = carried(self.zoom.notches, t.notches);
        let steps = whole(self.zoom.notches);
        self.zoom.notches -= steps;
        self.settings.zoom(steps);
        if self.settings.font_size != before + steps {
            self.zoom.notches = 0.0;
        }
        // A pinch is proportional to the size.
        let from = self.settings.font_size;
        self.zoom.pinch = carried(self.zoom.pinch, t.pinch);
        let wanted = from * self.zoom.pinch.exp();
        let steps = whole(wanted - from);
        if steps != 0.0 {
            self.settings.zoom(steps);
            self.zoom.pinch = if self.settings.font_size == from + steps {
                (wanted / self.settings.font_size).ln()
            } else {
                0.0
            };
        }
        if self.settings.font_size != before {
            self.zoom.unsaved = true;
            self.zoom_at(target, pos);
            ctx.request_repaint();
        }
    }

    /// The editor, log or preview under the pointer. None elsewhere and
    /// while a dialog or the palette is open.
    fn zoom_target(&self, ctx: &egui::Context) -> Option<(Target, egui::Pos2)> {
        if self.dialog.is_some()
            || self.palette.open
            || ctx.memory(|m| m.top_modal_layer().is_some())
        {
            return None;
        }
        let pos = ctx.input(|i| i.pointer.hover_pos())?;
        let under = |s: Option<Surface>| s.is_some_and(|s| s.under(ctx, pos));
        let editor = self
            .views
            .iter()
            .map(|(id, v)| ((0, *id), v))
            .chain(self.pane_views.iter().map(|(k, v)| (*k, v)))
            .find(|(_, v)| under(v.surface()))
            .map(|((pane, id), _)| Target::Editor(pane, id));
        editor
            .or_else(|| {
                let id = self
                    .logs
                    .iter()
                    .find(|(_, l)| under(l.surface()))
                    .map(|(id, _)| *id)?;
                Some(Target::Log(id))
            })
            .or_else(|| {
                let (id, pane) = self
                    .md_layout
                    .iter()
                    .find(|(_, l)| under(l.surface))
                    .map(|(k, _)| *k)?;
                Some(Target::Preview(id, pane))
            })
            .map(|t| (t, pos))
    }

    /// Have the view keep what is at `pos` there, at the new size.
    fn zoom_at(&mut self, target: Target, pos: egui::Pos2) {
        match target {
            Target::Editor(pane, id) => {
                let view = if pane == 0 {
                    self.views.get_mut(&id)
                } else {
                    self.pane_views.get_mut(&(pane, id))
                };
                if let Some(v) = view {
                    v.zoom_at(pos);
                }
            }
            Target::Log(id) => {
                if let Some(l) = self.logs.get_mut(&id) {
                    l.zoom_at(pos);
                }
            }
            Target::Preview(id, pane) => {
                if let Some(l) = self.md_layout.get_mut(&(id, pane)) {
                    l.zoom_at = Some(pos.y);
                }
            }
        }
    }
}
