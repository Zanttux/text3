### Fixed
- The right-click menu on a misspelled word opens at its full width:
  Add to Dictionary, Ignore in This Document and the suggestions stay
  on one line in every language instead of breaking in the middle of a
  word. A very long suggestion ends in "…" and is inserted whole.

## Status
- #413 (2026-12-03): spelling context menu wrapped mid-word. `spell_view`
  returned the spelling part only once a popup was already open, using
  the caret from before the right-click, so egui's sizing pass measured
  the menu with Cut/Copy/Paste/Select All only and the spelling items
  arrived a frame later inside that width (about 65 px). Now the shell
  also works it out on the right-click frame, and while the menu is open,
  whenever its spelling part (word and suggestions) differs from what it
  was drawn with, the popup is measured again unseen
  (`Popup::sizing_pass`) and the frame run again (`request_discard`)
  before it is shown.
  Menu text uses `TextWrapMode::Extend`; suggestions are capped at
  320 pt with truncation, a tooltip only when cut, full word as the
  accessible name. G1 review on the issue (build with changes). Tests:
  `the_spelling_menu_is_one_line_from_its_first_frame` (headless window
  with AccessKit, en-US/hu-HU/de-DE: every item one row and ending at
  Paste's right edge on each frame shown, at most 2 passes opening and
  1 closing; on main Add/Ignore were 45/60 pt high against Paste's 20) and
  `a_long_suggestion_is_cut_short_but_inserted_whole`. No new strings.
