//! Keeps the first window on the screen on Windows (#342).
//!
//! The default window (960×680 points inside) does not fit every display:
//! on a 1024×768 screen Windows cascades new windows to the right and down,
//! so the close button ends up off-screen, and at 150 % scaling a 1366×768
//! screen is only 911×512 points. On the first frame the window is moved
//! back inside the work area of its monitor (the screen less the taskbar),
//! and made smaller only when moving is not enough. Sizes are in points.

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
}
