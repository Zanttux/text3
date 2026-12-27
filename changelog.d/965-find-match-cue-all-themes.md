### Fixed
- Find matches are easy to see in every bundled theme: the match gets a
  1 px outline where its fill is under 3:1 against the background (Classic,
  Solarized, Dracula, Nord, Gruvbox Dark, Tomorrow Night). Text colours are
  unchanged. Thanks to @jay23606 (#988).

## Status
- #965: `find_match_outline` checks the effective match fill (the default
  included, not only a theme's `match`); `find_match_cue_is_visible` now
  requires a 3:1 cue in every bundled theme. Test `find_match_cue_is_visible`.
  No UI strings.
