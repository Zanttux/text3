### Changed
- Settings › Appearance is one short page: a Theme drop-down (the Text³
  themes, the bundled themes and your own, each with a colour sample),
  the editor Font and Font size, moved there from Editor, and one preview
  that shows the chosen theme, font and size together. Arrow keys move
  through the theme list, and the theme changes when you press Return or
  click.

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
  named. Docs: FONTS.md, BENCHMARKS.md, THEMES.md. No new setting
  (no line spacing) and no new strings. Tests: names, focus order, Match
  system description, Dark chosen with Down and Return (browsing alone
  changes nothing), theme groups, 40 pt preview does not widen the page.
  G1 review on the issue.
