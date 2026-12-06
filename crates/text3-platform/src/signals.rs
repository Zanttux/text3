//! Unix: quit like any outside quit on SIGTERM, SIGHUP or SIGINT (#616,
//! #628).
//!
//! Without a handler these signals end the process at once: no hot exit,
//! no session, no local-history wait (systemd and logind send SIGTERM
//! when a session ends or a unit stops; SIGHUP comes when the terminal
//! Text³ was started from goes away; SIGINT is Ctrl+C in that terminal). The handler only notes the signal
//! and writes one byte to a pipe (both async-signal-safe). A thread of its
//! own reads the pipe and calls the app's `wake`, which asks for a frame;
//! that frame hides the window and closes it, so `on_exit` runs the usual
//! exit work while nothing frozen is on screen.
//!
//! - SIGTERM's and SIGINT's handlers are installed with `SA_RESETHAND`: a
//!   second SIGTERM, or a second Ctrl+C, while Text³ is still finishing
//!   ends it at once, as before.
//! - SIGHUP's stays: closing a terminal sends two SIGHUPs about 0.5 ms
//!   apart, and the second must not end Text³ before it has kept the
//!   text. The handler itself points standard output and error at
//!   `/dev/null` (open and dup2 are async-signal-safe), so no message
//!   written on the way out can fail (EIO) on the terminal that is gone.
//! - A signal the process was started with ignored (`nohup`) stays
//!   ignored.
//! - SIGKILL cannot be caught; the periodic checkpoints cover it.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

/// A quit was asked for by a signal.
static REQUESTED: AtomicBool = AtomicBool::new(false);
/// SIGHUP came: the terminal may be gone.
static HANGUP: AtomicBool = AtomicBool::new(false);
/// The pipe's write end, for the handler (-1: none).
static PIPE_WRITE: AtomicI32 = AtomicI32::new(-1);
/// Installed once per process.
static INSTALLED: OnceLock<bool> = OnceLock::new();

/// The signals that quit Text³, with the flags of their handlers.
const SIGNALS: [(libc::c_int, libc::c_int); 3] = [
    (libc::SIGTERM, libc::SA_RESETHAND | libc::SA_RESTART),
    (libc::SIGHUP, libc::SA_RESTART),
    (libc::SIGINT, libc::SA_RESETHAND | libc::SA_RESTART),
];

/// The signal thread needs little: a read loop and `wake`.
const STACK: usize = 64 * 1024;

/// The calling thread's `errno`, which a handler must leave as it was.
fn errno_location() -> *mut libc::c_int {
    // SAFETY: returns the thread's errno address; async-signal-safe.
    #[allow(unsafe_code)]
    unsafe {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        return libc::__errno_location();
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
        return libc::__error();
        #[cfg(any(target_os = "openbsd", target_os = "netbsd"))]
        return libc::__errno();
        #[cfg(not(any(
            target_os = "linux",
            target_os = "android",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd"
        )))]
        return std::ptr::null_mut();
    }
}

extern "C" fn on_signal(sig: libc::c_int) {
    let errno = errno_location();
    // SAFETY: the thread's own errno (or none), read here and put back at
    // the end.
    #[allow(unsafe_code)]
    let saved = (!errno.is_null()).then(|| unsafe { *errno });
    if sig == libc::SIGHUP && !HANGUP.swap(true, Ordering::SeqCst) {
        silence_output();
    }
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
    if let Some(saved) = saved {
        // SAFETY: as above.
        #[allow(unsafe_code)]
        unsafe {
            *errno = saved;
        }
    }
}

/// See [`crate::on_terminate`].
pub(crate) fn install(wake: Box<dyn Fn() + Send>) -> bool {
    *INSTALLED.get_or_init(|| install_once(wake))
}

fn close(fd: libc::c_int) {
    // SAFETY: closes a descriptor this module opened.
    #[allow(unsafe_code)]
    unsafe {
        libc::close(fd);
    }
}

/// A pipe with both ends close-on-exec and the write end non-blocking.
fn make_pipe() -> Option<(libc::c_int, libc::c_int)> {
    let mut fds = [0 as libc::c_int; 2];
    #[cfg(target_os = "linux")]
    {
        // SAFETY: pipe2(2) writes two descriptors into `fds`. The read
        // end is non-blocking too; the thread waits for it with poll.
        #[allow(unsafe_code)]
        if unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) } != 0 {
            return None;
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        // SAFETY: pipe(2) writes two descriptors into `fds`; fcntl only
        // sets flags on them.
        #[allow(unsafe_code)]
        let ok = unsafe {
            libc::pipe(fds.as_mut_ptr()) == 0
                && fds.iter().all(|&fd| {
                    libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) == 0
                        && libc::fcntl(fd, libc::F_SETFL, libc::O_NONBLOCK) == 0
                })
        };
        if !ok {
            fds.iter().filter(|&&fd| fd > 0).for_each(|&fd| close(fd));
            return None;
        }
    }
    Some((fds[0], fds[1]))
}

/// The action `sig` has now.
fn current(sig: libc::c_int) -> Option<libc::sigaction> {
    // SAFETY: reads the current action into a zeroed struct.
    #[allow(unsafe_code)]
    unsafe {
        let mut old: libc::sigaction = std::mem::zeroed();
        (libc::sigaction(sig, std::ptr::null(), &mut old) == 0).then_some(old)
    }
}

/// Put `action` back for `sig`.
fn restore(sig: libc::c_int, action: &libc::sigaction) {
    // SAFETY: an action read by `current` for the same signal.
    #[allow(unsafe_code)]
    unsafe {
        libc::sigaction(sig, action, std::ptr::null_mut());
    }
}

/// Install [`on_signal`] for `sig` with `flags`, unless the process was
/// started with `sig` ignored. `Ok(Some(old))` when installed, `Ok(None)`
/// when left ignored.
fn install_handler(sig: libc::c_int, flags: libc::c_int) -> Result<Option<libc::sigaction>, ()> {
    let old = current(sig).ok_or(())?;
    if old.sa_sigaction == libc::SIG_IGN {
        return Ok(None);
    }
    // SAFETY: a zeroed sigaction is valid (empty mask, no flags); the
    // handler is an `extern "C" fn(c_int)` that only touches atomics and
    // write(2).
    #[allow(unsafe_code)]
    let ok = unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        action.sa_flags = flags;
        libc::sigemptyset(&mut action.sa_mask);
        libc::sigaction(sig, &action, std::ptr::null_mut()) == 0
    };
    if ok { Ok(Some(old)) } else { Err(()) }
}

fn install_once(wake: Box<dyn Fn() + Send>) -> bool {
    let Some((read, write)) = make_pipe() else {
        return false;
    };
    let spawned = std::thread::Builder::new()
        .name("text3-signals".into())
        .stack_size(STACK)
        .spawn(move || watch(read, wake));
    if spawned.is_err() {
        close(read);
        close(write);
        return false;
    }
    PIPE_WRITE.store(write, Ordering::SeqCst);
    let mut installed = Vec::new();
    for (sig, flags) in SIGNALS {
        match install_handler(sig, flags) {
            Ok(Some(old)) => installed.push((sig, old)),
            Ok(None) => {}
            Err(()) => {
                // Back as it was; closing the write end ends the thread.
                for (sig, old) in &installed {
                    restore(*sig, old);
                }
                PIPE_WRITE.store(-1, Ordering::SeqCst);
                close(write);
                return false;
            }
        }
    }
    true
}

/// The signal thread: wait for a byte, then let the app know.
fn watch(read: libc::c_int, wake: Box<dyn Fn() + Send>) {
    loop {
        let mut pfd = libc::pollfd {
            fd: read,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: waits on one descriptor this thread owns.
        #[allow(unsafe_code)]
        let ready = unsafe { libc::poll(&mut pfd, 1, -1) };
        if ready < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        let mut buf = [0u8; 16];
        // SAFETY: reads at most `buf.len()` bytes into a local buffer.
        #[allow(unsafe_code)]
        let n = unsafe { libc::read(read, buf.as_mut_ptr().cast(), buf.len()) };
        if n == 0 {
            break; // the write end was closed: nothing more comes
        }
        if n < 0 {
            let e = std::io::Error::last_os_error().kind();
            if e == std::io::ErrorKind::Interrupted || e == std::io::ErrorKind::WouldBlock {
                continue;
            }
            break;
        }
        wake();
    }
    close(read);
}

/// Point standard output and error at `/dev/null` (after SIGHUP: writing
/// to a terminal that is gone fails with EIO, and `eprintln!` panics on
/// that). Called from the signal handler: open(2), dup2(2) and close(2)
/// are async-signal-safe. Tests keep theirs: the test harness reports
/// through them.
fn silence_output() {
    #[cfg(not(test))]
    {
        // SAFETY: opens /dev/null (a NUL-terminated literal) and makes
        // descriptors 1 and 2 copies of it; dup2 replaces them
        // atomically, so a write in another thread goes to one or the
        // other, never to a closed descriptor.
        #[allow(unsafe_code)]
        unsafe {
            let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
            if null >= 0 {
                libc::dup2(null, 1);
                libc::dup2(null, 2);
                libc::close(null);
            }
        }
    }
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

    /// SIGHUP twice, as when a terminal closes: noted, the wake comes, and
    /// the second one is absorbed too (the process goes on; SIGTERM's
    /// handler would be reset instead).
    #[test]
    fn hangups_are_noted_and_absorbed() {
        let (tx, rx) = channel();
        let tx = std::sync::Mutex::new(tx);
        assert!(install(Box::new(move || {
            let _ = tx.lock().map(|t| t.send(()));
        })));
        for _ in 0..2 {
            // SAFETY: raise(3) sends SIGHUP to this thread; the handler
            // above is installed and stays, so the process goes on.
            #[allow(unsafe_code)]
            unsafe {
                libc::raise(libc::SIGHUP);
            }
        }
        rx.recv_timeout(Duration::from_secs(10)).expect("woken");
        assert!(requested());
        assert!(HANGUP.load(Ordering::SeqCst));
        let hup = current(libc::SIGHUP).unwrap();
        assert_ne!(hup.sa_sigaction, libc::SIG_DFL, "SIGHUP stays handled");
        // Ctrl+C: handled once (or left ignored when started so).
        assert_ne!(current(libc::SIGINT).unwrap().sa_sigaction, libc::SIG_DFL);
        let term = current(libc::SIGTERM).unwrap();
        assert_eq!(
            term.sa_sigaction,
            on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t
        );
        // Linux reports the flags back; a second SIGTERM gets the default.
        #[cfg(target_os = "linux")]
        assert_eq!(term.sa_flags & libc::SA_RESETHAND, libc::SA_RESETHAND);
    }

    /// A signal the process was started with ignored (`nohup`) is left
    /// alone; others get the handler.
    #[test]
    fn an_ignored_signal_stays_ignored() {
        let sig = libc::SIGUSR2;
        // SAFETY: sets SIGUSR2 (unused by the tests otherwise) to ignored.
        #[allow(unsafe_code)]
        unsafe {
            libc::signal(sig, libc::SIG_IGN);
        }
        assert!(matches!(install_handler(sig, 0), Ok(None)));
        assert_eq!(current(sig).unwrap().sa_sigaction, libc::SIG_IGN);
        // SAFETY: back to the default action.
        #[allow(unsafe_code)]
        unsafe {
            libc::signal(sig, libc::SIG_DFL);
        }
        let old = install_handler(sig, 0).unwrap().expect("installed");
        assert_ne!(current(sig).unwrap().sa_sigaction, libc::SIG_DFL);
        restore(sig, &old);
        assert_eq!(current(sig).unwrap().sa_sigaction, libc::SIG_DFL);
    }
}
