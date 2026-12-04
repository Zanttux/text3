//! macOS: give back the Metal drawable a window does not need while the
//! user is in another app or the window is out of sight (#326).
//!
//! wgpu draws the window into a CAMetalLayer that keeps two drawables (one
//! queued frame). Once the window has drawn two frames, both stay allocated
//! for good: one is on screen, the other waits in the layer's pool for the
//! next frame. Each is the window's size in pixels × 4 bytes, 10 MiB for a
//! 960 × 680 pt window at 2× and 56 MiB for a full-screen window on a
//! 5K-backed display.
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

use std::cell::Cell;
use std::ffi::c_void;
use std::time::{Duration, Instant};

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSArray, NSSize};

thread_local! {
    /// When the window last drew and how long it must then stay idle.
    static LAST: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
    /// A check is queued on the main queue.
    static QUEUED: Cell<bool> = const { Cell::new(false) };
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
/// the spare drawables of windows nobody works in are freed.
pub(crate) fn frame_drawn(idle: Duration) {
    if objc2::MainThreadMarker::new().is_none() {
        return;
    }
    LAST.set(Some((Instant::now(), idle)));
    if !QUEUED.get() {
        queue(idle);
    }
}

fn queue(after: Duration) {
    QUEUED.set(true);
    let nanos = i64::try_from(after.as_nanos()).unwrap_or(i64::MAX);
    // SAFETY: `_dispatch_main_q` is libdispatch's main queue object, which
    // lives as long as the process; `dispatch_time` only computes a time.
    // The context is unused (null) and `check` has the expected C ABI.
    #[allow(unsafe_code)]
    unsafe {
        dispatch_after_f(
            dispatch_time(NOW, nanos),
            &raw const _dispatch_main_q,
            std::ptr::null_mut(),
            check,
        );
    }
}

/// The main queue runs this on the main thread.
extern "C" fn check(_: *mut c_void) {
    QUEUED.set(false);
    let Some((last, idle)) = LAST.get() else {
        return;
    };
    match wait_left(Instant::now(), last, idle) {
        Some(left) => queue(left),
        None => {
            LAST.set(None);
            trim_windows();
        }
    }
}

/// How much longer to wait before trimming, `None` when it is due.
pub(crate) fn wait_left(now: Instant, last: Instant, idle: Duration) -> Option<Duration> {
    let left = idle.saturating_sub(now.saturating_duration_since(last));
    (!left.is_zero()).then_some(left)
}

/// `NSWindowOcclusionStateVisible`.
const VISIBLE: usize = 1 << 1;

/// Whether nobody works in a window: another app is active, or the window
/// is minimized, on another Space or covered.
pub(crate) fn unused(app_active: bool, occlusion: usize) -> bool {
    !app_active || occlusion & VISIBLE == 0
}

/// Trims the Metal layers of the app's windows that nobody works in: all of
/// them while another app is active, else the hidden ones. Returns how
/// many layers were trimmed.
fn trim_windows() -> usize {
    let Some(app_cls) = AnyClass::get(c"NSApplication") else {
        return 0;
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
            None => return 0,
        }
    };
    let mut n = 0;
    for window in windows.iter().flat_map(|w| w.iter()) {
        // SAFETY: `occlusionState` is an NSUInteger bit set of NSWindow.
        #[allow(unsafe_code)]
        let occlusion: usize = unsafe { msg_send![&*window, occlusionState] };
        if !unused(active, occlusion) {
            continue;
        }
        // SAFETY: `contentView` is an NSView (or nil) and `layer` its
        // CALayer (or nil) on the main thread.
        #[allow(unsafe_code)]
        let layer: Option<Retained<AnyObject>> = unsafe {
            let view: Option<Retained<AnyObject>> = msg_send![&*window, contentView];
            match view {
                Some(view) => msg_send![&*view, layer],
                None => None,
            }
        };
        if let Some(layer) = layer {
            n += trim_tree(&layer, 2);
        }
    }
    n
}

/// Trims `layer` if it is a CAMetalLayer, else its sublayers down to
/// `depth` levels (wgpu puts its layer below the view's own).
fn trim_tree(layer: &AnyObject, depth: u32) -> usize {
    if is_metal_layer(layer) {
        trim_layer(layer);
        return 1;
    }
    if depth == 0 {
        return 0;
    }
    // SAFETY: `sublayers` is an NSArray of CALayer or nil.
    #[allow(unsafe_code)]
    let subs: Option<Retained<NSArray<AnyObject>>> = unsafe { msg_send![layer, sublayers] };
    subs.iter()
        .flat_map(|s| s.iter())
        .map(|s| trim_tree(&s, depth - 1))
        .sum()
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

    #[test]
    fn a_trimmed_layer_keeps_its_size() {
        let cls = AnyClass::get(c"CAMetalLayer").expect("QuartzCore is linked");
        // SAFETY: `+new` makes a CAMetalLayer with no device; only its
        // `drawableSize` is used.
        #[allow(unsafe_code)]
        let layer: Retained<AnyObject> = unsafe { msg_send![cls, new] };
        let size = NSSize::new(1920.0, 1360.0);
        // SAFETY: as in `trim_layer`.
        #[allow(unsafe_code)]
        unsafe {
            let _: () = msg_send![&*layer, setDrawableSize: size];
        }
        assert!(is_metal_layer(&layer));
        assert_eq!(trim_tree(&layer, 2), 1);
        // SAFETY: as in `trim_layer`.
        #[allow(unsafe_code)]
        let after: NSSize = unsafe { msg_send![&*layer, drawableSize] };
        assert_eq!((after.width, after.height), (1920.0, 1360.0));
    }

    #[test]
    fn off_the_main_thread_nothing_is_queued() {
        // The test harness runs tests on worker threads.
        std::thread::spawn(|| {
            frame_drawn(Duration::from_millis(1));
            assert!(!QUEUED.get());
            assert!(LAST.get().is_none());
        })
        .join()
        .unwrap();
    }
}
