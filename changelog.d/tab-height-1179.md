### Fixed
- All tabs in the tab bar are at the same height; the first one was slightly higher than the rest (#1179).

## Status
- #1179: found by looking at the running app on macOS. The tab bar's rows place their parts from the top; a test compares the rectangles of 2 to 9 tabs.
