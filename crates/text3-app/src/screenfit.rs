//! Keeps the first window on the screen (#342).
//!
//! The default window (960×680 points inside) does not fit every display:
//! on a 1024×768 screen Windows cascades new windows to the right and down,
//! so the close button ends up off-screen, and at 150 % scaling a 1366×768
//! screen is only 911×512 points. On the first frame the window is moved
//! back inside the screen, and made smaller only when moving is not enough.
//!
//! The toolkit reports the monitor's size but not its work area, so a
//! taskbar's height is kept free at the bottom. Sizes are in points.

/// Room kept for a taskbar or dock at the bottom of the screen (a Windows
/// 11 taskbar is 48 points high).
pub const TASKBAR: f32 = 48.0;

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

/// What to change so the window fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// New content size, if it has to shrink.
    pub inner_size: Option<[f32; 2]>,
    /// New top-left corner of the frame, if it has to move.
    pub outer_pos: Option<[f32; 2]>,
}

/// The changes that put `window` inside a monitor of `monitor` points, or
/// `None` when it already fits.
///
/// The monitor's origin is not known: a window whose corner lies outside
/// `0..monitor` is on another monitor of a multi-monitor desktop, and only
/// its size is fitted.
pub fn fit(window: Window, monitor: [f32; 2]) -> Option<Fit> {
    if !(monitor[0] > 0.0 && monitor[1] > 0.0) {
        return None;
    }
    let area = [monitor[0], (monitor[1] - TASKBAR).max(0.0)];
    let frame = [
        (window.outer_size[0] - window.inner_size[0]).max(0.0),
        (window.outer_size[1] - window.inner_size[1]).max(0.0),
    ];
    let mut inner = window.inner_size;
    let mut shrink = false;
    for i in 0..2 {
        let most = (area[i] - frame[i]).floor().max(MIN_INNER[i]);
        if inner[i] > most {
            inner[i] = most;
            shrink = true;
        }
    }
    let outer = [inner[0] + frame[0], inner[1] + frame[1]];
    let on_this_monitor = (0..2).all(|i| (0.0..monitor[i]).contains(&window.outer_pos[i]));
    let mut pos = window.outer_pos;
    let mut moved = false;
    if on_this_monitor {
        for i in 0..2 {
            let most = (area[i] - outer[i]).max(0.0);
            let p = pos[i].clamp(0.0, most);
            if p != pos[i] {
                pos[i] = p;
                moved = true;
            }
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

    #[test]
    fn cascaded_window_on_1024x768_moves_back_inside() {
        // Third cascaded window: the close button was off-screen.
        let w = window([130.0, 130.0], [960.0, 680.0]);
        let f = fit(w, [1024.0, 768.0]).unwrap();
        assert_eq!(f.inner_size, None, "moving is enough");
        assert_eq!(f.outer_pos, Some([48.0, 1.0]));
        // Fully inside the 1024×720 work area.
        let p = f.outer_pos.unwrap();
        assert!(p[0] + w.outer_size[0] <= 1024.0);
        assert!(p[1] + w.outer_size[1] <= 720.0);
    }

    #[test]
    fn taller_frame_on_1024x768_shrinks() {
        // A frame taller than the work area allows also shrinks the window.
        let w = Window {
            outer_pos: [26.0, 26.0],
            outer_size: [976.0, 730.0],
            inner_size: [960.0, 680.0],
        };
        let f = fit(w, [1024.0, 768.0]).unwrap();
        assert_eq!(f.inner_size, Some([960.0, 670.0]));
        assert_eq!(f.outer_pos, Some([26.0, 0.0]));
    }

    #[test]
    fn scaled_1366x768_at_150_percent_shrinks_and_moves() {
        // 1366×768 pixels at 150 % is 910.67×512 points; eframe already
        // limited the inside to the monitor's size.
        let monitor = [1366.0 / 1.5, 768.0 / 1.5];
        let w = window([26.0, 26.0], [910.0, 512.0]);
        let f = fit(w, monitor).unwrap();
        let inner = f.inner_size.unwrap();
        assert_eq!(inner, [894.0, 425.0]);
        let pos = f.outer_pos.unwrap();
        assert!(pos[0] >= 0.0 && pos[0] + inner[0] + 16.0 <= monitor[0]);
        assert!(pos[1] >= 0.0 && pos[1] + inner[1] + 39.0 <= monitor[1] - TASKBAR);
    }

    #[test]
    fn full_hd_is_unchanged() {
        let w = window([26.0, 26.0], [960.0, 680.0]);
        assert_eq!(fit(w, [1920.0, 1080.0]), None);
        // Nor centred by the system.
        let w = window([480.0, 180.0], [960.0, 680.0]);
        assert_eq!(fit(w, [1920.0, 1080.0]), None);
    }

    #[test]
    fn never_below_the_minimum_size() {
        let w = window([0.0, 0.0], [960.0, 680.0]);
        let f = fit(w, [320.0, 240.0]).unwrap();
        assert_eq!(f.inner_size, Some(MIN_INNER));
        assert_eq!(f.outer_pos, None);
    }

    #[test]
    fn other_monitor_only_shrinks() {
        // A window on a monitor left of the primary one: no known origin.
        let w = window([-1500.0, 130.0], [960.0, 680.0]);
        assert_eq!(fit(w, [1024.0, 768.0]), None);
        let w = window([-1500.0, 130.0], [960.0, 680.0]);
        let f = fit(w, [800.0, 600.0]).unwrap();
        assert_eq!(f.inner_size, Some([784.0, 513.0]));
        assert_eq!(f.outer_pos, None);
    }

    #[test]
    fn unknown_monitor_size_changes_nothing() {
        let w = window([130.0, 130.0], [960.0, 680.0]);
        assert_eq!(fit(w, [0.0, 0.0]), None);
    }
}
