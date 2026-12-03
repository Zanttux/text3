### Fixed
- Windows: with monitors at different display scales, a second Text³ window opens 24 points down and right of the first on the monitor it was on, not twice or half as far.

## Status
- Cascade scale (#448, from the #447 review): on Windows the second-instance shift uses the scale of the monitor at the saved place, `text3_platform::monitor_scale_at` (`MonitorFromPoint` nearest + `GetDpiForMonitor` effective DPI ÷ 96, windows-sys feature `Win32_UI_HiDpi`, no new crate, Cargo.lock unchanged), asked only when other instances run; it falls back to the hidden window's pixels per point (the primary monitor's). Tests: `scale_from_monitor_dpi` (all platforms), `monitor_scale_far_off_the_desktop` (Windows CI). Two monitors at different scales still untested by hand.
