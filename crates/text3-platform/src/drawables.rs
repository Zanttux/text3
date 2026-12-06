//! macOS: give back the Metal drawable a window does not need while the
//! user is in another app or the window is out of sight (#326), and in
//! front once after start-up and after a long idle (#526).
//!
//! wgpu draws the window into a CAMetalLayer that keeps two drawables (one
//! queued frame). Once the window has drawn two frames, both stay allocated
//! for good: one is on screen, the other waits in the layer's pool for the
//! next frame. Each is the window's content size in pixels × 4 bytes,
//! 10 MiB for a window of 960 × 712 pt (content 960 × 680) at 2× and
//! 56 MiB for a full-screen window on a 5K-backed display.
//!
//! Setting the layer's `drawableSize` empties that pool. Setting it to 1 × 1
//! and straight back, in the same main-thread turn, therefore frees the
//! drawable that waits, while the one on screen stays where it is: the size
//! the window server sees never changes and nothing is drawn.
//!
//! The next frame then makes a new drawable, and on a ProMotion display that
//! frame reached the screen about a refresh later (measured in #326). So the
//! pool is only emptied while Text³ is not the active app or the window is
//! hidden: the window draws again when it comes back (focus, unminimize),
//! before the first key, and that frame pays for the new drawable instead.
//!
//! In front the pool is emptied only after a pause long enough that the
//! next key is not slower ([`in_front_due`], #526, D48): [`START_IDLE`]
//! after the last frame until the first such pause or the first input
//! since launch, and [`FOREGROUND_IDLE`] with no frame after that. Not
//! again until the window draws a new frame. A key 1.5 s or more after a
//! trim reached the screen as soon as without it; a key 0.2 s after one
//! was about 2 ms slower (p95 +18 ms on ProMotion). [`IN_FRONT`] turns
//! this off.
//!
//! One libdispatch timer on the main queue does the checks. A frame moves
//! it to one second after itself (at most every [`SLACK`]), so it fires
//! once per pause, not while frames keep coming; in front it is set once
//! more for the rest of the pause.
//!
//! Coming back draws a few frames within a few milliseconds. When the
//! second one asks for a drawable before the window server has let go of
//! the one that was on screen, the layer makes a second new one, and the
//! window server then kept the old one alive until the window drew again
//! (in about one of four returns in #326, +10 MiB over not trimming). So
//! the first check after a return asks the app for one more frame, which
//! lets the window server release it.
//!
//! The same can happen after a trim in front when the window then goes to
//! the background (two frames at once on switching away), and there no
//! frame comes to release it; the first trim in the background after one
//! in front therefore asks for one more frame too ([`away_after_front`]).

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{Message, msg_send};
use objc2_foundation::{NSArray, NSSize};

/// The app's window: its content view's address (0: any window) and what
/// asks the app for one more frame.
type App = (usize, Box<dyn Fn()>);

/// Whether the spare drawable is also freed while the window is in front
/// (#526, D48). `false` restores #326's rule: only while nobody works in
/// the window.
pub(crate) const IN_FRONT: bool = true;

/// How long a window in front goes without a frame before its spare
/// drawable is freed, once start-up is over (#526).
pub(crate) const FOREGROUND_IDLE: Duration = Duration::from_secs(30);

/// The same after start-up, until the first input or the first such
/// pause: the window keeps one drawable after start-up (#526). Below the
/// 5 s early reading of `scripts/measure-startup.py`, so that reading
/// does not land on the trim.
pub(crate) const START_IDLE: Duration = Duration::from_secs(4);

/// Whether a trim in front is followed by one more frame at the next
/// check, as after a return (see the module notes). Measured without it:
/// see D48.
pub(crate) const FOLLOW_UP_IN_FRONT: bool = false;

/// How early the timer may fire, and how far a frame must move it before
/// it is set again: frames move it at most every 50 ms, and a check up to
/// 50 ms early counts as on time.
pub(crate) const SLACK: Duration = Duration::from_millis(50);

thread_local! {
    /// When the window last drew and how long it must then stay idle.
    static LAST: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
    /// When the timer fires; `None` while it is not set.
    static ARMED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The timer (a dispatch source), made on the first frame.
    static TIMER: Cell<usize> = const { Cell::new(0) };
    /// Start-up is not over: nobody has typed or clicked since launch and
    /// no check has found a pause of [`START_IDLE`] yet.
    static START: Cell<bool> = const { Cell::new(true) };
    /// The app's window (its content view's address, 0 for any window)
    /// and what asks the app for one more frame; set on the first frame.
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// A layer was trimmed and no frame has been asked for since its
    /// window came back.
    static TRIMMED: Cell<bool> = const { Cell::new(false) };
    /// A layer was trimmed in front and no frame has been asked for since
    /// in the background.
    static FRONT_TRIMMED: Cell<bool> = const { Cell::new(false) };
}

#[allow(unsafe_code)]
unsafe extern "C" {
    // libdispatch, part of libSystem: the main queue and a timer source
    // with a plain function pointer as its handler (no blocks).
    static _dispatch_main_q: c_void;
    static _dispatch_source_type_timer: c_void;
    fn dispatch_time(when: u64, delta: i64) -> u64;
    fn dispatch_source_create(
        kind: *const c_void,
        handle: usize,
        mask: usize,
        queue: *const c_void,
    ) -> *mut c_void;
    fn dispatch_source_set_event_handler_f(
        source: *mut c_void,
        handler: extern "C" fn(*mut c_void),
    );
    fn dispatch_source_set_timer(source: *mut c_void, start: u64, interval: u64, leeway: u64);
    fn dispatch_resume(object: *mut c_void);
}

/// `DISPATCH_TIME_NOW`.
const NOW: u64 = 0;
/// `DISPATCH_TIME_FOREVER`: as the interval, the timer fires once.
const FOREVER: u64 = u64::MAX;

/// Called on every frame (main thread): after `idle` with no further call,
/// the spare drawable of the app's window is freed if nobody works in it,
/// and in front when [`in_front_due`] says so. `input` tells whether the
/// frame had input from the user (keys, clicks, scrolling; not pointer
/// moves or focus changes). `setup` gives that window's content view (an
/// address) and the function that asks the app for a frame; it is called
/// once.
pub(crate) fn frame_drawn(
    idle: Duration,
    input: bool,
    setup: impl FnOnce() -> (usize, Box<dyn Fn()>),
) {
    if objc2::MainThreadMarker::new().is_none() {
        return;
    }
    APP.with_borrow_mut(|app| {
        if app.is_none() {
            *app = Some(setup());
        }
    });
    if input {
        START.set(false);
    }
    let now = Instant::now();
    LAST.set(Some((now, idle)));
    if needs_arm(ARMED.get(), now + idle) {
        arm(now + idle);
    }
}

/// Whether the timer must be set again for `due` when it fires at `armed`
/// (`None`: not set): it is not set, it fires later (the long wait in
/// front), or more than [`SLACK`] early.
pub(crate) fn needs_arm(armed: Option<Instant>, due: Instant) -> bool {
    armed.is_none_or(|at| at > due || due.saturating_duration_since(at) > SLACK)
}

/// Sets the timer to fire at `at`, making it on first use.
fn arm(at: Instant) {
    let mut timer = TIMER.get() as *mut c_void;
    if timer.is_null() {
        // SAFETY: `_dispatch_source_type_timer` and `_dispatch_main_q` are
        // libdispatch's timer source type and main queue, which live as
        // long as the process. The source is made once and kept for the
        // process (never released); `check` has the expected C ABI and
        // runs on the main queue. A source starts suspended, so the timer
        // is set before it is resumed.
        #[allow(unsafe_code)]
        unsafe {
            timer = dispatch_source_create(
                &raw const _dispatch_source_type_timer,
                0,
                0,
                &raw const _dispatch_main_q,
            );
            if timer.is_null() {
                return;
            }
            dispatch_source_set_event_handler_f(timer, check);
            dispatch_source_set_timer(timer, FOREVER, FOREVER, 0);
            dispatch_resume(timer);
        }
        TIMER.set(timer as usize);
    }
    ARMED.set(Some(at));
    let after = at.saturating_duration_since(Instant::now());
    let nanos = i64::try_from(after.as_nanos()).unwrap_or(i64::MAX);
    let leeway = u64::try_from(SLACK.as_nanos()).unwrap_or(0);
    // SAFETY: `timer` is the live timer source made above; setting it
    // again replaces the earlier time, so only one is ever pending.
    #[allow(unsafe_code)]
    unsafe {
        dispatch_source_set_timer(timer, dispatch_time(NOW, nanos), FOREVER, leeway);
    }
}

/// The timer's handler; the main queue runs it on the main thread.
extern "C" fn check(_: *mut c_void) {
    ARMED.set(None);
    let Some((last, idle)) = LAST.get() else {
        return;
    };
    let now = Instant::now();
    if let Some(left) = wait_left(now, last, idle) {
        arm(now + left);
        return;
    }
    let since = now.saturating_duration_since(last);
    let start = START.get();
    let in_front = in_front_due(start, since);
    // Start-up is over at its first long pause, so frames without input
    // (the pointer over the window) do not keep the short wait alive.
    let start = start_goes_on(start, since);
    START.set(start);
    // The main queue drains no autorelease pool of its own for a plain
    // function; the AppKit and Core Animation objects the check touches go
    // with this one.
    let in_use = objc2::rc::autoreleasepool(|_| look_after_windows(in_front));
    match long_wait_left(in_use, start, since) {
        Some(left) => arm(now + left),
        None => LAST.set(None),
    }
}

/// Whether start-up is still on after a check `since` the last frame: it
/// ends at the first pause of [`START_IDLE`].
pub(crate) fn start_goes_on(start: bool, since: Duration) -> bool {
    start && since + SLACK < START_IDLE
}

/// How much longer to wait before trimming, `None` when it is due (up to
/// [`SLACK`] early counts as due).
pub(crate) fn wait_left(now: Instant, last: Instant, idle: Duration) -> Option<Duration> {
    let left = idle.saturating_sub(now.saturating_duration_since(last));
    (left > SLACK).then_some(left)
}

/// How long a window in front goes without a frame before its spare
/// drawable is freed: [`START_IDLE`] during start-up, then
/// [`FOREGROUND_IDLE`].
pub(crate) fn front_idle(start: bool) -> Duration {
    if start { START_IDLE } else { FOREGROUND_IDLE }
}

/// Whether to free the spare drawable of a window in front too, at a check
/// `since` after the last frame (up to [`SLACK`] early counts).
pub(crate) fn in_front_due(start: bool, since: Duration) -> bool {
    IN_FRONT && since + SLACK >= front_idle(start)
}

/// After a check `since` the last frame that left `in_use` Metal layers in
/// windows in use untrimmed: how long until the check for the trim in
/// front. `None` when nothing is left to trim until the next frame.
pub(crate) fn long_wait_left(in_use: usize, start: bool, since: Duration) -> Option<Duration> {
    if !IN_FRONT || in_use == 0 {
        return None;
    }
    front_idle(start)
        .checked_sub(since)
        .filter(|left| *left > SLACK)
}

/// `NSWindowOcclusionStateVisible`.
const VISIBLE: usize = 1 << 1;

/// Whether nobody works in a window: another app is active, or the window
/// is minimized, on another Space or covered.
pub(crate) fn unused(app_active: bool, occlusion: usize) -> bool {
    !app_active || occlusion & VISIBLE == 0
}

/// Trims the Metal layers of the app's window if nobody works in it (or
/// `in_front`: also when somebody might), and after a return asks for one
/// more frame (see the module notes). Returns how many Metal layers in a
/// window in use were left as they were.
fn look_after_windows(in_front: bool) -> usize {
    let (unused, front, in_use) = trim_windows(in_front);
    // A trim in front is followed by the next key's frames, not by a frame
    // of its own (D48).
    let trimmed = if FOLLOW_UP_IN_FRONT {
        unused + front
    } else {
        unused
    };
    let (pending, redraw) = follow_up(trimmed, in_use, TRIMMED.get());
    TRIMMED.set(pending);
    let (front_pending, redraw_away) = away_after_front(front, unused, FRONT_TRIMMED.get());
    FRONT_TRIMMED.set(front_pending);
    if redraw || redraw_away {
        APP.with_borrow(|app| app.as_ref().map(|(_, redraw)| redraw()));
    }
    in_use
}

/// After a check that trimmed `trimmed` layers and found `in_use` in
/// windows in use, with a trim not yet followed up (`pending`): whether
/// one still is, and whether to ask for a frame now. The frame is asked
/// for once, at the first check that trims nothing while a window is in
/// use again.
pub(crate) fn follow_up(trimmed: usize, in_use: usize, pending: bool) -> (bool, bool) {
    if trimmed > 0 {
        (true, false)
    } else if in_use > 0 && pending {
        (false, true)
    } else {
        (pending, false)
    }
}

/// After a check that trimmed `front` layers in front and `unused` in a
/// window nobody works in, with a trim in front not yet followed up
/// (`pending`): whether one still is, and whether to ask for a frame now.
/// The frames after a trim in front (switching away draws two at once)
/// can make a drawable while the window server still holds the one that
/// was on screen, and it keeps that one until the window draws again,
/// which in the background it does not: 30 MiB after 1 of 3 switches
/// following the start-up trim (#526). So the first trim in the
/// background after one in front asks for one frame, and the next check
/// trims again.
pub(crate) fn away_after_front(front: usize, unused: usize, pending: bool) -> (bool, bool) {
    if front > 0 {
        (true, false)
    } else if unused > 0 && pending {
        (false, true)
    } else {
        (pending, false)
    }
}

/// Trims the Metal layers of the app's window (the one whose content view
/// `frame_drawn`'s setup gave) if nobody works in it: another app is
/// active, or it is hidden; with `in_front`, also when it is in use.
/// Returns how many Metal layers were trimmed in a window nobody works in,
/// how many in a window in use, and how many in a window in use were left
/// as they were.
fn trim_windows(in_front: bool) -> (usize, usize, usize) {
    let (mut unused_trimmed, mut front_trimmed, mut in_use) = (0, 0, 0);
    let Some(app_cls) = AnyClass::get(c"NSApplication") else {
        return (0, 0, 0);
    };
    // SAFETY: `+[NSApplication sharedApplication]` returns the app object
    // (created by the window library) and `windows` its NSArray of
    // NSWindow; both are main-thread calls and `check` runs on the main
    // queue.
    #[allow(unsafe_code)]
    let (active, windows): (bool, Option<Retained<NSArray<AnyObject>>>) = unsafe {
        let app: Option<Retained<AnyObject>> = msg_send![app_cls, sharedApplication];
        match app {
            Some(app) => (msg_send![&*app, isActive], msg_send![&*app, windows]),
            None => return (0, 0, 0),
        }
    };
    let ours = APP.with_borrow(|app| app.as_ref().map_or(0, |(view, _)| *view));
    for window in windows.iter().flat_map(|w| w.iter()) {
        // SAFETY: `contentView` is an NSView (or nil) on the main thread.
        #[allow(unsafe_code)]
        let view: Option<Retained<AnyObject>> = unsafe { msg_send![&*window, contentView] };
        let Some(view) = view else {
            continue;
        };
        if !is_ours(ours, std::ptr::from_ref::<AnyObject>(&view) as usize) {
            continue;
        }
        // SAFETY: `occlusionState` is an NSUInteger bit set of NSWindow.
        #[allow(unsafe_code)]
        let occlusion: usize = unsafe { msg_send![&*window, occlusionState] };
        // SAFETY: `layer` is the view's CALayer (or nil), main thread.
        #[allow(unsafe_code)]
        let layer: Option<Retained<AnyObject>> = unsafe { msg_send![&*view, layer] };
        let Some(layer) = layer else {
            continue;
        };
        let mut metal = Vec::new();
        metal_layers(&layer, 2, &mut metal);
        if unused(active, occlusion) {
            metal.iter().for_each(|l| trim_layer(l));
            unused_trimmed += metal.len();
        } else if in_front {
            metal.iter().for_each(|l| trim_layer(l));
            front_trimmed += metal.len();
        } else {
            in_use += metal.len();
        }
    }
    (unused_trimmed, front_trimmed, in_use)
}

/// Whether a window whose content view is at `view` is the app's window,
/// which `ours` gives (0: any window is).
pub(crate) fn is_ours(ours: usize, view: usize) -> bool {
    ours == 0 || ours == view
}

/// Collects `layer` if it is a CAMetalLayer, else the CAMetalLayers among
/// its sublayers down to `depth` levels (wgpu puts its layer below the
/// view's own).
fn metal_layers(layer: &AnyObject, depth: u32, out: &mut Vec<Retained<AnyObject>>) {
    if is_metal_layer(layer) {
        out.push(layer.retain());
        return;
    }
    if depth == 0 {
        return;
    }
    // SAFETY: `sublayers` is an NSArray of CALayer or nil.
    #[allow(unsafe_code)]
    let subs: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![layer, sublayers] };
    for sub in subs.iter().flat_map(|s| s.iter()) {
        metal_layers(&sub, depth - 1, out);
    }
}

fn is_metal_layer(layer: &AnyObject) -> bool {
    let Some(cls) = AnyClass::get(c"CAMetalLayer") else {
        return false;
    };
    // SAFETY: `isKindOfClass:` takes a class and returns a BOOL.
    #[allow(unsafe_code)]
    unsafe {
        msg_send![layer, isKindOfClass: cls]
    }
}

/// Empties the drawable pool of a CAMetalLayer and leaves its size as it
/// was. The drawable on screen is kept.
pub(crate) fn trim_layer(layer: &AnyObject) {
    // SAFETY: `layer` is a CAMetalLayer (checked by the callers);
    // `drawableSize` is a CGSize property, read and written on the main
    // thread. Both writes happen in the same Core Animation transaction,
    // so the window server only ever sees the original size.
    #[allow(unsafe_code)]
    unsafe {
        let size: NSSize = msg_send![layer, drawableSize];
        if size.width < 1.0 || size.height < 1.0 {
            return;
        }
        let _: () = msg_send![layer, setDrawableSize: NSSize::new(1.0, 1.0)];
        let _: () = msg_send![layer, setDrawableSize: size];
    }
}

// The app has QuartzCore through wgpu; the tests load it themselves.
#[cfg(test)]
#[allow(unsafe_code)]
#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trim_waits_for_the_whole_idle_time() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let idle = Duration::from_secs(2);
        assert_eq!(wait_left(t0, t0, idle), Some(idle));
        assert_eq!(wait_left(t0 + ms(500), t0, idle), Some(ms(1500)));
        assert_eq!(wait_left(t0 + idle, t0, idle), None);
        assert_eq!(wait_left(t0 + Duration::from_secs(9), t0, idle), None);
        // The timer may fire up to `SLACK` early.
        assert_eq!(wait_left(t0 + idle - SLACK, t0, idle), None);
        assert_eq!(
            wait_left(t0 + idle - SLACK - ms(1), t0, idle),
            Some(SLACK + ms(1))
        );
        // A clock that seems to go back never trims early.
        assert_eq!(wait_left(t0, t0 + Duration::from_secs(1), idle), Some(idle));
    }

    #[test]
    fn only_windows_nobody_works_in_are_trimmed() {
        assert!(!unused(true, VISIBLE));
        assert!(unused(false, VISIBLE));
        assert!(unused(true, 0));
        assert!(unused(false, 0));
        // Other bits of the state do not count.
        assert!(!unused(true, VISIBLE | 1));
        assert!(unused(true, 1));
    }

    /// A CAMetalLayer with no device, `width` × `height` pixels.
    fn metal_layer(width: f64, height: f64) -> Retained<AnyObject> {
        let cls = AnyClass::get(c"CAMetalLayer").expect("QuartzCore is linked");
        // SAFETY: `+new` makes a CAMetalLayer with no device; only its
        // `drawableSize` is used.
        #[allow(unsafe_code)]
        let layer: Retained<AnyObject> = unsafe { msg_send![cls, new] };
        // SAFETY: as in `trim_layer`.
        #[allow(unsafe_code)]
        unsafe {
            let _: () = msg_send![&*layer, setDrawableSize: NSSize::new(width, height)];
        }
        layer
    }

    #[test]
    fn a_trimmed_layer_keeps_its_size() {
        let layer = metal_layer(1920.0, 1360.0);
        assert!(is_metal_layer(&layer));
        trim_layer(&layer);
        // SAFETY: as in `trim_layer`.
        #[allow(unsafe_code)]
        let size: NSSize = unsafe { msg_send![&*layer, drawableSize] };
        assert_eq!((size.width, size.height), (1920.0, 1360.0));
    }

    #[test]
    fn wgpus_layer_is_found_below_the_views_own() {
        let metal = metal_layer(8.0, 8.0);
        let cls = AnyClass::get(c"CALayer").expect("QuartzCore is linked");
        // SAFETY: `+new` makes a plain CALayer; `addSublayer:` takes a
        // CALayer, which a CAMetalLayer is.
        #[allow(unsafe_code)]
        let host: Retained<AnyObject> = unsafe {
            let host: Retained<AnyObject> = msg_send![cls, new];
            let _: () = msg_send![&*host, addSublayer: &*metal];
            host
        };
        let mut found = Vec::new();
        metal_layers(&host, 2, &mut found);
        assert_eq!(found.len(), 1);
        assert!(std::ptr::eq(&*found[0], &*metal));
        found.clear();
        metal_layers(&host, 0, &mut found);
        assert!(found.is_empty());
    }

    #[test]
    fn only_the_apps_own_window_is_looked_after() {
        assert!(is_ours(0x1000, 0x1000));
        assert!(!is_ours(0x1000, 0x2000));
        // Not known: every window counts.
        assert!(is_ours(0, 0x2000));
    }

    #[test]
    fn one_frame_is_asked_for_after_a_return() {
        // Nothing trimmed yet: nothing to do.
        assert_eq!(follow_up(0, 1, false), (false, false));
        // A trim while away.
        assert_eq!(follow_up(1, 0, false), (true, false));
        // Still away, or another trim: still pending.
        assert_eq!(follow_up(0, 0, true), (true, false));
        assert_eq!(follow_up(1, 0, true), (true, false));
        // Back: one frame, once.
        assert_eq!(follow_up(0, 1, true), (false, true));
        assert_eq!(follow_up(0, 1, false), (false, false));
        // A hidden window trimmed while another is in use waits for the
        // check after it comes back.
        assert_eq!(follow_up(1, 1, false), (true, false));
    }

    #[test]
    fn one_frame_is_asked_for_in_the_background_after_a_trim_in_front() {
        // Nothing trimmed in front: nothing to do.
        assert_eq!(away_after_front(0, 1, false), (false, false));
        // A trim in front, then checks in front: still pending.
        assert_eq!(away_after_front(1, 0, false), (true, false));
        assert_eq!(away_after_front(0, 0, true), (true, false));
        // The first trim in the background: one frame, once.
        assert_eq!(away_after_front(0, 1, true), (false, true));
        assert_eq!(away_after_front(0, 1, false), (false, false));
    }

    #[test]
    fn in_front_after_a_pause_long_enough_that_the_next_key_is_not_slower() {
        let s = Duration::from_secs;
        let ms = Duration::from_millis;
        // Start-up: once it has been still for a few seconds.
        assert!(!in_front_due(true, s(1)));
        assert!(!in_front_due(true, START_IDLE - SLACK - ms(1)));
        assert!(in_front_due(true, START_IDLE));
        // Afterwards: only after the long idle.
        assert!(!in_front_due(false, START_IDLE));
        assert!(!in_front_due(false, FOREGROUND_IDLE - SLACK - ms(1)));
        assert!(in_front_due(false, FOREGROUND_IDLE));
        assert!(in_front_due(false, s(600)));
    }

    #[test]
    fn start_up_ends_at_its_first_long_pause() {
        let s = Duration::from_secs;
        // Frames less than `START_IDLE` apart (the pointer over the
        // window) keep it on.
        assert!(start_goes_on(true, s(1)));
        assert!(start_goes_on(true, s(3)));
        // The first long pause ends it, and it never comes back.
        assert!(!start_goes_on(true, START_IDLE));
        assert!(!start_goes_on(false, s(1)));
    }

    #[test]
    fn a_window_left_in_use_is_checked_again_when_the_pause_is_long_enough() {
        let s = Duration::from_secs;
        // Nothing left in use (trimmed, or no window): not again until
        // a new frame.
        assert_eq!(long_wait_left(0, true, s(1)), None);
        assert_eq!(long_wait_left(0, false, s(1)), None);
        assert_eq!(long_wait_left(0, false, s(40)), None);
        // In front and untrimmed: the rest of the pause.
        assert_eq!(long_wait_left(1, true, s(1)), Some(START_IDLE - s(1)));
        assert_eq!(long_wait_left(1, false, s(1)), Some(FOREGROUND_IDLE - s(1)));
        assert_eq!(long_wait_left(1, false, FOREGROUND_IDLE), None);
        assert_eq!(long_wait_left(1, false, FOREGROUND_IDLE - SLACK), None);
    }

    #[test]
    fn one_timer_follows_the_frames() {
        let t0 = Instant::now();
        let s = Duration::from_secs;
        let ms = Duration::from_millis;
        // Not set.
        assert!(needs_arm(None, t0 + s(1)));
        // Set for the long wait in front: a frame brings it forward.
        assert!(needs_arm(Some(t0 + s(29)), t0 + s(1)));
        // Frames move it on, at most every `SLACK`.
        assert!(!needs_arm(Some(t0 + s(1)), t0 + s(1)));
        assert!(!needs_arm(Some(t0 + s(1)), t0 + s(1) + SLACK));
        assert!(needs_arm(Some(t0 + s(1)), t0 + s(1) + SLACK + ms(1)));
    }

    #[test]
    fn in_front_can_be_turned_off_in_one_place() {
        // D48's reversal: `IN_FRONT` false and neither the trim in front
        // nor its later check happens.
        assert_eq!(in_front_due(false, FOREGROUND_IDLE), IN_FRONT);
        assert_eq!(
            long_wait_left(1, false, Duration::from_secs(1)).is_some(),
            IN_FRONT
        );
    }

    #[test]
    fn off_the_main_thread_nothing_is_set() {
        // The test harness runs tests on worker threads.
        std::thread::spawn(|| {
            frame_drawn(Duration::from_millis(1), true, || (0, Box::new(|| ())));
            assert!(ARMED.get().is_none());
            assert_eq!(TIMER.get(), 0);
            assert!(START.get());
            assert!(LAST.get().is_none());
            assert!(APP.with_borrow(Option::is_none));
        })
        .join()
        .unwrap();
    }
}
