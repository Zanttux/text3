//! The module has 64 MiB in all. The worst texts at the input limit are run
//! here with every byte of the heap counted. One test only: the counter is
//! the process's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use sql_format::glue::respond;

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator unchanged; only sizes are
// counted beside it. `realloc` keeps its default, which holds both blocks at
// once, as a module's allocator may have to.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let held = HELD.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(held, Ordering::Relaxed);
        // SAFETY: the caller's layout.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: `at` came from `alloc` above with this layout.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn the_worst_texts_at_the_limit_fit() {
    const LIMIT: usize = 1 << 20;
    // Every reading is made when all of these are present.
    let all = "select 1 #\n--x\n/* */ '\\a' [b]\n";
    let fill = |unit: &str| {
        let mut text = all.to_string();
        while text.len() + unit.len() <= LIMIT {
            text.push_str(unit);
        }
        text
    };
    for unit in [
        "(",
        "a,",
        "a ",
        "(select ",
        "case ",
        "a\n",
        "1;",
        "((select a,",
        ",(select\n",
    ] {
        let text = fill(unit);
        let before = HELD.load(Ordering::Relaxed);
        PEAK.store(before, Ordering::Relaxed);
        let answer = respond(1, text.as_bytes(), b"tab_width=16\nline_ending=crlf\n");
        // The text the host wrote counts too.
        let peak = PEAK.load(Ordering::Relaxed) - before + text.len();
        assert!(answer.len() > 1, "{unit:?}");
        assert!(peak < 48 << 20, "{unit:?}: {} MiB", peak >> 20);
    }
}
