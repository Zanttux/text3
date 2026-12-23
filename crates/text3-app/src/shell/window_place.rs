//! The window's size and place: restoring, following and keeping it on
//! a screen (part of #772).

use super::*;

/// The window's size and place (#421).
#[derive(Debug, Default)]
pub(super) struct WindowPlace {
    /// How the window was created from the session; `None` for the
    /// default window. Linux: the window manager keeps it on the screen.
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
    start: Option<text3_app::screenfit::Start>,
    /// A restored window at its saved place (no other instance running).
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
    keep_visible: bool,
    pub(super) tracker: text3_app::screenfit::Tracker,
    /// macOS: the last frame seen, and whether it filled a work area.
    #[cfg(target_os = "macos")]
    last_outer: Option<egui::Rect>,
    #[cfg(target_os = "macos")]
    zoomed: bool,
}

/// The monitors' work areas in points (#342, #421). Windows gives physical
/// pixels, converted with the window's own scale, as egui converts the
/// window's place; macOS already gives points.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn work_areas(ctx: &egui::Context) -> Vec<text3_app::screenfit::Area> {
    let scale = if cfg!(windows) {
        ctx.pixels_per_point() as f64
    } else {
        1.0
    };
    text3_platform::work_areas()
        .into_iter()
        .map(|[l, t, r, b]| text3_app::screenfit::Area {
            pos: [(l / scale) as f32, (t / scale) as f32],
            size: [((r - l) / scale) as f32, ((b - t) / scale) as f32],
        })
        .collect()
}

impl Shell {
    /// How the window was created from the session's window lines `saved`
    /// (`None`: the default window); with `keep_visible` it is at its saved
    /// place. The saved frame is kept until the window shows a normal one
    /// (with its place on Linux and Wayland, which do not report it).
    pub fn set_window_start(
        &mut self,
        start: text3_app::screenfit::Start,
        saved: Option<text3_app::screenfit::Saved>,
        keep_visible: bool,
    ) {
        self.window.start = saved.map(|_| start);
        self.window.keep_visible = keep_visible;
        self.window.tracker = text3_app::screenfit::Tracker::new(saved);
    }

    /// Follow the window's last normal frame and whether it is maximized,
    /// for the session (#421). Reads what the window library reported for
    /// this frame; nothing is asked of the system unless the frame changed
    /// (macOS).
    pub(super) fn track_window(&mut self, ctx: &egui::Context) {
        let (outer, inner, minimized, maximized, fullscreen) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.outer_rect,
                v.inner_rect
                    .map_or_else(|| i.viewport_rect().size(), |r| r.size()),
                v.minimized == Some(true),
                v.maximized == Some(true),
                v.fullscreen == Some(true),
            )
        });
        // macOS reports the maximized (zoomed) state only when the window
        // is made: a frame that fills a work area counts as zoomed.
        #[cfg(target_os = "macos")]
        let maximized = {
            let _ = maximized;
            let w = &mut self.window;
            if outer.is_some() && outer != w.last_outer {
                w.zoomed = match (w.last_outer, outer) {
                    (None, _) => w.start.is_some_and(|s| s.maximized),
                    (_, Some(o)) => {
                        text3_app::screenfit::fills(o.min.into(), o.size().into(), &work_areas(ctx))
                    }
                    _ => w.zoomed,
                };
                w.last_outer = outer;
            }
            w.zoomed
        };
        // Windows keeps the place in physical pixels (see `screenfit::pixels`).
        let scale = if cfg!(windows) {
            ctx.pixels_per_point()
        } else {
            1.0
        };
        self.window.tracker.see(text3_app::screenfit::Seen {
            outer_pos: outer.map(|r| text3_app::screenfit::pixels(r.min.into(), scale)),
            inner_size: inner.into(),
            minimized,
            maximized,
            fullscreen,
        });
    }

    /// First frame, Windows and macOS: keep the window on a connected
    /// screen. The default window (Windows only: small or scaled screens,
    /// where Windows cascades it partly off the screen, #342) and a window
    /// restored from the session (#421: a monitor that is gone, a scale
    /// change, another instance's shift) are moved back inside a work area
    /// and shrunk only if moving is not enough; a restored window at its
    /// saved place stays while its title bar can be grabbed. eframe keeps
    /// the window hidden until the first frame is drawn, so the change does
    /// not show. If the window's place is not known yet, nothing is done.
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    pub(super) fn fit_to_screen(&mut self, ctx: &egui::Context) {
        use text3_app::screenfit::{Window, check};
        let start = self.window.start;
        // macOS places a default window well itself.
        if cfg!(target_os = "macos") && start.is_none() {
            return;
        }
        let (outer, inner, full) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.fullscreen == Some(true))
        });
        let (Some(outer), Some(inner)) = (outer, inner) else {
            return;
        };
        if full {
            return;
        }
        let areas = work_areas(ctx);
        let keep = self.window.keep_visible;
        // A maximized window is placed by the system; the normal frame it
        // returns to must be reachable too.
        if let Some(s) = start.filter(|s| s.maximized) {
            let Some(saved_pos) = s.outer_pos else { return };
            // Windows: saved in pixels; this window's points.
            let scale = if cfg!(windows) {
                ctx.pixels_per_point()
            } else {
                1.0
            };
            let pos = text3_app::screenfit::points(saved_pos, scale);
            let frame = (outer.size() - inner.size()).max(egui::Vec2::ZERO);
            let normal = Window {
                outer_pos: pos,
                outer_size: [s.inner_size[0] + frame.x, s.inner_size[1] + frame.y],
                inner_size: s.inner_size,
            };
            let Some(fit) = check(normal, &areas, keep) else {
                return;
            };
            // Rare (its monitor is gone): leave and re-enter maximized.
            let size = fit.inner_size.unwrap_or(s.inner_size);
            let pos = fit.outer_pos.unwrap_or(pos);
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos.into()));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.window.tracker =
                text3_app::screenfit::Tracker::new(Some(text3_app::screenfit::Saved {
                    outer_pos: text3_app::screenfit::pixels(pos, scale),
                    inner_size: size,
                    maximized: true,
                }));
            return;
        }
        let window = Window {
            outer_pos: outer.min.into(),
            outer_size: outer.size().into(),
            inner_size: inner.size().into(),
        };
        let Some(fit) = check(window, &areas, keep && start.is_some()) else {
            return;
        };
        if let Some(size) = fit.inner_size {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size.into()));
        }
        if let Some(pos) = fit.outer_pos {
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos.into()));
        }
    }
}
