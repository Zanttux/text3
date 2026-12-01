### Fixed
- The first window opens fully on small or scaled screens (1024×768, or 1366×768 at 150 %): it moves back inside the screen, and gets smaller only when moving is not enough. Larger screens are unchanged.

## Status
- First window on small screens (2026-12-01, #342): on the first frame (window still hidden) the window is moved inside the monitor less a 48-point taskbar strip, and shrunk only if it does not fit (never below 360×240); pure function `text3_app::screenfit::fit` with unit tests. The toolkit reports no work area or monitor origin, so a window on a non-primary monitor is only shrunk; nothing is done where the window has no position (Wayland).
