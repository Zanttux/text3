//! Frame pacing where frames are presented without waiting for the display
//! (D36: wgpu on macOS and Windows). Input is drawn at once, which is the
//! point of not waiting; frames nobody typed or moved the mouse for
//! (animations, background progress, the workload driver) are held to at
//! most one per [`MIN_FRAME`], as the display's refresh did before. Without
//! this a running animation drew as fast as the CPU allowed, taking CPU
//! time from background work such as a log filter (#300).

use std::time::{Duration, Instant};

/// About a 120 Hz refresh.
pub(super) const MIN_FRAME: Duration = Duration::from_micros(8_333);

/// How long to wait before drawing a frame that starts at `now`, after the
/// previous one started at `last`; zero for frames with input.
pub(super) fn delay(now: Instant, last: Option<Instant>, input: bool) -> Duration {
    match last {
        Some(last) if !input => MIN_FRAME.saturating_sub(now.saturating_duration_since(last)),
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
        let wait = delay(Instant::now(), self.last_frame, input);
        if !wait.is_zero() {
            std::thread::sleep(wait);
        }
        self.last_frame = Some(Instant::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_never_held_back_other_frames_at_most_120_hz() {
        let t = Instant::now();
        assert_eq!(delay(t, None, false), Duration::ZERO, "first frame");
        let soon = t + Duration::from_millis(2);
        assert_eq!(delay(soon, Some(t), true), Duration::ZERO, "a key press");
        assert_eq!(
            delay(soon, Some(t), false),
            MIN_FRAME - Duration::from_millis(2)
        );
        let later = t + Duration::from_millis(20);
        assert_eq!(
            delay(later, Some(t), false),
            Duration::ZERO,
            "already a frame apart"
        );
    }
}
