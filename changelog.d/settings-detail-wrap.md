### Fixed
- Settings: an explanation that wraps to several lines (such as the one
  under “Remember unsaved changes on exit”, or longer translations)
  pushes the next setting down instead of drawing over it.

## Status
- #318 Settings detail rows (2026-12-01): `setting_detail` and the "Match
  system" theme detail share `detail_text`, which lays the muted text out
  top-down in a frame indented to the check box's text (no horizontal
  row, which centred several lines on one line's height). The indent now
  applies too. Headless test `wrapped_details_push_the_next_row_down`
  lays out General and Appearance in en-US, fi-FI and de-DE and checks
  that each detail ends above the next row. Screenshots before/after
  from the Linux VM (Xvfb).
