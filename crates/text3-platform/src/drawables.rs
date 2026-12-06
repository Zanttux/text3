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
//! In front the pool is emptied only when the first key after it is not
//! slower ([`in_front_due`], #526): [`START_IDLE`] after the last frame as
//! long as nobody has typed or clicked since launch, and after
//! [`FOREGROUND_IDLE`] with no frame later on. Not again until the window
//! draws a new frame. A key 1.5 s or more after a trim reached the screen
//! as soon as without it; a key 0.2 s after one was about 2 ms slower
//! (p95 +18 ms on ProMotion), so the trim waits for a longer pause (#526).
//!
//! Coming back draws a few frames within a few milliseconds. When the
//! second one asks for a drawable before the window server has let go of
//! the one that was on screen, the layer makes a second new one, and the
//! window server then kept the old one alive until the window drew again
//! (in about one of four returns in #326, +10 MiB over not trimming). So
//! the first check after a return asks the app for one more frame, which
//! lets the window server release it.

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

/// How long a window in front goes without a frame before its spare
/// drawable is freed, once somebody has typed or clicked (#526).
pub(crate) const FOREGROUND_IDLE: Duration = Duration::from_secs(30);

/// The same before anybody has typed or clicked since launch: the window
/// keeps one drawable after start-up (#526).
pub(crate) const START_IDLE: Duration = Duration::from_secs(5);

thread_local! {
    /// When the window last drew and how long it must then stay idle.
    static LAST: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
    /// When the queued check runs and its token; `None` when none is
    /// queued. A check whose token is not the latest one does nothing.
    static QUEUED: Cell<Option<(Instant, usize)>> = const { Cell::new(None) };
    /// The token of the last check queued.
    static TOKEN: Cell<usize> = const { Cell::new(0) };
    /// Somebody typed, clicked or scrolled since launch.
    static INPUT: Cell<bool> = const { Cell::new(false) };
    /// The app's window (its content view's address, 0 for any window)
    /// and what asks the app for one more frame; set on the first frame.
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    /// A layer was trimmed and no frame has been asked for since its
    /// window came back.
    static TRIMMED: Cell<bool> = const { Cell::new(false) };
}

#[allow(unsafe_code)]
unsafe extern "C" {
    // libdispatch, part of libSystem: the main queue and a delayed call
    // with a plain function pointer (no blocks).
    static _dispatch_main_q: c_void;
    fn dispatch_time(when: u64, delta: i64) -> u64;
    fn dispatch_after_f(
        when: u64,
        queue: *const c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
}

/// `DISPATCH_TIME_NOW`.
const NOW: u64 = 0;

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
        INPUT.set(true);
    }
    let now = Instant::now();
    LAST.set(Some((now, idle)));
    if needs_queue(QUEUED.get().map(|(at, _)| at), now + idle) {
        queue(idle);
    }
}

/// Whether a check must be queued for `due` when the one queued (if any)
/// runs at `queued`: none is, or it runs later (the long wait in front).
pub(crate) fn needs_queue(queued: Option<Instant>, due: Instant) -> bool {
    queued.is_none_or(|at| at > due)
}

fn queue(after: Duration) {
    let token = TOKEN.get().wrapping_add(1);
    TOKEN.set(token);
    QUEUED.set(Some((Instant::now() + after, token)));
    let nanos = i64::try_from(after.as_nanos()).unwrap_or(i64::MAX);
    // SAFETY: `_dispatch_main_q` is libdispatch's main queue object, which
    // lives as long as the process; `dispatch_time` only computes a time.
    // The context carries the token as a plain number (never dereferenced)
    // and `check` has the expected C ABI.
    #[allow(unsafe_code)]
    unsafe {
        dispatch_after_f(
            dispatch_time(NOW, nanos),
            &raw const _dispatch_main_q,
            std::ptr::without_provenance_mut(token),
            check,
        );
    }
}

/// The main queue runs this on the main thread.
extern "C" fn check(token: *mut c_void) {
    // A check replaced by a sooner one does nothing.
    if QUEUED.get().map(|(_, t)| t) != Some(token.addr()) {
        return;
    }
    QUEUED.set(None);
    let Some((last, idle)) = LAST.get() else {
        return;
    };
    let now = Instant::now();
    if let Some(left) = wait_left(now, last, idle) {
        queue(left);
        return;
    }
    let since = now.saturating_duration_since(last);
    let input = INPUT.get();
    let in_front = in_front_due(input, since);
    // The main queue drains no autorelease pool of its own for a plain
    // function; the AppKit and Core Animation objects the check touches go
    // with this one.
    let in_use = objc2::rc::autoreleasepool(|_| look_after_windows(in_front));
    match long_wait_left(in_use, input, since) {
        Some(left) => queue(left),
        None => LAST.set(None),
    }
}

/// How much longer to wait before trimming, `None` when it is due.
pub(crate) fn wait_left(now: Instant, last: Instant, idle: Duration) -> Option<Duration> {
    let left = idle.saturating_sub(now.saturating_duration_since(last));
    (!left.is_zero()).then_some(left)
}

/// How long a window in front goes without a frame before its spare
/// drawable is freed: [`START_IDLE`] until somebody gives input after
/// launch, then [`FOREGROUND_IDLE`].
pub(crate) fn front_idle(input_since_launch: bool) -> Duration {
    if input_since_launch {
        FOREGROUND_IDLE
    } else {
        START_IDLE
    }
}

/// Whether to free the spare drawable of a window in front too, at a check
/// `since` after the last frame.
pub(crate) fn in_front_due(input_since_launch: bool, since: Duration) -> bool {
    since >= front_idle(input_since_launch)
}

/// After a check `since` the last frame that left `in_use` Metal layers in
/// windows in use untrimmed: how long until the check for the trim in
/// front. `None` when nothing is left to trim until the next frame.
pub(crate) fn long_wait_left(
    in_use: usize,
    input_since_launch: bool,
    since: Duration,
) -> Option<Duration> {
    if in_use == 0 {
        return None;
    }
    front_idle(input_since_launch)
        .checked_sub(since)
        .filter(|left| !left.is_zero())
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
    let (trimmed, in_use) = trim_windows(in_front);
    let (pending, redraw) = follow_up(trimmed, in_use, TRIMMED.get());
    TRIMMED.set(pending);
    if redraw {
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

/// Trims the Metal layers of the app's window (the one whose content view
/// `frame_drawn`'s setup gave) if nobody works in it: another app is
/// active, or it is hidden; with `in_front`, also when it is in use.
/// Returns how many Metal layers were trimmed and how many are in a window
/// in use and were left as they were.
fn trim_windows(in_front: bool) -> (usize, usize) {
    let (mut trimmed, mut in_use) = (0, 0);
    let Some(app_cls) = AnyClass::get(c"NSApplication") else {
        return (0, 0);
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
            None => return (0, 0),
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
        if in_front || unused(active, occlusion) {
            metal.iter().for_each(|l| trim_layer(l));
            trimmed += metal.len();
        } else {
            in_use += metal.len();
        }
    }
    (trimmed, in_use)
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
        let idle = Duration::from_secs(2);
        assert_eq!(wait_left(t0, t0, idle), Some(idle));
        assert_eq!(
            wait_left(t0 + Duration::from_millis(500), t0, idle),
            Some(Duration::from_millis(1500))
        );
        assert_eq!(wait_left(t0 + idle, t0, idle), None);
        assert_eq!(wait_left(t0 + Duration::from_secs(9), t0, idle), None);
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
    fn in_front_after_a_pause_long_enough_that_the_next_key_is_not_slower() {
        let s = Duration::from_secs;
        let ms = Duration::from_millis;
        // Nobody has typed or clicked since launch: once start-up has
        // been still for a few seconds.
        assert!(!in_front_due(false, s(1)));
        assert!(!in_front_due(false, START_IDLE - ms(1)));
        assert!(in_front_due(false, START_IDLE));
        // Somebody has: only after the long idle.
        assert!(!in_front_due(true, START_IDLE));
        assert!(!in_front_due(true, FOREGROUND_IDLE - ms(1)));
        assert!(in_front_due(true, FOREGROUND_IDLE));
        assert!(in_front_due(true, s(600)));
    }

    #[test]
    fn a_window_left_in_use_is_checked_again_when_the_pause_is_long_enough() {
        let s = Duration::from_secs;
        // Nothing left in use (trimmed, or no window): not again until
        // a new frame.
        assert_eq!(long_wait_left(0, false, s(1)), None);
        assert_eq!(long_wait_left(0, true, s(1)), None);
        assert_eq!(long_wait_left(0, true, s(40)), None);
        // In front and untrimmed: the rest of the pause.
        assert_eq!(long_wait_left(1, false, s(1)), Some(START_IDLE - s(1)));
        assert_eq!(long_wait_left(1, true, s(1)), Some(FOREGROUND_IDLE - s(1)));
        assert_eq!(long_wait_left(1, true, FOREGROUND_IDLE), None);
    }

    #[test]
    fn a_frame_brings_a_long_check_forward() {
        let t0 = Instant::now();
        let s = Duration::from_secs;
        // Nothing queued.
        assert!(needs_queue(None, t0 + s(1)));
        // The long-idle check would come later than the 1 s one.
        assert!(needs_queue(Some(t0 + s(29)), t0 + s(1)));
        // A 1 s check already queued comes soon enough.
        assert!(!needs_queue(
            Some(t0 + Duration::from_millis(400)),
            t0 + s(1)
        ));
        assert!(!needs_queue(Some(t0 + s(1)), t0 + s(1)));
    }

    #[test]
    fn off_the_main_thread_nothing_is_queued() {
        // The test harness runs tests on worker threads.
        std::thread::spawn(|| {
            frame_drawn(Duration::from_millis(1), true, || (0, Box::new(|| ())));
            assert!(QUEUED.get().is_none());
            assert!(!INPUT.get());
            assert!(LAST.get().is_none());
            assert!(APP.with_borrow(Option::is_none));
        })
        .join()
        .unwrap();
    }
}
