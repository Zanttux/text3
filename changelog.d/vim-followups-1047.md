### Fixed
- Vim key mode: `dw` on the last word of a line no longer takes the line break
  and the indentation of the next line along, and `de` at the end of the last
  word keeps the last line break of the file.
- Vim key mode: `u` and Ctrl+R leave the caret at the start of the change, so
  `dwu.` acts on the same word again (#1047).
- Vim key mode: Copy and the arrow keys in Insert mode no longer make a count
  and `.` forget what was typed (#1048).

## Status
- Vim key mode: caret after undo (#1047), Insert session kept by keys that
  change nothing (#1048), and a test that compares every operator and paste
  with an independent model from every caret (#1044). The test found two bugs
  in `dw` and `de`, both fixed.
