//! CPU time of the calling thread, for the workload bench only (#524).
//!
//! The bench compares a frame's wall time on the UI thread (`ui_ms`) with
//! the CPU time that thread used in the same span (`ui_cpu_ms`): a frame
//! whose wall time is much longer than its CPU time was waiting or
//! preempted, not working (#343). Nothing here runs unless `TEXT3_BENCH`
//! is set; the app never reads this clock otherwise.
//!
//! - macOS and Linux: `clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, in
//!   nanoseconds, user and system time.
//! - Windows: `QueryThreadCycleTime`, in CPU cycles, user and kernel mode.
//!   `GetThreadTimes` is not used: Windows charges thread time per clock
//!   tick (15.6 ms by default), so a 2 to 20 ms frame would read as 0 or
//!   15.6 ms. Cycles are converted with a rate measured on the same thread
//!   just before the timed frames ([`ThreadCpuClock::for_this_thread`]):
//!   a few short busy spins, each comparing the cycles counted with the
//!   wall time ([`std::time::Instant`]), keeping the highest rate, since a
//!   spin the thread was preempted in counts fewer cycles than its wall
//!   time. Microsoft does not promise a fixed cycle rate (it can follow
//!   the CPU's frequency), so the result is the rate in effect when the
//!   frames are timed; on x86-64 with an invariant time-stamp counter, as
//!   on current CPUs and the CI runners, it is constant. On ARM64 the
//!   counter follows the core clock, so on a machine whose CPU frequency
//!   changes during the run the values are approximate.

use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;

/// Busy spins measuring the cycle rate on Windows, and the length of each.
#[cfg_attr(not(windows), allow(dead_code))]
const ROUNDS: usize = 5;
#[cfg_attr(not(windows), allow(dead_code))]
const SPIN: Duration = Duration::from_millis(5);

/// The calling thread's CPU clock and its rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreadCpuClock {
    /// Raw ticks per millisecond: 1 000 000 (nanoseconds) on macOS and
    /// Linux, the measured cycle rate on Windows.
    per_ms: f64,
}

impl ThreadCpuClock {
    /// The clock of the calling thread, or `None` when the system has none
    /// or a reading fails. On Windows this spins for about 25 ms to
    /// measure the cycle rate, so call it outside timed spans.
    pub fn for_this_thread() -> Option<Self> {
        raw()?;
        #[cfg(windows)]
        let per_ms = {
            let mut samples = [(0, Duration::ZERO); ROUNDS];
            for s in &mut samples {
                let c0 = raw()?;
                let t0 = Instant::now();
                while t0.elapsed() < SPIN {
                    std::hint::spin_loop();
                }
                let c1 = raw()?;
                *s = (c1.saturating_sub(c0), t0.elapsed());
            }
            rate(&samples)?
        };
        #[cfg(not(windows))]
        let per_ms = 1_000_000.0;
        Some(Self { per_ms })
    }

    /// Raw ticks per millisecond (see the field).
    pub fn ticks_per_ms(&self) -> f64 {
        self.per_ms
    }

    /// A reading of the calling thread's clock, in raw ticks. Readings
    /// only compare on one thread.
    pub fn now(&self) -> Option<u64> {
        raw()
    }

    /// Milliseconds between two readings `from` and `to` (0 if `to` is
    /// earlier).
    pub fn ms_between(&self, from: u64, to: u64) -> f64 {
        ticks_to_ms(to.saturating_sub(from), self.per_ms)
    }
}

/// `ticks` of a clock running at `per_ms` ticks per millisecond, in ms.
pub fn ticks_to_ms(ticks: u64, per_ms: f64) -> f64 {
    if per_ms > 0.0 {
        ticks as f64 / per_ms
    } else {
        f64::NAN
    }
}

/// Ticks per millisecond from `(ticks, wall time)` samples taken while
/// the thread was busy: the highest rate, since a sample in which the
/// thread was preempted counted fewer ticks than its wall time. `None`
/// without a usable sample.
#[cfg_attr(not(windows), allow(dead_code))]
fn rate(samples: &[(u64, Duration)]) -> Option<f64> {
    samples
        .iter()
        .filter(|(ticks, wall)| *ticks > 0 && !wall.is_zero())
        .map(|&(ticks, wall)| ticks as f64 / (wall.as_secs_f64() * 1000.0))
        .max_by(f64::total_cmp)
}

/// The calling thread's CPU time in nanoseconds.
#[cfg(unix)]
fn raw() -> Option<u64> {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `ts` is a valid, writable timespec; clock_gettime only
    // writes it and returns 0 on success.
    #[allow(unsafe_code)]
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    if rc != 0 {
        return None;
    }
    let s = u64::try_from(ts.tv_sec).ok()?;
    let ns = u64::try_from(ts.tv_nsec).ok()?;
    s.checked_mul(1_000_000_000)?.checked_add(ns)
}

/// The calling thread's CPU cycles.
#[cfg(windows)]
fn raw() -> Option<u64> {
    use windows_sys::Win32::System::Threading::GetCurrentThread;
    use windows_sys::Win32::System::WindowsProgramming::QueryThreadCycleTime;
    let mut cycles = 0u64;
    // SAFETY: GetCurrentThread returns a pseudo handle for the calling
    // thread that needs no closing; QueryThreadCycleTime writes one u64
    // through the valid pointer and returns 0 on failure.
    #[allow(unsafe_code)]
    let ok = unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut cycles) };
    (ok != 0).then_some(cycles)
}

#[cfg(not(any(unix, windows)))]
fn raw() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn converts_ticks_to_milliseconds() {
        // Nanoseconds (macOS, Linux).
        assert_eq!(ticks_to_ms(2_500_000, 1_000_000.0), 2.5);
        // Cycles of a 3 GHz clock: 3 000 000 per ms.
        assert_eq!(ticks_to_ms(45_000_000, 3_000_000.0), 15.0);
        assert_eq!(ticks_to_ms(0, 3_000_000.0), 0.0);
        // No rate is no number, never infinity.
        assert!(ticks_to_ms(1, 0.0).is_nan());
    }

    #[test]
    fn rate_keeps_the_sample_without_preemption() {
        let ms = Duration::from_millis;
        // 3 GHz: 15 M cycles in 5 ms. A spin preempted for 2 of its 5 ms
        // counts 9 M cycles and must not lower the rate.
        let samples = [(9_000_000, ms(5)), (15_000_000, ms(5)), (14_400_000, ms(5))];
        assert_eq!(rate(&samples), Some(3_000_000.0));
        // Empty or unusable samples give no rate.
        assert_eq!(rate(&[]), None);
        assert_eq!(rate(&[(0, ms(5)), (100, Duration::ZERO)]), None);
    }

    #[test]
    fn readings_and_milliseconds_between_them() {
        let c = ThreadCpuClock {
            per_ms: 2_000_000.0,
        };
        assert_eq!(c.ms_between(1_000_000, 5_000_000), 2.0);
        // A reading earlier than the start is no negative time.
        assert_eq!(c.ms_between(5_000_000, 1_000_000), 0.0);
    }

    /// The real clock: present on the systems Text³ runs on, and a busy
    /// thread's CPU time grows by about its wall time.
    #[cfg(any(unix, windows))]
    #[test]
    fn busy_thread_time_grows() {
        let c = ThreadCpuClock::for_this_thread().expect("a thread CPU clock");
        assert!(c.ticks_per_ms() > 0.0);
        let c0 = c.now().expect("a reading");
        let t0 = Instant::now();
        let mut x = 0u64;
        while t0.elapsed() < Duration::from_millis(20) {
            x = std::hint::black_box(x.wrapping_add(1));
        }
        // The CPU reading first, so its span sits inside the wall span.
        let c1 = c.now().expect("a reading");
        let wall = t0.elapsed().as_secs_f64() * 1000.0;
        let cpu = c.ms_between(c0, c1);
        // Never more than the wall time, plus on Windows the error of the
        // measured cycle rate (wider under load, where a frequency change
        // between calibration and this loop moves it); more than nothing
        // even on a loaded machine.
        let slack = if cfg!(windows) { 1.5 } else { 1.1 };
        assert!(
            cpu > 0.0 && cpu <= wall * slack,
            "cpu {cpu} ms, wall {wall} ms"
        );
    }
}
