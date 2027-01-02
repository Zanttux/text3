//! Frame pacing where frames are presented without waiting for the display
//! (D36: wgpu on macOS and Windows). Input is drawn at once, which is the
//! point of not waiting; frames nobody typed or moved the mouse for
//! (animations, background progress, the workload driver) are held to at
//! most one per [`MIN_FRAME`], as the display's refresh did before. Without
//! this a running animation drew as fast as the CPU allowed, taking CPU
//! time from background work such as a log filter (#300).
//!
//! macOS: the frame right after an input frame waits one refresh of the
//! display the window is on ([`hold_for`], D44, #492): 16.7 ms at 60 Hz,
//! [`MIN_FRAME`] on a 120 Hz ProMotion display or when the rate is not
//! known. egui draws that frame after every input; presented sooner, it
//! replaced the input's frame before the window server had shown it, and
//! the change reached a 60 Hz display a refresh or more later.

use std::time::{Duration, Instant};

/// About a 120 Hz refresh.
pub(super) const MIN_FRAME: Duration = Duration::from_micros(8_333);

/// The longest wait after an input frame (a 50 Hz refresh).
pub(super) const MAX_HOLD: Duration = Duration::from_millis(20);

/// How long each wait soon after a key, a click or scrolling keeps the
/// processor awake (macOS, #1183): key to screen was 4 ms longer on
/// average without it, or with less than this.
const AWAKE: Duration = Duration::from_millis(7);

/// How soon: the key's own frames and, usually, those of its release.
const AWAKE_AFTER: Duration = Duration::from_millis(100);

/// How long a wait at `now` keeps the processor awake, the last frame with
/// input from the user ([`user_input`]) having started at `last`. Pointer
/// moves and animations do not count: their waits only sleep.
pub(super) fn awake_for(now: Instant, last: Option<Instant>) -> Duration {
    match last {
        Some(last) if now.saturating_duration_since(last) < AWAKE_AFTER => AWAKE,
        _ => Duration::ZERO,
    }
}

/// The wait after an input frame on a display refreshing `hz` times a
/// second: one refresh, from [`MIN_FRAME`] to [`MAX_HOLD`]; [`MIN_FRAME`]
/// when the rate is unknown.
pub(super) fn hold_for(hz: Option<f64>) -> Duration {
    match hz {
        Some(hz) if hz.is_finite() && hz > 0.0 => {
            // Whole microseconds: 120 Hz is exactly `MIN_FRAME`.
            Duration::from_micros((1e6 / hz) as u64).clamp(MIN_FRAME, MAX_HOLD)
        }
        _ => MIN_FRAME,
    }
}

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

/// Whether `events` hold input from the user: keys, text, clicks,
/// scrolling, gestures, accessibility actions. Pointer moves, key and
/// button releases, modifier changes and focus changes do not count. Keeps
/// the spare Metal drawable after start-up once somebody has typed or
/// clicked (#526).
pub(super) fn user_input(events: &[eframe::egui::Event]) -> bool {
    use eframe::egui::Event;
    events.iter().any(|e| {
        !matches!(
            e,
            Event::PointerMoved(_)
                | Event::MouseMoved(_)
                | Event::PointerGone
                | Event::WindowFocused(_)
                | Event::ModifiersChanged(_)
                | Event::Key { pressed: false, .. }
                | Event::PointerButton { pressed: false, .. }
        )
    })
}

impl super::Shell {
    /// Call at the start of each frame.
    pub(super) fn pace_frame(&mut self, ctx: &eframe::egui::Context) {
        if !cfg!(any(windows, target_os = "macos")) || ctx.current_pass_index() > 0 {
            return;
        }
        #[cfg(test)]
        if self.unpaced {
            return;
        }
        let input = ctx.input(|i| !i.events.is_empty() || !i.raw.dropped_files.is_empty());
        let hold = if cfg!(target_os = "macos") && self.last_input && !input {
            self.display_hold(ctx)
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
            // A key, click or scroll arriving meanwhile ends the wait: this
            // frame is drawn at once and the input in the next one, instead
            // of a refresh later (#751).
            text3_platform::wait_for_input(wait, awake_for(Instant::now(), self.last_user_input));
        }
        self.last_frame = Some(Instant::now());
        self.last_input = input;
        if ctx.input(|i| user_input(&i.events)) {
            self.last_user_input = self.last_frame;
        }
    }
}

/// Where the window is, for the display rate: its centre, the monitor's
/// size and its scale, rounded (a monitor change moves at least one).
pub(super) type HoldKey = [i32; 5];

/// How long a display rate is trusted: the rate of a display can change
/// without the window moving (display settings, another display mode).
pub(super) const RATE_MAX_AGE: Duration = Duration::from_secs(2);

/// Whether to ask the display rate again for a hold at `now`.
pub(super) fn ask_rate(cached: Option<(HoldKey, Instant)>, key: HoldKey, now: Instant) -> bool {
    match cached {
        Some((k, at)) => k != key || now.saturating_duration_since(at) >= RATE_MAX_AGE,
        None => true,
    }
}

impl super::Shell {
    /// [`hold_for`] the display under the window's centre, asked again
    /// when the window has moved or changed monitor, or after
    /// [`RATE_MAX_AGE`].
    fn display_hold(&mut self, ctx: &eframe::egui::Context) -> Duration {
        let (centre, monitor, ppp) = ctx.input(|i| {
            let v = i.viewport();
            (
                v.outer_rect.map(|r| r.center()),
                v.monitor_size,
                v.native_pixels_per_point,
            )
        });
        let Some(c) = centre else {
            return MIN_FRAME;
        };
        let m = monitor.unwrap_or_default();
        let key = [
            c.x.round() as i32,
            c.y.round() as i32,
            m.x.round() as i32,
            m.y.round() as i32,
            (ppp.unwrap_or(0.0) * 100.0).round() as i32,
        ];
        let now = Instant::now();
        if let Some((k, at, hold)) = self.display_hold
            && !ask_rate(Some((k, at)), key, now)
        {
            return hold;
        }
        let hold = hold_for(text3_platform::refresh_rate_at([
            f64::from(c.x),
            f64::from(c.y),
        ]));
        self.display_hold = Some((key, now, hold));
        hold
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_soon_after_an_input_keep_the_processor_awake() {
        let t = Instant::now();
        let ms = Duration::from_millis;
        assert_eq!(awake_for(t, None), Duration::ZERO);
        assert_eq!(awake_for(t, Some(t)), AWAKE);
        assert_eq!(awake_for(t + ms(99), Some(t)), AWAKE);
        assert_eq!(awake_for(t + ms(100), Some(t)), Duration::ZERO);
        const { assert!(AWAKE.as_micros() < MIN_FRAME.as_micros()) }
    }

    #[test]
    fn only_typing_clicking_and_scrolling_count_as_user_input() {
        use eframe::egui::{Event, Key, Modifiers, PointerButton, pos2, vec2};
        let key = |pressed| Event::Key {
            key: Key::A,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let click = |pressed| Event::PointerButton {
            pos: pos2(1.0, 1.0),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        assert!(!user_input(&[]));
        assert!(!user_input(&[
            Event::PointerMoved(pos2(1.0, 1.0)),
            Event::MouseMoved(vec2(1.0, 0.0)),
            Event::PointerGone,
            Event::WindowFocused(true),
            Event::ModifiersChanged(Modifiers::COMMAND),
            key(false),
            click(false),
        ]));
        assert!(user_input(&[key(true)]));
        assert!(user_input(&[Event::Text("a".into())]));
        assert!(user_input(&[
            Event::PointerMoved(pos2(1.0, 1.0)),
            click(true)
        ]));
        assert!(user_input(&[Event::MouseWheel {
            unit: eframe::egui::MouseWheelUnit::Line,
            delta: vec2(0.0, 1.0),
            phase: eframe::egui::TouchPhase::Move,
            source: eframe::egui::MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        }]));
        assert!(user_input(&[Event::Paste("x".into())]));
    }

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

    /// #492: egui's frame after a key waits one refresh of the window's
    /// display on macOS, so it does not replace the key's frame before it
    /// is shown; a second key is still drawn at once.
    #[test]
    fn the_frame_after_input_waits_a_refresh() {
        const AFTER_INPUT: Duration = Duration::from_micros(16_666);
        assert_eq!(hold_for(Some(60.0)), AFTER_INPUT);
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

    /// ProMotion (120 Hz) and unknown rates keep main's 8.3 ms, so events
    /// every 8 ms (trackpad scrolling, dragging) still draw at 120 Hz.
    #[test]
    fn the_hold_follows_the_display_rate() {
        assert_eq!(hold_for(Some(120.0)), MIN_FRAME);
        assert_eq!(hold_for(Some(144.0)), MIN_FRAME);
        assert_eq!(hold_for(None), MIN_FRAME);
        assert_eq!(hold_for(Some(0.0)), MIN_FRAME);
        assert_eq!(hold_for(Some(f64::NAN)), MIN_FRAME);
        assert_eq!(hold_for(Some(75.0)), Duration::from_micros(13_333));
        assert_eq!(hold_for(Some(30.0)), MAX_HOLD);
        let t = Instant::now();
        let soon = t + Duration::from_millis(2);
        assert_eq!(
            delay(soon, Some(t), true, false, hold_for(Some(120.0))),
            MIN_FRAME - Duration::from_millis(2),
            "120 Hz: as on main"
        );
    }

    /// The display rate is asked again when the window moves, changes
    /// monitor (size or scale) or the answer is older than 2 s.
    #[test]
    fn the_display_rate_is_asked_again_when_stale() {
        let t = Instant::now();
        let key = [100, 100, 2560, 1440, 200];
        assert!(ask_rate(None, key, t), "first time");
        let cached = Some((key, t));
        assert!(!ask_rate(cached, key, t + Duration::from_millis(500)));
        assert!(ask_rate(cached, key, t + RATE_MAX_AGE), "too old");
        assert!(ask_rate(cached, [101, 100, 2560, 1440, 200], t), "moved");
        assert!(
            ask_rate(cached, [100, 100, 1512, 982, 200], t),
            "other monitor"
        );
        assert!(
            ask_rate(cached, [100, 100, 2560, 1440, 100], t),
            "other scale"
        );
    }
}
