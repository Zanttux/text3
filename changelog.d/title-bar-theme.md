### Fixed
- Windows: the title bar stays dark when Text³ is dark and light when it
  is light. A change to any system setting turned it back to the
  system's app mode, so a dark Text³ on a light system could show a light
  title bar with nearly invisible title and window buttons.

## Status
- #341 title bar theme (2026-12-02): root cause in winit 0.30. egui sends
  the window theme (`ViewportCommand::SetTheme`, `sync_window_theme`),
  but winit's `set_theme` on Windows does not store it, and its
  `WM_SETTINGCHANGE` handler (sent for many unrelated changes) sets the
  title bar back to the system's app mode. `text3-platform::
  keep_title_bar_theme` wraps the main window's procedure once (from the
  second frame) and, after winit, reads `DWMWA_USE_IMMERSIVE_DARK_MODE`
  (20, 19 on 1809–1909); only when winit changed it away from Light or
  Dark does it set the attribute and `SetWindowTheme` back and refresh
  the caption. "Match system" stays with winit. The window procedure is
  restored on `WM_NCDESTROY`; 64-bit Windows only. No new crate (`raw-window-handle` was already in the tree),
  no per-frame work. Windows regression test (a test window whose own
  procedure resets the attribute on `WM_SETTINGCHANGE`, like winit) and
  a preference-mapping test. Upstream tracking issue: see #347. Verified in
  the Windows 11 ARM VM (build 26300, wgpu): apps mode Light/Dark ×
  Text³ System/Light/Dark, before and after a broadcast setting change;
  main went light (attribute 0) under a dark Text³ and dark under a light
  one, the fix kept the chosen theme in all six cases. Not tested: glow
  renderer (no OpenGL in the VM), Windows 10. Left: with "Match system",
  winit reads the system mode one setting change late, so title bar and
  window both switch on the next one (unchanged, consistent).
