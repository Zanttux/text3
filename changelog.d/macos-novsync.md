### Performance
- macOS: Text³ presents each frame without waiting for the display, so typed text and Page Down reach the screen about a refresh sooner (typing in a 10 MB file 20.2 → 9.7 ms, Page Down 22.1 → 13.4 ms on an Apple M5, ahead of TextEdit).

## Status
- D36 amended (2026-11-30): `wgpu_present_mode()` is AutoNoVsync on macOS as on Windows. Measured with the new macOS editor comparison (`--candidate`); idle CPU unchanged.
