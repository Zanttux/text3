### Changed
- Settings › Appearance is one short page: a Theme drop-down (the Text³
  themes, the bundled themes and your own, each with a colour sample
  except Match system),
  the editor Font and Font size, moved there from Editor, and one preview
  that shows the chosen theme, font and size together. Arrow keys move
  through the open theme list, and the theme changes when you press
  Return or click. Explanations under a setting no longer widen the
  window in long translations.

## Status
- #362 Settings › Appearance redesign (2026-12-02): a 2-column grid
  (Theme, Match system detail, Open Themes Folder with wrapped file
  errors, Font, Font size, preview). `font_picker` is generalised into
  `grouped_picker` (rows of value, label, group and an optional swatch,
  separators between groups, an optional filter field, Up/Down/Return/
  Escape, and an accessible name), and the 16 theme radios become one
  Theme picker (`theme_rows`, `theme_swatch` with a 1 px control edge).
  `font_preview` draws the sample in the theme's syntax colours and is
  cut at the frame's width. The Theme, Font and Font size controls are
  named. While the list is open, Return and Space are taken before the
  drop-down's button sees them as a click (which closed the list
  unchanged), and Escape keeps the focus on the drop-down.
  `detail_text_at` wraps at the column's width, at most 440 px (el-GR
  Appearance had widened Settings to 818 px). The section list is
  measured in the button text style. Docs: FONTS.md, BENCHMARKS.md, THEMES.md. No new setting
  (no line spacing) and no new strings. Tests: names, focus order, Match
  system description, Tab to Theme then Space, Down, Down, Return
  chooses Dark (browsing alone changes nothing, Escape keeps the focus),
  theme groups, 40 pt preview does not widen the page, el-GR Appearance
  as wide as Shortcuts at the narrowest page. Not fixed here: in el-GR
  General and Editor still widen Settings through long check boxes and
  the unwrapped language note.
  G1 review on the issue.
