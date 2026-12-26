### Fixed
- Text on a find match is easier to read in Solarized Light, Solarized Dark,
  Nord and Tomorrow Night (at least 4.5:1). Matches in Text³'s own light,
  dark and high-contrast themes get the thin outline too.

## Status
- #965: those four themes set their own `match`; `find_match_cue_is_visible`
  also covers Text³'s own palettes and body text on the fill. The outline
  colour is computed once per paint, not per row. Follow-up to #988.
