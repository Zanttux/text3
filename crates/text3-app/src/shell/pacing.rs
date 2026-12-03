//! Frame pacing where frames are presented without waiting for the display
//! (D36: wgpu on macOS and Windows). Input is drawn at once, which is the
//! point of not waiting; frames nobody typed or moved the mouse for
//! (animations, background progress, the workload driver) are held to at
//! most one per [`MIN_FRAME`], as the display's refresh did before. Without
//! this a running animation drew as fast as the CPU allowed, taking CPU
//! time from background work such as a log filter (#300).
//!
//! macOS: the frame right after an input frame waits [`AFTER_INPUT`]
//! (D44, #492). egui draws that frame after every input; presented sooner,
//! it replaced the input's frame before the window server had shown it,
//! and the change reached a 60 Hz display a refresh or more later.

use std::time::{Duration, Instant};

/// About a 120 Hz refresh.
pub(super) const MIN_FRAME: Duration = Duration::from_micros(8_333);

/// One 60 Hz refresh: the window server has taken the input's frame by
/// then (macOS).
pub(super) const AFTER_INPUT: Duration = Duration::from_micros(16_667);

/// How long to wait before drawing a frame that starts at `now`, after the
/// previous one started at `last` (with input if `last_input`); zero for
/// frames with input. `hold` is the wait after an input frame.
pub(super) fn delay(
    now: Instant,
    last: Option<Instant>,
    last_input: bool,
    input: bool,
    hold: Duration,
) -> Duration {
    let gap = if last_input {
        hold.max(MIN_FRAME)
    } else {
        MIN_FRAME
    };
    match last {
        Some(last) if !input => gap.saturating_sub(now.saturating_duration_since(last)),
        _ => Duration::ZERO,
    }
}

impl super::Shell {
    /// Call at the start of each frame.
    pub(super) fn pace_frame(&mut self, ctx: &eframe::egui::Context) {
        if !cfg!(any(windows, target_os = "macos")) || ctx.current_pass_index() > 0 {
            return;
        }
        let input = ctx.input(|i| !i.events.is_empty() || !i.raw.dropped_files.is_empty());
        let hold = if cfg!(target_os = "macos") {
            AFTER_INPUT
        } else {
            MIN_FRAME
        };
        let wait = delay(
            Instant::now(),
            self.last_frame,
            self.last_input,
            input,
            hold,
        );
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        self.last_frame = Some(Instant::now());
        self.last_input = input;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_never_held_back_other_frames_at_most_120_hz() {
        let t = Instant::now();
        let d = |now, last, input| delay(now, last, false, input, MIN_FRAME);
        assert_eq!(d(t, None, false), Duration::ZERO, "first frame");
        let soon = t + Duration::from_millis(2);
        assert_eq!(d(soon, Some(t), true), Duration::ZERO, "a key press");
        assert_eq!(
            d(soon, Some(t), false),
            MIN_FRAME - Duration::from_millis(2)
        );
        let later = t + Duration::from_millis(20);
        assert_eq!(
            d(later, Some(t), false),
            Duration::ZERO,
            "already a frame apart"
        );
    }

    /// #492: egui's frame after a key waits a 60 Hz refresh on macOS, so it
    /// does not replace the key's frame before it is shown; a second key is
    /// still drawn at once.
    #[test]
    fn the_frame_after_input_waits_a_refresh() {
        let t = Instant::now();
        let soon = t + Duration::from_millis(2);
        assert_eq!(
            delay(soon, Some(t), true, false, AFTER_INPUT),
            AFTER_INPUT - Duration::from_millis(2)
        );
        assert_eq!(
            delay(soon, Some(t), true, true, AFTER_INPUT),
            Duration::ZERO,
            "the next key"
        );
        // After a frame without input, only the 120 Hz limit applies.
        assert_eq!(
            delay(soon, Some(t), false, false, AFTER_INPUT),
            MIN_FRAME - Duration::from_millis(2)
        );
        // Windows keeps the 120 Hz limit after input too.
        assert_eq!(
            delay(soon, Some(t), true, false, MIN_FRAME),
            MIN_FRAME - Duration::from_millis(2)
        );
        let later = t + Duration::from_millis(20);
        assert_eq!(
            delay(later, Some(t), true, false, AFTER_INPUT),
            Duration::ZERO
        );
    }
}
