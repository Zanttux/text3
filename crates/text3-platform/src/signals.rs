//! Unix: quit like any outside quit on SIGTERM or SIGHUP (#616).
//!
//! Without a handler these signals end the process at once: no hot exit,
//! no session, no local-history wait (systemd and logind send SIGTERM
//! when a session ends or a unit stops; SIGHUP comes when the terminal
//! Text³ was started from goes away). The handler only notes the signal
//! and writes one byte to a pipe (both async-signal-safe). A thread of its
//! own reads the pipe and calls the app's `wake`, which asks for a frame;
//! that frame hides the window and closes it, so `on_exit` runs the usual
//! exit work while nothing frozen is on screen.
//!
//! Each signal's handler is installed with `SA_RESETHAND`: a second
//! SIGTERM (or SIGHUP) while Text³ is still finishing ends it at once,
//! as before. SIGKILL cannot be caught; the periodic checkpoints cover it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// A quit was asked for by a signal.
static REQUESTED: AtomicBool = AtomicBool::new(false);
/// The pipe's write end, for the handler (-1: none).
static PIPE_WRITE: AtomicI32 = AtomicI32::new(-1);
/// Installed once per process.
static INSTALLED: OnceLock<bool> = OnceLock::new();

/// The signals that quit Text³ as an outside quit.
const SIGNALS: [libc::c_int; 2] = [libc::SIGTERM, libc::SIGHUP];

extern "C" fn on_signal(_: libc::c_int) {
    REQUESTED.store(true, Ordering::SeqCst);
    let fd = PIPE_WRITE.load(Ordering::SeqCst);
    if fd >= 0 {
        let byte = 1u8;
        // SAFETY: write(2) is async-signal-safe; it reads one byte from a
        // local. A full pipe (non-blocking) or a closed one makes it fail,
        // which is fine: the flag is set and one byte is enough.
        #[allow(unsafe_code)]
        unsafe {
            libc::write(fd, (&raw const byte).cast(), 1);
        }
    }
}

/// See [`crate::on_terminate`].
pub(crate) fn install(wake: Box<dyn Fn() + Send>) -> bool {
    *INSTALLED.get_or_init(|| install_once(wake))
}

fn install_once(wake: Box<dyn Fn() + Send>) -> bool {
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: pipe(2) writes two descriptors into `fds`; fcntl only sets
    // flags on them.
    #[allow(unsafe_code)]
    let ok = unsafe {
        libc::pipe(fds.as_mut_ptr()) == 0
            && fds
                .iter()
                .all(|&fd| libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) == 0)
            && libc::fcntl(fds[1], libc::F_SETFL, libc::O_NONBLOCK) == 0
    };
    if !ok {
        return false;
    }
    let [read, write] = fds;
    let spawned = std::thread::Builder::new()
        .name("text3-signals".into())
        .spawn(move || {
            let mut byte = 0u8;
            loop {
                // SAFETY: reads at most one byte into a local from the
                // pipe this thread owns.
                #[allow(unsafe_code)]
                let n = unsafe { libc::read(read, (&raw mut byte).cast(), 1) };
                if n == 1 {
                    wake();
                } else if n == 0
                    || std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted
                {
                    return;
                }
            }
        });
    if spawned.is_err() {
        return false;
    }
    PIPE_WRITE.store(write, Ordering::SeqCst);
    for sig in SIGNALS {
        // SAFETY: a zeroed sigaction is valid (empty mask, no flags);
        // the handler is an `extern "C" fn(c_int)` that only touches
        // atomics and write(2).
        #[allow(unsafe_code)]
        let installed = unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
            action.sa_flags = libc::SA_RESETHAND | libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            libc::sigaction(sig, &action, std::ptr::null_mut()) == 0
        };
        if !installed {
            return false;
        }
    }
    true
}

/// See [`crate::terminate_requested`].
pub(crate) fn requested() -> bool {
    REQUESTED.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    /// SIGHUP to this process: noted and the wake comes, and the default
    /// action is back for the next one (not sent: it would end the test
    /// process).
    #[test]
    fn a_signal_is_noted_and_wakes_the_app() {
        let (tx, rx) = channel();
        let tx = std::sync::Mutex::new(tx);
        assert!(install(Box::new(move || {
            let _ = tx.lock().map(|t| t.send(()));
        })));
        assert!(!requested());
        // SAFETY: raise(3) sends SIGHUP to this thread; the handler above
        // is installed, so the process goes on.
        #[allow(unsafe_code)]
        unsafe {
            libc::raise(libc::SIGHUP);
        }
        rx.recv_timeout(Duration::from_secs(10)).expect("woken");
        assert!(requested());
        // SA_RESETHAND: SIGHUP's handler is the default one again.
        // SAFETY: reads the current action into a zeroed struct.
        #[allow(unsafe_code)]
        let now = unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            libc::sigaction(libc::SIGHUP, std::ptr::null(), &mut old);
            old.sa_sigaction
        };
        assert_eq!(now, libc::SIG_DFL);
    }
}
