### Fixed
- Windows: the minimize, maximize and close buttons show at start on PCs
  where they stayed invisible until the window was deactivated and
  activated again.
- Windows: `set TEXT3_DEBUG_TITLEBAR=1 && text3` in Command Prompt turns
  on the title bar report (the value `1 ` with a trailing space counts).

## Status
- #341 caption repaint after first present (2026-12-02). Owner's report
  (nightly cc13324, x64 PC, AMD `atio6axx.dll`, glow, 125 %): at install
  the caption was dark (#0a0a0a) with DWM dark attribute 1, but the close
  button row was light (#f1f4f4): a stale non-client paint; a focus flip
  fixed it. Now `text3_platform::repaint_caption(hwnd)` runs from
  `keep_title_bar` on the first frame after the first present on which
  the window is visible, and once more two visible frames later (frames
  asked for 50 ms apart): the current activation state sent again
  (`WM_NCACTIVATE`, as `set_dark` does) and `RedrawWindow(RDW_FRAME |
  RDW_INVALIDATE | RDW_UPDATENOW)`; no focus or activation change, never
  again for the same window. Each repaint writes a report entry ("shown,
  caption repainted", "caption repainted again"). `title_bar_report_path`
  trims ASCII whitespace (cmd's `set X=1 &&` stores `1 `). The report
  head now names the colour theme: the owner's report said theme System
  yet preference Dark on a light system; the only paths to that are a
  chosen bundled dark colour theme (`set_override` sets the preference
  from the palette's darkness while `settings.theme` stays System) or
  Windows high contrast (reported false). No feedback loop: winit's
  `set_theme` changes neither `current_theme` nor `ThemeChanged`, and
  egui's system theme comes from `should_use_dark_mode` (reported Light).
  Tests: report path trimming; Windows test window (hidden: no repaint
  and no step used; shown: repaint on visible frames 1 and 3 only, Done
  afterwards, no focus or activation messages, foreground kept).
  "Visible" is the window's own `WS_VISIBLE` (`IsWindowVisible` also
  asks the desktop, false in a session without one). Verified in the
  Windows 11 ARM VM (gnullvm): `text3-platform` clippy and tests pass
  (8, both title bar tests); `text3-app` clippy passes. Not seen on the
  owner's PC yet.
