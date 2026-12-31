### Added
- Edit › Multiple Cursors › Select All Occurrences (Ctrl+Shift+L, Cmd+Shift+L on macOS) selects every occurrence at once, and Add Cursors to Line Ends puts a cursor at the end of each selected line (#1192).

### Fixed
- Windows and Linux: a shortcut with Shift is no longer taken by the command with the same keys without Shift, so Skip to Next Occurrence (Ctrl+Shift+D) skips instead of selecting the next one (#1192).
- Vim mode: with several selections, Visual `d`, `x` and `c` act on all of them instead of the main one only (#1192).
- Screen readers announce the status bar's number of selections when it changes (#1192).

## Status
- #1192: the two commands, at most 10,000 cursors, folds open. Tested headlessly on macOS only: the screen reader announcement (AccessKit live region, not listened to), the macOS native menu item and its Cmd+Shift+L, the menu and toolbar icons' looks, and Windows and Linux hardware were not tried. A macro stops where one of the two commands changes nothing.
