### Fixed
- Windows: switching between the light and dark theme no longer makes Text³ act as if the window lost and regained focus, which could drop a held key or modifier.

## Status
- #365: the title bar hook's `set_dark` repaints the caption through `DefWindowProcW(WM_NCACTIVATE)` (`repaint_frame`, as #359 does) instead of `SendMessageW`, and on Windows egui's own `sync_window_theme` is off (`theme::install`), since egui-winit's `SetTheme` handler sent the same `WM_NCACTIVATE` pair through winit; the hook already sets the title bar for every drawn theme. The title bar report now notes each `WM_NCACTIVATE` reaching the app ("nc activated/deactivated"). Regression tests: `drawn_theme_survives_a_setting_change` asserts no activation or focus message reaches the window's own procedure (failed with 5 before the fix on the Windows 11 VM), `window_theme_sync_left_to_the_title_bar_hook_on_windows`.
