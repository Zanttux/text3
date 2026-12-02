### Fixed
- Windows: the title bar is repainted once the window is shown, which
  should bring back the minimize, maximize and close buttons that some
  PCs show only after switching to another window and back.
- Windows: `set TEXT3_DEBUG_TITLEBAR=1 && text3` in Command Prompt turns
  on the title bar report (the value `1 ` with a trailing space counts).

## Status
- #341 caption repaint after first present (2026-12-02, PR #359), not
  yet confirmed on the owner's PC. Owner's report (nightly cc13324, x64
  PC, AMD `atio6axx.dll`, glow, 125 %): at install the caption was dark
  (#0a0a0a) with DWM dark attribute 1 but the close button row light
  (#f1f4f4), a stale non-client paint; a focus flip fixed it.
  `text3_platform::repaint_caption(hwnd, now)` runs from `keep_title_bar`
  on the first frame after the first present on which the window is
  shown (`WS_VISIBLE`, not minimized; `IsWindowVisible` also asks the
  desktop, false in a session without one), and again at least 200 ms
  later (a frame is requested for then); never again for the window.
  Each repaint has the default window procedure draw the frame inactive
  and then as it is (`DefWindowProcW(WM_NCACTIVATE)`, not `SendMessageW`:
  through winit's procedure that would emit `Focused(false/true)` and
  clear egui's keys and modifiers), then `RedrawWindow` on the
  non-client region only (`RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW |
  RDW_NOCHILDREN`, window less client rectangle). Winit's procedure gets
  no activation or focus message. Each repaint writes a report entry
  ("shown, caption repainted", "caption repainted again").
  `title_bar_report_path` trims ASCII whitespace (cmd's `set X=1 &&`
  stores `1 `). The report head now names the colour theme: the owner's
  report said theme System yet preference Dark on a light system; the
  only paths to that are a chosen bundled dark colour theme
  (`set_override` sets the preference from the palette's darkness while
  `settings.theme` stays System) or Windows high contrast (reported
  false). No feedback loop: winit's `set_theme` changes neither
  `current_theme` nor `ThemeChanged`, and egui's system theme comes from
  `should_use_dark_mode` (reported Light).
  Tests: report path trimming; Windows test window: hidden and
  minimized give `Hidden` and send nothing; shown, repaints at the first
  call and at +200 ms only (`More` with the remaining wait between,
  `Done` after), no `WM_NCACTIVATE`, `WM_ACTIVATE`, `WM_SETFOCUS` or
  `WM_KILLFOCUS` to the window's procedure (also for the foreground
  branch), foreground window kept, `WM_NCPAINT` on each repaint where
  the desktop is visible. Verified in the Windows 11 ARM VM (gnullvm):
  `text3-platform` and `text3-app` clippy pass; `text3-platform` tests
  pass over SSH and, with the `WM_NCPAINT` check forced on, in the
  desktop session.
