### Fixed
- Leaving full screen through the window system also leaves distraction-free mode and restores the tabs and status bar.

## Status
- #1069: headless tests cover the full-screen entry delay, missing state reports and an external exit, including typing into a field that had focus. G1 designer review approved the existing mode-off message; field focus is preserved on an external exit. No new strings or dependencies. GUI and Windows/Linux runtime verification were not run.
