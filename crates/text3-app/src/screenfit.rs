//! Where the window opens, and keeping it on the screen.
//!
//! Remembered window (#421): the session keeps the last *normal* frame
//! (never a maximized, full-screen or minimized one) and whether the
//! window was maximized; [`Tracker`] follows it while the app runs and
//! [`start`] turns it into the window's first size, place and state.
//! Windows and macOS restore size, place and maximized; Linux size and
//! maximized only (the window manager places the window, and Wayland
//! cannot place it at all). Each other running instance shifts the window
//! [`CASCADE`] points down and right.
//!
//! On screen (#342, #421): the default window (960×680 points inside)
//! does not fit every display: on a 1024×768 screen Windows cascades new
//! windows to the right and down, so the close button ends up off-screen,
//! and at 150 % scaling a 1366×768 screen is only 911×512 points. A
//! remembered place may be on a monitor that is gone, or too large after a
//! scale change. On the first frame [`check`] moves the window back inside
//! the work area of its monitor (the screen less the taskbar, Dock or menu
//! bar), and makes it smaller only when moving is not enough. A restored
//! window keeps its place while its title bar can be grabbed, so a window
//! across two monitors stays there. Sizes and places are in points.

/// The smallest window, as in the viewport's minimum inner size.
pub const MIN_INNER: [f32; 2] = [360.0, 240.0];

/// Where the window is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// Top-left corner of the frame, in desktop coordinates.
    pub outer_pos: [f32; 2],
    /// Size including the frame and title bar.
    pub outer_size: [f32; 2],
    /// Size of the content area.
    pub inner_size: [f32; 2],
}

/// A monitor's work area in desktop coordinates: the screen without the
/// taskbar, which may be at any edge, on any monitor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub pos: [f32; 2],
    pub size: [f32; 2],
}

/// What to change so the window fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// New content size, if it has to shrink.
    pub inner_size: Option<[f32; 2]>,
    /// New top-left corner of the frame, if it has to move.
    pub outer_pos: Option<[f32; 2]>,
}

/// The changes that put `window` inside the work area `work`, or `None`
/// when it already fits.
pub fn fit(window: Window, work: Area) -> Option<Fit> {
    if !(work.size[0] > 0.0 && work.size[1] > 0.0) {
        return None;
    }
    let frame = [
        (window.outer_size[0] - window.inner_size[0]).max(0.0),
        (window.outer_size[1] - window.inner_size[1]).max(0.0),
    ];
    let mut inner = window.inner_size;
    let mut shrink = false;
    for i in 0..2 {
        let most = (work.size[i] - frame[i]).floor().max(MIN_INNER[i]);
        if inner[i] > most {
            inner[i] = most;
            shrink = true;
        }
    }
    let mut pos = window.outer_pos;
    let mut moved = false;
    for i in 0..2 {
        let outer = inner[i] + frame[i];
        let first = work.pos[i];
        // A window larger than the work area (below the minimum size)
        // keeps its title bar and left edge visible.
        let last = (work.pos[i] + work.size[i] - outer).max(first);
        let p = pos[i].clamp(first, last);
        if p != pos[i] {
            pos[i] = p;
            moved = true;
        }
    }
    (shrink || moved).then_some(Fit {
        inner_size: shrink.then_some(inner),
        outer_pos: moved.then_some(pos),
    })
}

/// The window size on a first start, in points inside the frame.
pub const DEFAULT_INNER: [f32; 2] = [960.0, 680.0];
/// How far each other running instance shifts a new window, down and right.
pub const CASCADE: f32 = 24.0;
/// The top of the frame, where the window is grabbed to move it.
pub const TITLE_BAR: f32 = 24.0;
/// How much of the title bar must be on a work area for a restored window
/// to keep its place.
pub const TITLE_BAR_VISIBLE: f32 = 96.0;
/// Largest coordinate or size read from a session file.
pub const MAX_SAVED: f32 = 16384.0;
/// Largest place read from a session file on Windows, in physical pixels
/// (#433): a desktop of three or more 5K or 6K monitors goes beyond
/// [`MAX_SAVED`], and Windows keeps desktop coordinates within ±32767.
pub const MAX_SAVED_PIXELS: f32 = 32767.0;
/// Where Windows puts a minimized window; a place at or beyond it is never
/// a real one.
pub const MINIMIZED: f32 = -32000.0;

/// The window as the session keeps it: its last normal frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    /// Top-left corner of the frame: physical pixels of the virtual desktop
    /// on Windows (see [`pixels`]), points elsewhere.
    pub outer_pos: [f32; 2],
    /// Size of the content area.
    pub inner_size: [f32; 2],
    /// The window was maximized (its normal frame is still the one above).
    pub maximized: bool,
}

impl Saved {
    /// Usable on this system: see [`Saved::valid_in`].
    pub fn valid(&self) -> bool {
        self.valid_in(cfg!(windows))
    }

    /// Usable: finite, a positive size, nothing beyond [`MAX_SAVED`]. With
    /// `pixels` (Windows) the place may go to [`MAX_SAVED_PIXELS`] either
    /// way, but not to [`MINIMIZED`] (−32000, a minimized window), which
    /// fails everywhere.
    pub fn valid_in(&self, pixels: bool) -> bool {
        let ok = |v: f32| v.is_finite() && v.abs() <= MAX_SAVED;
        let place = |v: f32| {
            if pixels {
                v.is_finite() && v > MINIMIZED && v <= MAX_SAVED_PIXELS
            } else {
                ok(v)
            }
        };
        self.outer_pos.iter().all(|&v| place(v))
            && self.inner_size.iter().all(|&v| ok(v) && v > 0.0)
    }
}

/// How the window is created.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub inner_size: [f32; 2],
    /// Top-left corner of the frame, in [`Saved::outer_pos`]'s units;
    /// `None` lets the system place it.
    pub outer_pos: Option<[f32; 2]>,
    pub maximized: bool,
}

impl Start {
    /// Shifted by [`CASCADE`] points for each of `others` running instances
    /// (not a maximized window: it fills the screen either way). `scale` is
    /// the place's units per point: 1 for points, the window's pixels per
    /// point on Windows, which keeps the place in pixels (#433).
    pub fn cascade(self, others: usize, scale: f32) -> Start {
        if self.maximized || others == 0 {
            return self;
        }
        // At most a screen's worth of shifting: the check moves it back anyway.
        let shift = (CASCADE * scale * others.min(64) as f32).round();
        Start {
            outer_pos: self.outer_pos.map(|[x, y]| [x + shift, y + shift]),
            ..self
        }
    }
}

/// The first size, place and state of the window: the saved frame, or the
/// default window when nothing usable is saved; [`Start::cascade`] shifts
/// it for other running instances. `place` is false where the window
/// manager places windows (Linux): only size and maximized are restored.
pub fn start(saved: Option<Saved>, place: bool) -> Start {
    let Some(s) = saved.filter(Saved::valid) else {
        return Start {
            inner_size: DEFAULT_INNER,
            outer_pos: None,
            maximized: false,
        };
    };
    Start {
        inner_size: [
            s.inner_size[0].max(MIN_INNER[0]),
            s.inner_size[1].max(MIN_INNER[1]),
        ],
        outer_pos: place.then_some(s.outer_pos),
        maximized: s.maximized,
    }
}

/// A place in egui's points (physical pixels divided by the window's own
/// scale) as physical pixels, the unit Windows keeps it in: with monitors
/// at different scales, points mean different pixels on each (#421).
pub fn pixels(pos: [f32; 2], scale: f32) -> [f32; 2] {
    [(pos[0] * scale).round(), (pos[1] * scale).round()]
}

/// A place in physical pixels as egui's points for a window at `scale`.
pub fn points(pos: [f32; 2], scale: f32) -> [f32; 2] {
    [pos[0] / scale, pos[1] / scale]
}

fn overlap(a0: f32, a1: f32, b0: f32, b1: f32) -> f32 {
    (a1.min(b1) - a0.max(b0)).max(0.0)
}

fn outer_rect(w: &Window) -> [f32; 4] {
    [
        w.outer_pos[0],
        w.outer_pos[1],
        w.outer_pos[0] + w.outer_size[0],
        w.outer_pos[1] + w.outer_size[1],
    ]
}

fn area_rect(a: &Area) -> [f32; 4] {
    [
        a.pos[0],
        a.pos[1],
        a.pos[0] + a.size[0],
        a.pos[1] + a.size[1],
    ]
}

/// The work area the window belongs to: the one it covers most, else the
/// nearest one.
fn home(window: &Window, areas: &[Area]) -> Option<Area> {
    let [l, t, r, b] = outer_rect(window);
    let covered = |a: &Area| {
        let [al, at, ar, ab] = area_rect(a);
        overlap(l, r, al, ar) * overlap(t, b, at, ab)
    };
    let gap = |a: &Area| {
        let [al, at, ar, ab] = area_rect(a);
        let dx = (al - r).max(l - ar).max(0.0);
        let dy = (at - b).max(t - ab).max(0.0);
        dx * dx + dy * dy
    };
    let best = areas
        .iter()
        .copied()
        .max_by(|a, b| covered(a).total_cmp(&covered(b)))?;
    if covered(&best) > 0.0 {
        return Some(best);
    }
    areas
        .iter()
        .copied()
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// The title bar lies on one work area, at least [`TITLE_BAR_VISIBLE`]
/// points of it across.
fn title_bar_visible(window: &Window, areas: &[Area]) -> bool {
    let [l, t, r, b] = outer_rect(window);
    let bar = TITLE_BAR.min(b - t);
    areas.iter().any(|a| {
        let [al, at, ar, ab] = area_rect(a);
        overlap(l, r, al, ar) >= TITLE_BAR_VISIBLE
            // Rounding between pixels and points leaves up to a point out.
            && overlap(t, t + bar, at, ab) >= bar - 1.0
    })
}

/// The changes that put `window` on a connected screen, or `None` when it
/// can stay as it is. `areas` are the monitors' work areas. With
/// `keep_visible` (a window restored at its saved place) it stays where it
/// is while its title bar can be grabbed and it is not larger than all
/// the screens together, so a window across two monitors stays there;
/// otherwise it is moved (and if need be made smaller) onto the work area
/// it covers most, or the nearest one when it is on none (a monitor that is
/// gone). The size is kept whenever it fits.
pub fn check(window: Window, areas: &[Area], keep_visible: bool) -> Option<Fit> {
    let areas: Vec<Area> = areas
        .iter()
        .copied()
        .filter(|a| a.size[0] > 0.0 && a.size[1] > 0.0)
        .collect();
    if keep_visible && title_bar_visible(&window, &areas) {
        let [l, t, r, b] = areas.iter().map(area_rect).fold(
            [f32::MAX, f32::MAX, f32::MIN, f32::MIN],
            |[l, t, r, b], [al, at, ar, ab]| [l.min(al), t.min(at), r.max(ar), b.max(ab)],
        );
        if window.outer_size[0] <= r - l + 0.5 && window.outer_size[1] <= b - t + 0.5 {
            return None;
        }
    }
    fit(window, home(&window, &areas)?)
}

/// The window fills a work area (a zoomed window on macOS, whose
/// zoomed state the window library does not report while running).
pub fn fills(outer_pos: [f32; 2], outer_size: [f32; 2], areas: &[Area]) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() <= 1.0;
    areas.iter().any(|a| {
        near(outer_pos[0], a.pos[0])
            && near(outer_pos[1], a.pos[1])
            && near(outer_size[0], a.size[0])
            && near(outer_size[1], a.size[1])
    })
}

/// What the window looks like on one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// Top-left corner of the frame, when the system tells it (not on
    /// Wayland, not while minimized).
    pub outer_pos: Option<[f32; 2]>,
    pub inner_size: [f32; 2],
    pub minimized: bool,
    pub maximized: bool,
    pub fullscreen: bool,
}

/// Follows the window's last normal frame while the app runs, so quitting
/// while maximized, full screen or minimized still saves a usable frame.
/// Nothing is written to disk until the session is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tracker {
    saved: Option<Saved>,
}

impl Tracker {
    /// Starts from the frame the window was created with (it may never be
    /// seen in a normal state: started maximized, quit maximized).
    pub fn new(start: Option<Saved>) -> Self {
        Self {
            saved: start.filter(Saved::valid),
        }
    }

    pub fn see(&mut self, s: Seen) {
        // Full screen keeps the maximized state it was entered from.
        if s.minimized || s.fullscreen {
            return;
        }
        if s.maximized {
            if let Some(saved) = &mut self.saved {
                saved.maximized = true;
            }
            return;
        }
        let candidate = Saved {
            outer_pos: s
                .outer_pos
                .or(self.saved.map(|v| v.outer_pos))
                .unwrap_or_default(),
            inner_size: s.inner_size,
            maximized: false,
        };
        // A frame in passing (no size yet) changes nothing.
        if candidate.valid() {
            self.saved = Some(candidate);
        }
    }

    /// What the session keeps.
    pub fn saved(&self) -> Option<Saved> {
        self.saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Windows 11 frame at 100 %: 8 points on the sides and bottom, a
    /// 31-point title bar (976×719 outside for 960×680 inside).
    fn window(pos: [f32; 2], inner: [f32; 2]) -> Window {
        Window {
            outer_pos: pos,
            outer_size: [inner[0] + 16.0, inner[1] + 39.0],
            inner_size: inner,
        }
    }

    fn area(pos: [f32; 2], size: [f32; 2]) -> Area {
        Area { pos, size }
    }

    /// 1024×768 with a 48-point taskbar at the bottom.
    const SMALL: Area = Area {
        pos: [0.0, 0.0],
        size: [1024.0, 720.0],
    };

    #[test]
    fn cascaded_window_on_1024x768_moves_back_inside() {
        // Third cascaded window: the close button was off-screen.
        let w = window([130.0, 130.0], [960.0, 680.0]);
        let f = fit(w, SMALL).unwrap();
        assert_eq!(f.inner_size, None, "moving is enough");
        assert_eq!(f.outer_pos, Some([48.0, 1.0]));
        let p = f.outer_pos.unwrap();
        assert!(p[0] + w.outer_size[0] <= 1024.0);
        assert!(p[1] + w.outer_size[1] <= 720.0);
    }

    #[test]
    fn taller_frame_on_1024x768_shrinks() {
        let w = Window {
            outer_pos: [26.0, 26.0],
            outer_size: [976.0, 730.0],
            inner_size: [960.0, 680.0],
        };
        let f = fit(w, SMALL).unwrap();
        assert_eq!(f.inner_size, Some([960.0, 670.0]));
        assert_eq!(f.outer_pos, Some([26.0, 0.0]));
    }

    #[test]
    fn scaled_1366x768_at_150_percent_shrinks_and_moves() {
        // 1366×768 pixels at 150 % is 910.67×512 points, 480 without the
        // taskbar; eframe already limited the inside to the monitor's size.
        let work = area([0.0, 0.0], [1366.0 / 1.5, 720.0 / 1.5]);
        let w = window([26.0, 26.0], [910.0, 512.0]);
        let f = fit(w, work).unwrap();
        let inner = f.inner_size.unwrap();
        assert_eq!(inner, [894.0, 441.0]);
        let pos = f.outer_pos.unwrap();
        assert!(pos[0] >= 0.0 && pos[0] + inner[0] + 16.0 <= work.size[0]);
        assert!(pos[1] >= 0.0 && pos[1] + inner[1] + 39.0 <= work.size[1]);
    }

    #[test]
    fn full_hd_is_unchanged() {
        let work = area([0.0, 0.0], [1920.0, 1032.0]);
        assert_eq!(fit(window([26.0, 26.0], [960.0, 680.0]), work), None);
        assert_eq!(fit(window([480.0, 180.0], [960.0, 680.0]), work), None);
    }

    #[test]
    fn secondary_monitor_keeps_its_place() {
        // A 2560-wide monitor right of a Full HD one.
        let work = area([1920.0, 0.0], [2560.0, 1392.0]);
        assert_eq!(fit(window([1946.0, 26.0], [960.0, 680.0]), work), None);
        // Past its right edge: moved back onto that monitor, not the first.
        let f = fit(window([3600.0, 26.0], [960.0, 680.0]), work).unwrap();
        assert_eq!(f.outer_pos, Some([4480.0 - 976.0, 26.0]));
    }

    #[test]
    fn monitor_left_of_the_primary() {
        let work = area([-1024.0, 0.0], [1024.0, 720.0]);
        let f = fit(window([-900.0, 130.0], [960.0, 680.0]), work).unwrap();
        assert_eq!(f.inner_size, None);
        assert_eq!(f.outer_pos, Some([-1024.0 + 48.0, 1.0]));
    }

    #[test]
    fn top_taskbar_keeps_the_window_below_it() {
        let work = area([0.0, 48.0], [1024.0, 720.0]);
        let f = fit(window([26.0, 0.0], [960.0, 680.0]), work).unwrap();
        assert_eq!(f.outer_pos, Some([26.0, 48.0]));
        assert_eq!(f.inner_size, None);
    }

    #[test]
    fn never_below_the_minimum_size() {
        let w = window([0.0, 0.0], [960.0, 680.0]);
        let f = fit(w, area([0.0, 0.0], [320.0, 200.0])).unwrap();
        assert_eq!(f.inner_size, Some(MIN_INNER));
        // Too big even so: the title bar stays on the screen.
        assert_eq!(f.outer_pos, None);
    }

    #[test]
    fn empty_work_area_changes_nothing() {
        let w = window([130.0, 130.0], [960.0, 680.0]);
        assert_eq!(fit(w, area([0.0, 0.0], [0.0, 0.0])), None);
    }

    // ---- Remembered window (#421) ----

    const FULL_HD: Area = Area {
        pos: [0.0, 0.0],
        size: [1920.0, 1032.0],
    };
    /// A 2560-wide monitor right of the Full HD one.
    const RIGHT: Area = Area {
        pos: [1920.0, 0.0],
        size: [2560.0, 1392.0],
    };

    fn saved(pos: [f32; 2], inner: [f32; 2], maximized: bool) -> Saved {
        Saved {
            outer_pos: pos,
            inner_size: inner,
            maximized,
        }
    }

    #[test]
    fn first_start_is_the_default_window() {
        let s = start(None, true);
        assert_eq!(s.inner_size, DEFAULT_INNER);
        assert_eq!(s.outer_pos, None, "the system places it");
        assert!(!s.maximized);
        // Other instances do not shift a default window.
        assert_eq!(start(None, true).cascade(3, 1.0), s);
    }

    #[test]
    fn saved_frame_and_maximized_come_back() {
        let s = start(Some(saved([300.0, 120.0], [1200.0, 800.0], true)), true);
        assert_eq!(s.inner_size, [1200.0, 800.0]);
        assert_eq!(s.outer_pos, Some([300.0, 120.0]));
        assert!(s.maximized);
    }

    #[test]
    fn linux_restores_size_and_maximized_only() {
        let s = start(Some(saved([300.0, 120.0], [1200.0, 800.0], true)), false).cascade(2, 1.0);
        assert_eq!(s.inner_size, [1200.0, 800.0]);
        assert_eq!(s.outer_pos, None);
        assert!(s.maximized);
    }

    #[test]
    fn cascade_shifts_by_24_points_per_other_instance() {
        let one = start(Some(saved([300.0, 120.0], [1200.0, 800.0], false)), true).cascade(1, 1.0);
        assert_eq!(one.outer_pos, Some([324.0, 144.0]));
        let two = start(Some(saved([300.0, 120.0], [1200.0, 800.0], false)), true).cascade(2, 1.0);
        assert_eq!(two.outer_pos, Some([348.0, 168.0]));
        assert_eq!(two.inner_size, [1200.0, 800.0]);
    }

    #[test]
    fn windows_cascade_is_24_points_in_the_windows_pixels() {
        // Windows keeps the place in pixels: at 150 % one instance shifts
        // 36 pixels (24 points), not 24 (16 points), #433.
        let s = start(Some(saved([300.0, 120.0], [1200.0, 800.0], false)), true);
        assert_eq!(s.cascade(1, 1.5).outer_pos, Some([336.0, 156.0]));
        assert_eq!(s.cascade(2, 1.25).outer_pos, Some([360.0, 180.0]));
        assert_eq!(s.cascade(1, 1.0).outer_pos, Some([324.0, 144.0]));
        assert_eq!(s.cascade(0, 2.0), s);
        // Whole pixels at an odd scale.
        assert_eq!(s.cascade(1, 1.1).outer_pos, Some([326.0, 146.0]));
    }

    #[test]
    fn wide_windows_desktops_keep_their_place() {
        // Four 6K monitors side by side: 24576 pixels across (#433).
        let far = saved([20000.0, 200.0], [1200.0, 800.0], false);
        assert!(far.valid_in(true));
        assert!(!far.valid_in(false), "points stay within MAX_SAVED");
        let left = saved([-30000.0, -2000.0], [1200.0, 800.0], false);
        assert!(left.valid_in(true));
        assert!(saved([32767.0, 0.0], [800.0, 600.0], false).valid_in(true));
        for bad in [
            saved([32768.0, 0.0], [800.0, 600.0], false),
            saved([-32000.0, -32000.0], [160.0, 28.0], false),
            saved([-32000.0, 0.0], [800.0, 600.0], false),
            saved([0.0, -40000.0], [800.0, 600.0], false),
            // Sizes are points everywhere: the limit stays.
            saved([0.0, 0.0], [20000.0, 600.0], false),
        ] {
            assert!(!bad.valid_in(true), "{bad:?}");
        }
        assert_eq!(far.valid(), cfg!(windows));
    }

    #[test]
    fn a_maximized_window_is_not_shifted() {
        let s = start(Some(saved([300.0, 120.0], [1200.0, 800.0], true)), true).cascade(2, 1.0);
        assert_eq!(s.outer_pos, Some([300.0, 120.0]));
        assert!(s.maximized);
    }

    #[test]
    fn mixed_scale_places_are_kept_in_pixels() {
        // A 150 % laptop panel at the left, a 100 % monitor right of it at
        // 2880 px. The window sits on the panel at 2400,150 px: egui gives
        // 1600,100 points (pixels over the window's own scale).
        let saved_px = pixels([1600.0, 100.0], 1.5);
        assert_eq!(saved_px, [2400.0, 150.0]);
        // Next start the window is made on the 100 % monitor: in its points
        // the same pixels are 2400,150; the old points (1600) would have
        // meant 1600 px, a monitor-width off.
        assert_eq!(points(saved_px, 1.0), [2400.0, 150.0]);
        assert_eq!(pixels(points(saved_px, 1.0), 1.0), saved_px);
        assert_eq!(pixels(points([-1441.0, 7.0], 1.25), 1.25), [-1441.0, 7.0]);
    }

    #[test]
    fn cascaded_window_off_the_bottom_right_moves_back_inside() {
        // Saved flush with the bottom-right corner, second instance.
        let s = start(
            Some(saved(
                [1920.0 - 976.0, 1032.0 - 719.0],
                [960.0, 680.0],
                false,
            )),
            true,
        )
        .cascade(1, 1.0);
        let w = window(s.outer_pos.unwrap(), s.inner_size);
        let f = check(w, &[FULL_HD], false).unwrap();
        assert_eq!(f.inner_size, None);
        assert_eq!(f.outer_pos, Some([944.0, 313.0]));
    }

    #[test]
    fn too_small_saved_size_grows_to_the_minimum() {
        let s = start(Some(saved([10.0, 10.0], [100.0, 50.0], false)), true);
        assert_eq!(s.inner_size, MIN_INNER);
    }

    #[test]
    fn absurd_saved_values_give_the_default_window() {
        for bad in [
            saved([f32::NAN, 0.0], [800.0, 600.0], false),
            saved([0.0, 0.0], [-800.0, 600.0], false),
            saved([0.0, 0.0], [0.0, 600.0], false),
            saved([0.0, 0.0], [800.0, 20000.0], false),
            saved([-32000.0, -32000.0], [160.0, 28.0], false),
            saved([0.0, f32::INFINITY], [800.0, 600.0], false),
        ] {
            assert!(!bad.valid(), "{bad:?}");
            assert!(!bad.valid_in(true) && !bad.valid_in(false), "{bad:?}");
            assert_eq!(start(Some(bad), true).inner_size, DEFAULT_INNER);
        }
        assert!(saved([-1920.0, 0.0], [800.0, 600.0], false).valid());
    }

    #[test]
    fn restored_window_with_visible_title_bar_keeps_its_place() {
        // Dragged partly past the right edge; the title bar is reachable.
        let w = window([1500.0, 200.0], [960.0, 680.0]);
        assert_eq!(check(w, &[FULL_HD], true), None);
        // The default window gets no such exception (#342).
        assert!(check(w, &[FULL_HD], false).is_some());
    }

    #[test]
    fn window_across_two_monitors_stays() {
        let w = window([1500.0, 100.0], [1200.0, 800.0]);
        assert_eq!(check(w, &[FULL_HD, RIGHT], true), None);
    }

    #[test]
    fn title_bar_with_too_little_on_screen_moves() {
        // Only 50 points of the title bar on the screen.
        let w = window([1870.0, 100.0], [960.0, 680.0]);
        let f = check(w, &[FULL_HD], true).unwrap();
        assert_eq!(f.inner_size, None, "the size is kept");
        assert_eq!(f.outer_pos, Some([1920.0 - 976.0, 100.0]));
        // Title bar above the work area (under the menu bar or off the top).
        let w = window([200.0, -30.0], [960.0, 680.0]);
        assert_eq!(
            check(w, &[FULL_HD], true).unwrap().outer_pos,
            Some([200.0, 0.0])
        );
    }

    #[test]
    fn monitor_gone_brings_the_window_to_the_nearest_one_at_its_size() {
        // Saved on the right monitor, which is unplugged.
        let w = window([3000.0, 300.0], [1200.0, 800.0]);
        let f = check(w, &[FULL_HD], true).unwrap();
        assert_eq!(f.inner_size, None, "moving is enough; the size is kept");
        assert_eq!(f.outer_pos, Some([1920.0 - 1216.0, 193.0]));
        // Far away (an edited session file).
        let w = window([6000.0, 4000.0], [960.0, 680.0]);
        let f = check(w, &[FULL_HD, RIGHT], true).unwrap();
        let p = f.outer_pos.unwrap();
        assert_eq!(f.inner_size, None);
        assert_eq!(
            p,
            [4480.0 - 976.0, 1392.0 - 719.0],
            "nearest: the right one"
        );
    }

    #[test]
    fn scale_change_shrinks_a_window_larger_than_the_screen() {
        // Saved at 100 % on 1920×1080 nearly full size; now 150 %: the
        // work area is 1280×688 points.
        let work = area([0.0, 0.0], [1280.0, 688.0]);
        let w = window([20.0, 20.0], [1800.0, 980.0]);
        let f = check(w, &[work], true).unwrap();
        let inner = f.inner_size.unwrap();
        assert_eq!(inner, [1264.0, 649.0]);
        assert_eq!(f.outer_pos, Some([0.0, 0.0]));
        // A window that still fits in points stays.
        let small = window([40.0, 40.0], [800.0, 500.0]);
        assert_eq!(check(small, &[work], true), None);
    }

    #[test]
    fn check_never_goes_below_the_minimum_size() {
        let tiny = area([0.0, 0.0], [320.0, 200.0]);
        let f = check(window([500.0, 500.0], [960.0, 680.0]), &[tiny], true).unwrap();
        assert_eq!(f.inner_size, Some(MIN_INNER));
    }

    #[test]
    fn no_work_areas_change_nothing() {
        let w = window([6000.0, 4000.0], [960.0, 680.0]);
        assert_eq!(check(w, &[], true), None);
        assert_eq!(check(w, &[area([0.0, 0.0], [0.0, 0.0])], false), None);
    }

    #[test]
    fn a_zoomed_window_fills_a_work_area() {
        assert!(fills([1920.0, 0.0], [2560.0, 1392.0], &[FULL_HD, RIGHT]));
        assert!(fills([0.4, 0.0], [1920.0, 1031.6], &[FULL_HD]));
        assert!(!fills([10.0, 10.0], [1200.0, 800.0], &[FULL_HD, RIGHT]));
    }

    fn seen(pos: [f32; 2], inner: [f32; 2]) -> Seen {
        Seen {
            outer_pos: Some(pos),
            inner_size: inner,
            ..Seen::default()
        }
    }

    #[test]
    fn tracker_keeps_the_last_normal_frame() {
        let mut t = Tracker::new(None);
        assert_eq!(t.saved(), None);
        t.see(seen([100.0, 80.0], [1000.0, 700.0]));
        t.see(seen([120.0, 90.0], [1100.0, 720.0]));
        let normal = saved([120.0, 90.0], [1100.0, 720.0], false);
        assert_eq!(t.saved(), Some(normal));
        // Maximized: the normal frame stays, the state is recorded.
        t.see(Seen {
            maximized: true,
            ..seen([-8.0, -8.0], [1920.0, 1001.0])
        });
        assert_eq!(
            t.saved(),
            Some(Saved {
                maximized: true,
                ..normal
            })
        );
        // Full screen from maximized: still maximized, same frame.
        t.see(Seen {
            fullscreen: true,
            ..seen([0.0, 0.0], [1920.0, 1080.0])
        });
        assert_eq!(
            t.saved(),
            Some(Saved {
                maximized: true,
                ..normal
            })
        );
        // Minimized on Windows reports −32000: never saved.
        t.see(Seen {
            minimized: true,
            ..seen([-32000.0, -32000.0], [160.0, 28.0])
        });
        t.see(Seen {
            outer_pos: None,
            minimized: true,
            ..Seen::default()
        });
        assert_eq!(
            t.saved(),
            Some(Saved {
                maximized: true,
                ..normal
            })
        );
        // Back to normal and moved.
        t.see(seen([300.0, 200.0], [1100.0, 720.0]));
        assert_eq!(
            t.saved(),
            Some(saved([300.0, 200.0], [1100.0, 720.0], false))
        );
    }

    #[test]
    fn tracker_starts_from_the_restored_frame() {
        // Started maximized and quit without leaving it: the saved normal
        // frame is written back.
        let s = saved([300.0, 120.0], [1200.0, 800.0], true);
        let mut t = Tracker::new(Some(s));
        t.see(Seen {
            maximized: true,
            ..seen([-8.0, -8.0], [1920.0, 1001.0])
        });
        assert_eq!(t.saved(), Some(s));
        // Wayland: no position; the size is still followed.
        t.see(Seen {
            outer_pos: None,
            inner_size: [900.0, 600.0],
            ..Seen::default()
        });
        assert_eq!(
            t.saved(),
            Some(saved([300.0, 120.0], [900.0, 600.0], false))
        );
        // A frame without a size yet changes nothing.
        t.see(seen([0.0, 0.0], [0.0, 0.0]));
        assert_eq!(
            t.saved(),
            Some(saved([300.0, 120.0], [900.0, 600.0], false))
        );
    }
}
