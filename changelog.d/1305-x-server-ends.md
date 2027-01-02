### Fixed
- Linux (X11): when the X server ends (the session is closed with Ctrl+Alt+Backspace, or the server dies), Text³ no longer panics or ends before keeping what you typed last. Unsaved changes are written for the next start, also after printing or exporting to PDF, and Text³ says what happened and ends with exit code 1; it also says when recovery is off or a write failed (#1305).

## Status
- X server ending (#1305): unsaved texts are written before Text³ ends; checked on Xvfb, not on Wayland or a real desktop session.
