### Fixed
- Settings: the section names on the left are left-aligned, and the list
  is as wide as the longest name in your language, so nothing is cut off.
- Settings › Keyboard Shortcuts: the shortcut and button columns line up
  across all menu groups and stay at the right edge; a long command name
  wraps onto a second line instead of pushing the keys aside.

## Status
- #361, #363 Settings list and shortcut table (2026-12-02): the section
  list's items are laid out left to right with the text 8 px in and
  vertically centred, its width measured from the widest translated name
  (140–200 px, wrapping beyond); the page's minimum width is 440 px. The
  shortcut table measures one set of columns per frame across all groups
  (`shortcut_columns`: widest shortcut ≥ 64 px, Change + Reset always
  reserved, the name takes the rest ≥ 120 px), names and the recording
  prompt wrap inside their columns, the buttons are 24 px tall, and the
  page scrolls sideways only below the minimum. Tests: tab text inset and
  centring in en-US, el-GR, fi-FI and ja-JP; keys column x shared by
  every row, names never reach the keys, the prompt does not move the
  column, in en-US, fi-FI, el-GR and uk-UA. G1 review on the issues.
