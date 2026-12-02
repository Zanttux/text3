### Changed
- Windows: the title bar is now set from the theme Text³ draws, also
  under "Match system". Starting Text³ with `TEXT3_DEBUG_TITLEBAR=1`
  writes a report of the title bar's state to `text3-titlebar.txt` in
  the temporary folder, to help find why it looks wrong on some PCs.

## Status
- #341 reopened, title bar under "Match system" (2026-12-02, PR #352).
  NOT fixed: the owner's case (x64 PC, vendor GPU driver, default glow
  renderer) still shows nearly invisible caption buttons even with an
  explicit Dark theme, while `TEXT3_RENDERER=wgpu` is fine; it does not
  reproduce in the VM, and the report is for that PC.
  What changed: #346 kept only an explicit Light or Dark and left "Match
  system" to winit, whose system mode (`ShouldAppsUseDarkMode`) need not
  be the theme egui resolved, and winit sets only the undocumented
  `WCA_USEDARKMODECOLORS`, never `DWMWA_USE_IMMERSIVE_DARK_MODE`. Now
  `theme::title_bar_dark(ctx)` is `ctx.theme() == Dark` for every
  preference, and `keep_title_bar_theme(hwnd, dark, follows_system)`
  sets the DWM attribute at install (second frame) and when the drawn
  theme changes. With an explicit theme it is put back right after
  winit's `WM_SETTINGCHANGE`; under "Match system" winit's switch is
  left alone (no flash back to the old theme) and a one-shot 300 ms
  window timer checks once the change has settled. Under Windows high
  contrast the attribute is not touched. Compare before set,
  `WM_NCACTIVATE` only on a change, same thread contract and unhook.
  Report (`TEXT3_DEBUG_TITLEBAR=1` only, always
  `%TEMP%\text3-titlebar.txt`, never a path from the environment):
  Windows build, colour registry values, high contrast, composition,
  loaded GL/DXGI driver DLLs; at install, theme change, setting change,
  settle and (de)activation the styles, DWM attributes, pixel format and
  on-screen colours of the caption and close button. Two windows-sys
  features, no new crate, nothing per frame.
  Verified in the Windows 11 ARM VM (build 26300.9974) with OpenGL via
  Microsoft's OpenCL/OpenGL Compatibility Pack (GLOn12), default glow
  renderer: "Match system" × AppsUseLightTheme 0/1 ×
  SystemUsesLightTheme 0/1 × ColorPrevalence 0/1 (8 runs, registry
  restored): attribute 20 and caption always matched the drawn theme;
  explicit Dark (glow, wgpu) on a light system and Light (glow) on a
  dark one matched; a raw Win32 OpenGL window kept DWM non-client
  rendering and a dark caption. Tests: title bar follows the resolved
  theme; report only for `1`; Windows hook test (install, put back,
  refresh only on change, follow then settle, report lines).
