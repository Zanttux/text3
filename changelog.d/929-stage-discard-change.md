### Added
- Edit › Go To › Stage Change and Discard Change, also in the editor's
  right-click menu when the caret is in a changed line and in the command
  palette. Discard puts the committed lines back as one undoable edit and
  does not write the file; Stage writes only that change into the Git
  index, from the text in the editor, and does not touch the file. The
  status bar says what happened and why when it could not (no `git`, index
  locked, merge conflicts, file not UTF-8).

## Status
- #929: first slice. Stage runs the local `git` plumbing only on the
  command (ADR 0008, D59); the change marks still never start `git`.
  12 new strings in all 26 locales. Not done: change numbers in the menu
  item names, a tip for why the commands are greyed, a stale-file message.
  Stage Change is not offered in the Mac App Store build. No start-up path touched; nothing new on the first frame.
