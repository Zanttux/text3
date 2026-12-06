//! Giving freed memory back to the system (#577).
//!
//! After a large free (a document's syntax trees dropped, a tab's analysis
//! evicted), the C allocator keeps the freed pages for reuse:
//!
//! - Linux (glibc): resident memory stays at its peak until the process
//!   exits or `malloc_trim` is called. [`release_free_memory`] calls
//!   `malloc_trim(0)`, which also returns free pages in the middle of the
//!   heap.
//! - macOS: freed pages count as reclaimable at once. The physical
//!   footprint, which Activity Monitor shows, drops (in a test: 202 → 90
//!   MB after freeing 2 million 96-byte blocks), only RSS stays up until
//!   the system needs the pages, and `malloc_zone_pressure_relief`
//!   released nothing more. Nothing to do.
//! - Windows' heap decommits large free blocks itself; musl has no trim.
//!
//! The trim takes a few milliseconds with hundreds of MiB in use: call it
//! from a worker thread after large frees, not per frame.

/// Ask the allocator to give free memory back to the system where it
/// keeps it (Linux with glibc); elsewhere it does nothing.
pub fn release_free_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: `malloc_trim` takes a pad size and touches only the
    // allocator's own state, under its own locks; any thread may call it.
    #[allow(unsafe_code)]
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(all(test, target_os = "linux", target_env = "gnu"))]
mod tests {
    /// Resident memory in KiB (/proc/self/statm).
    fn rss_kib() -> u64 {
        let statm = std::fs::read_to_string("/proc/self/statm").expect("/proc/self/statm");
        let pages: u64 = statm
            .split_whitespace()
            .nth(1)
            .and_then(|p| p.parse().ok())
            .expect("resident pages in /proc/self/statm");
        pages * 4
    }

    /// Allocates 200 MB, so not in the default run (CI's runners share
    /// memory between jobs): `cargo test -p text3-platform -- --ignored
    /// releasing_after_a_large_free` on Linux.
    #[test]
    #[ignore = "allocates 200 MB; run with --ignored on Linux"]
    fn releasing_after_a_large_free() {
        // About 200 MB in syntax-tree-sized blocks, then a few kept ones
        // spread through the heap (which `free` alone would not return).
        let mut v: Vec<Option<Box<[u8; 96]>>> = (0..2_000_000)
            .map(|i| Some(Box::new([(i % 251) as u8; 96])))
            .collect();
        let full = rss_kib();
        for (i, b) in v.iter_mut().enumerate() {
            if i % 10_000 != 0 {
                *b = None;
            }
        }
        super::release_free_memory();
        let after = rss_kib();
        assert!(after + 100 * 1024 < full, "RSS {full} KiB → {after} KiB");
        assert_eq!(v.iter().flatten().count(), 200);
    }
}
