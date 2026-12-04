### Changed
- The Tab key follows the file's own indentation: in a Rust or Python
  file indented with four spaces the status bar shows "Spaces: 4" and Tab
  inserts four spaces, and Makefiles and Go files indented with tabs stay
  on tabs. Tab characters are still drawn at the tab width from Settings.
  Files without indentation use the settings as before; `.editorconfig`
  or the status bar's indentation choice overrides the file.

## Status
- #563 indentation detection: `text3_core::indent::guess` reads the
  leading whitespace (at most 256 characters a line) of the first 1,000
  lines: tab-indented vs lines with two or more leading spaces; lines
  after one ending in `(`, `,` or `\` are skipped; the width is the most
  common increase of 2–8 columns, ties to the smaller; a tie between tabs
  and spaces or no indentation guesses nothing. Makefiles
  (`Makefile`, `makefile`, `GNUmakefile`, `*.mk`) always guess tabs.
  Order: status-bar choice, `.editorconfig`, the guess, settings. The
  guessed width sets the inserted (and outdented) indentation only; the
  drawn tab width stays the status-bar choice, `.editorconfig` or
  settings (`Shell::tab_width_of`). Worked out once per file in
  `Shell::tab_indent` (also at the top of `status_bar`, so the first
  frame is right) and again after Convert Indentation, Revert and Reopen
  with Encoding; about 0.08 ms for 1,000 lines (release, M-series).
  Nothing is written to the file. No global opt-out, deliberately.
  Tests `indentation_follows_the_file` and the `indent::tests` samples.
