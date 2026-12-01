### Fixed
- Linux: the Default apps window opens at once; checking which file types
  Text³ already opens, and applying your choice, no longer pause the
  window. `xdg-mime` is started from /usr/bin or /usr/local/bin only, and
  without it the window says to install xdg-utils.

## Status
- #319 xdg-mime by full path, off the UI thread (2026-12-01):
  `defaults::xdg_mime` looks in `XDG_MIME_DIRS` (/usr/bin, then
  /usr/local/bin; never PATH, G6); absent → `Support::Unavailable` and the
  new `default-apps-unavailable-xdg` message (26 locales, wording from a
  G1 designer review). `open_default_apps` runs `current_defaults` and the
  Apply button runs `apply` on a `text3-default-apps` thread; the window
  polls a channel (Apply disabled while busy; a late status ticks
  groups only if the user has not changed ticks). Tests: lookup order and
  absence, late status, closed channel, the xdg-utils message. Verified
  in the Linux VM: a planted `xdg-mime` first on PATH is not run;
  without /usr/bin/xdg-mime `--default-apps` reports unavailable.
  `update-desktop-database` the same way (#337, skipped when absent).
  Review fixes: an apply whose worker is lost reports
  `default-apps-failed`; a process-wide apply flag (`ApplyRunning`,
  Condvar) makes a reopened window's status query wait for a running
  apply.
