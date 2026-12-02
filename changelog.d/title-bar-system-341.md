### Fixed
- Windows: with "Match system" the title bar now always matches the
  theme Text³ shows, also when the system switches between light and
  dark while Text³ is open.

## Status
- #341 reopened, title bar under "Match system" (2026-12-02): #346 kept
  only an explicit Light or Dark and left "Match system" to winit, whose
  system mode (`ShouldAppsUseDarkMode` at window creation and on
  `WM_SETTINGCHANGE`) is not necessarily the theme egui resolved, and
  winit sets only the undocumented `WCA_USEDARKMODECOLORS`, never
  `DWMWA_USE_IMMERSIVE_DARK_MODE`. Now `theme::title_bar_dark(ctx)` is
  `ctx.theme() == Dark` (the drawn theme for every preference, high
  contrast and bundled themes included), and `keep_title_bar_theme(hwnd,
  dark)` sets the DWM attribute when the hook is installed (second
  frame) and whenever the drawn theme changes, and puts it back after
  winit's `WM_SETTINGCHANGE`; compare before set, `WM_NCACTIVATE` only
  when something changed (now tested), same thread contract and unhook.
  New: `TEXT3_DEBUG_TITLEBAR=1` (or a file path) writes
  `%TEMP%\text3-titlebar.txt`: Windows build, colour registry values,
  high contrast, composition, loaded OpenGL/DXGI driver DLLs, and at
  install, theme change, setting change and (de)activation the window
  styles, DWM attributes (non-client rendering, dark mode, cloak,
  backdrop), the window's pixel format and the colours on screen across
  the caption and close button. Off by default; read once on the second
  frame, nothing per frame. Two windows-sys features
  (`Win32_Graphics_OpenGL`, `Win32_System_LibraryLoader`), no new crate.
  Verified in the Windows 11 ARM VM (build 26300.9974), now with
  OpenGL through Microsoft's OpenCL/OpenGL Compatibility Pack (GLOn12)
  so the default glow renderer runs there: Text³ "Match system" ×
  AppsUseLightTheme 0/1 × SystemUsesLightTheme 0/1 × ColorPrevalence
  0/1 (8 runs, registry restored): attribute 20 and the caption always
  matched the drawn theme (dark #202020 / light #f3f3f3, accent
  #0078d4 when accent colour on title bars is on in dark mode); explicit
  Dark on glow and wgpu on a light system and Light on glow on a dark
  system matched too; flipping the system mode while running kept title
  bar and window consistent. Not explained yet: the owner's PC (x64,
  vendor GPU driver, glow) still shows the invisible buttons even with
  explicit Dark, while `TEXT3_RENDERER=wgpu` is fine; glow on GLOn12 in
  the VM does not reproduce it. The report above is for that PC.
