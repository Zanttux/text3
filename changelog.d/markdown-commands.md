### Markdown
- Edit › Markdown formats Markdown source: Bold (Cmd/Ctrl+B), Italic
  (Cmd/Ctrl+I), Inline Code (Cmd/Ctrl+E), Link (Cmd/Ctrl+K: `[text]()`
  with the caret ready for the address), Heading (cycles # → ## → ### →
  none), Bulleted, Numbered and Task List, and Quote. Running a command
  again removes its formatting; a caret in a word formats the word; list
  commands replace another list marker; one undo step, also with several
  cursors. In other files the shortcuts do nothing.

## Status
- Markdown formatting commands (roadmap Could): `text3_core::markdown_edit`
  (toggle_wrap with `**`/`__`, `*`/`_` and bold+italic, link without
  placeholder text, heading cycle, line prefixes; tests),
  `Command::Markdown(MdCmd)` (recorded in macros), Edit › Markdown
  submenu (9 items), shortcuts Mod+B/I/E/K, enabled in Markdown source
  only and never while a text field has focus; heading level announced in
  the status bar. G1 designer review: approve with changes, all done.
