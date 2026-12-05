### Fixed
- Linux and macOS: when Text³ is ended by the system or another program (for example when a session ends, a service manager stops it, or its terminal is closed), it no longer quits on the spot. It first hides its window, then keeps unsaved changes for the next start, as when you quit it yourself. A second such request still ends it at once.

## Status
- #616: SIGTERM and SIGHUP are handled on Unix (`text3_platform::on_terminate`). The handler only sets an atomic flag and writes one byte to a self-pipe (async-signal-safe). A `text3-signals` thread reads the pipe and wakes the UI. `Shell::logic` then sends `Visible(false)` (Wayland: `Minimized(true)`) and `Close`, without the quit flow's questions, and `on_exit` runs the usual exit work. The session is recorded, because `allow_close` stays unset and the close is not cancelled while terminating.
  - The handlers are installed with `SA_RESETHAND`, so a second signal ends the process as before.
  - No new crate: `libc` was already a dependency of text3-platform. `raw-window-handle` is added to the Linux target, as on Windows and macOS (already in the tree).
  - Ubuntu VM test (release build, Xvfb, scratch profile): typed text was not yet checkpointed when `kill -TERM` came. The window was unmapped 16 ms after the signal, the process exited 0 about 50 ms later, and the session was written. The next start restored "unsaved tail" in "● notes.txt".
  - Not tested: a real X11 or Wayland desktop session, macOS by hand.
