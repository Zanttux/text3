### Editing
- Distraction-free mode (View › Distraction-Free Mode; F11, on macOS
  Ctrl+Cmd+Shift+F): full screen with only the text, in a centred column
  about 80 characters wide; tabs, status bar, side panels, menus in the
  window and line numbers are hidden. The find bar, the palette and
  dialogs still appear, status messages show briefly at the bottom, and
  Escape leaves once nothing else needs it. The Notepad++ preset's
  full-screen key does the same.

## Status
- Distraction-free mode (roadmap Could): `MenuAction::DistractionFree`
  (Check::Toggle, F11 / Ctrl+Cmd+Shift+F, Notepad++ id 44032),
  `focus_mode` (remembers whether the window was already full screen),
  hidden tab strip, status bar, in-window menu, outline, folder search
  and split; `ViewOptions::gutter`; centred 86-column area; status chip
  (3 s, announced); `focus_mode_escape` gives Escape to dialogs,
  palette, windows, find bar, text fields, cursors and selection first
  (test). Screenshot-checked on macOS. G1 designer review: approve with
  changes, all done except window size restore beyond full screen
  (egui restores it).
