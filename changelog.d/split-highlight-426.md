### Fixed
- After a split view is restored at start-up, every pane shows its file
  with syntax colours right away, not only the pane that has focus.
- A file too large to highlight (over 8 MB) with a known language no
  longer keeps the window redrawing 60 times a second while idle.

## Status
- #426 (2026-12-03): restored split highlighted only the focused pane.
  `update_syntax` asked the worker for the active tab alone, so a pane
  whose tab had never been active stayed plain until it got focus. It
  now asks for the tab in each pane while the split is shown (not in
  distraction-free mode or behind a viewer), once per revision as
  before, so typing in one pane adds no work for the others. Per frame
  each other pane costs a tab and a language lookup (which for an
  untitled or unknown-extension tab copies up to 512 characters, as the
  active tab always has) and two map lookups. Without a split nothing
  changes. Review fix: a tab over `MAX_BYTES` with a known language
  counted as waiting for spans that never come, so the window asked for
  a frame every 16 ms (already so for the active tab on main); it is
  now plain like a tab without a language. Tests:
  `a_restored_split_highlights_every_pane` (session saved with
  `split=right`, two .rs files, focus 0 and 1, restored into a headless
  window: both panes get spans of their current revision and the focus
  does not move; on main the unfocused pane had none after 10 s),
  `a_pane_too_large_to_highlight_lets_the_window_idle` and
  `hidden_panes_wait_until_the_split_is_shown`. No new strings.
