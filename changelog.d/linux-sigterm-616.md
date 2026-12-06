### Fixed
- Linux and macOS: when Text³ is ended by the system or another program (for example when a session ends, a service manager stops it, or its terminal is closed), it no longer quits on the spot. It first hides its window, then keeps unsaved changes for the next start, as when you quit it yourself. A second such request still ends it at once.

## Status
- #616: SIGTERM and SIGHUP are handled on Unix (`text3_platform::on_terminate`). The handler only sets an atomic flag and writes one byte to a self-pipe (async-signal-safe). A `text3-signals` thread reads the pipe and wakes the UI. `Shell::logic` then sends `Visible(false)` and `Close` (on Wayland, where winit cannot hide a window, `on_exit` unmaps it through `hide_window`), without the quit flow's questions, and `on_exit` runs the usual exit work. The session is recorded, because `allow_close` stays unset and the close is not cancelled while terminating.
  - SIGTERM's handler uses `SA_RESETHAND`, so a second SIGTERM ends the process as before.
  - SIGHUP stays handled, because closing a terminal sends two SIGHUPs about 0.5 ms apart. After a SIGHUP the signal thread points fd 1 and 2 at `/dev/null`, so `eprintln!` on the way out cannot panic on EIO before the session is saved.
  - Signals ignored at start (`nohup`) stay ignored.
  - The pipe is made with `pipe2(O_CLOEXEC|O_NONBLOCK)` on Linux. On failure the descriptors are closed and an installed handler is rolled back. The signal thread has a 64 KiB stack.
  - With hot exit off, unsaved text is still kept as recovery snapshots, without asking.
  - A signal that comes while a native file dialog is open is handled after the dialog closes.
  - No new crate: `libc` was already a dependency of text3-platform. `raw-window-handle` is added to the Linux target, as on Windows and macOS (already in the tree).
  - Ubuntu VM test (release build, Xvfb, scratch profile): typed text was not yet checkpointed when `kill -TERM` came. The window was unmapped 16 ms after the signal, the process exited 0 about 50 ms later, and the session was written. The next start restored "unsaved tail" in "● notes.txt".
  - Not tested: a real X11 or Wayland desktop session, macOS by hand.
