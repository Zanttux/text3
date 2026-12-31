### Changed
- Home (and Cmd+Left on macOS) goes to the first character of the line's text, and pressed again to the start of the line, also with Shift and several carets (#1195).

## Status
- #1195: with wrapping, on a line's later rows Home goes to the row's start as before. Macros recorded before keep going to column 0. In Vim's Normal and Visual modes Home stays the line's start.
