## Status
- #558 (2026-12-04): owner screenshot (Windows, dark, JSON file, "wgpu"
  with five short suggestions) showed the right-click menu at the
  suggestions' width with "Add to Dictionary" and "Ignore in This
  Document" split inside words. That is 0.2.4 behaviour: v0.2.4 was
  tagged before #415 (#413 fix), whose "### Fixed" entry in
  `spell-menu-413.md` already covers it for the next release, so no
  second user-facing entry. Reproduced headlessly by undoing #415
  (menu 57 pt wide, labels on three rows); main already sizes the menu
  to its widest item and never wraps its labels. New regression test
  `every_language_fits_the_spelling_menu_on_one_row_per_item`: all 26
  UI languages at 100 % and 150 % scale, the owner's five suggestions;
  each item is at least as wide as its unwrapped label, lays out as one
  galley row at the width shown, is one line high, and every label
  (including No suggestions) stays within `MENU_TEXT_MAX_WIDTH`
  (320 pt), so no word-boundary wrap path is needed. Widest label
  today: hu-HU "Kihagyás ebben a dokumentumban", 207 pt. The test fails
  on the 0.2.4-style menu. No code path or string changed.
