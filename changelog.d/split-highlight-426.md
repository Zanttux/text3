### Fixed
- After a split view is restored at start-up, every pane shows its file
  with syntax colours right away, not only the pane that has focus.

## Status
- #426 (2026-12-03): restored split highlighted only the focused pane.
  `update_syntax` asked the worker for the active tab alone, so a pane
  whose tab had never been active stayed plain until it got focus. It
  now asks for the tab in each pane (active first, at most
  `MAX_PANES`), once per revision as before, so typing in one pane adds
  no work for the others; per frame each other pane costs a language
  lookup and two map lookups, no allocation. Without a split nothing
  changes. Test: `a_restored_split_highlights_every_pane` (session
  saved with `split=right`, two .rs files, focus 0 and 1, restored into
  a headless window: both panes get spans of their current revision and
  the focus does not move; on main the unfocused pane had none after
  10 s). No new strings.
