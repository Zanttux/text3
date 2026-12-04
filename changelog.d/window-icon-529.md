### Fixed
- Windows: the title bar, taskbar button and Alt+Tab show Text³'s icon drawn for their size at every display scale, instead of the large icon shrunk, also after the window moves to a monitor with another scale.

## Status
- Windows window icons (#529): on the first frame, before the window is shown, the window gets icon 1 from the executable (packaging/windows/text3.rc) through `LoadImageW` at `GetSystemMetricsForDpi(SM_CXSMICON/SM_CXICON)` for its DPI, sent with `WM_SETICON` (big, then small), and again on `WM_DPICHANGED` through the title bar's existing window procedure; replaced icons are destroyed (`text3-platform/src/window_icon.rs`). An executable with the icon no longer hands eframe the 256 px PNG, so eframe no longer decodes, resizes and re-encodes it at start; a build without it (cross-built from macOS) keeps the PNG. macOS and Linux unchanged.
