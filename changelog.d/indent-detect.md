### Fixed
- A file keeps its own indentation: a Rust or Python file indented with
  four spaces now shows "Spaces: 4" in the status bar and the Tab key
  inserts four spaces, while Makefiles and Go files indented with tabs
  stay on tabs. Files without indentation use the settings as before, and
  `.editorconfig` and the status bar's choice still come first.

## Status
- #563 indentation detection: `text3_core::indent::guess` reads the
  leading whitespace of the first 1,000 lines (tab-indented vs lines with
  two or more leading spaces; the most common 2–8 column step for the
  width, ties to the smaller; a tie between tabs and spaces or no
  indentation guesses nothing). Order: status-bar choice, `.editorconfig`,
  the guess (`editorconfig::Indent::or_guess`), settings. Worked out once
  per file in `Shell::tab_indent` and again after Convert Indentation;
  about 0.08 ms for 1,000 lines (release, M-series). Nothing is written to
  the file. Tests `indentation_follows_the_file` (Rust CRLF, Python, YAML,
  Makefile, Go; save keeps bytes) and the `indent::tests` samples.
