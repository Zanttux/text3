### Editing
- Insert Text or Numbers… (Edit › Multiple Cursors), like Notepad++'s
  Column Editor: puts the same text, or a number sequence, at every
  cursor in one step. `1` counts 1, 2, 3; `10+5` and `10-1` set the step;
  `001` keeps three digits; `0x0A` and `0b01` count in hexadecimal and
  binary; start with an apostrophe to insert a number as text. A line
  under the field shows what will be inserted, or why not.

## Status
- Column Editor (roadmap Should): `text3_tools::sequence` (values,
  expand, literal `'`, minimum width, hex case, range errors; tests),
  `selection::insert_each` + `Editor::insert_at_cursors` (one undo
  step), `MenuAction::InsertAtCursors` in Multiple Cursors (no shortcut),
  palette input with a live note (AccessKit description; test). G1
  designer review: approve with changes, all done except palette keyword
  search ("column"), which the palette does not have.
