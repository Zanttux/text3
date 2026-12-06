### Fixed
- Linux and macOS: pressing Ctrl+C in the terminal Text³ was started from no longer ends it on the spot. Text³ hides its window and keeps unsaved changes for the next start, as when you quit it. Press Ctrl+C again to end it at once.

## Status
- #628: SIGINT is handled like SIGTERM (`SA_RESETHAND`), so the first Ctrl+C is an outside quit and a second one ends Text³ at once. A SIGINT ignored at start (`nohup`, background jobs of non-interactive shells) stays ignored.
  - The SIGHUP handler now points fd 1 and 2 at `/dev/null` itself (open, dup2 and close are async-signal-safe). Before, the signal thread did it, a moment later.
  - The handler saves and restores `errno`.
  - Ubuntu VM test (release build, Xvfb, interactive bash in a pty), with typed text still unsaved:
    - One Ctrl+C: window unmapped after 4 ms, exit at 39 ms, text in recovery, session written.
    - Two Ctrl+C 2 ms apart: ended at once after 9 ms, as a second Ctrl+C should.
    - Closing the pty (SIGHUP, silenced in the handler): unmapped at 8 ms, exit at 32 ms, text kept.
