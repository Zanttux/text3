# Change marks, stage and discard

When a file is in a Git work tree, a thin bar at the left edge of the
gutter marks the lines you changed since the last commit: a solid bar for
added lines, a striped one for changed lines and a small triangle where
lines were deleted. Hover a bar for a short description. Turn the marks
off in Settings › Editor under **Mark changed lines in the gutter**.

Text³ reads the committed version itself and never starts the `git`
program for the marks, so opening a downloaded project runs nothing from
its Git configuration.

## Go to a change

**Edit › Go To › Next Change** and **Edit › Go To › Previous Change** move
the caret to the next or previous change and say which one in the status
bar ("Change 3 of 7, line 41, changed"). Tools › Compare › **Compare with
Committed Version** shows the whole file against the last commit.

## Stage or discard the change at the caret

Put the caret in a changed line (or on the line after deleted lines, where
Next Change lands) and choose
**Edit › Go To › Stage Change** or
**Edit › Go To › Discard Change**. Both are also in the editor's right-click menu
when the caret is in a change, and in the command palette. They have no
default shortcut; give them one in Settings › Shortcuts.

- **Discard Change** puts the committed lines back in place of the change
  (or re-inserts deleted lines) as one ordinary edit. Undo (Ctrl+Z,
  Cmd+Z) brings your text back, so there is no confirmation. The file on
  disk is not touched until you save.
- **Stage Change** writes only that change into the Git index, from the
  text in the editor, even if you have not saved. The file on disk is not
  touched. The mark stays, because marks compare with the last commit.
  Staging the same change twice says it is already staged. This is the
  only feature that starts the `git` program; nothing else of the file is
  staged, and Text³ does not commit.

Stage Change works on UTF-8 files (with or without a byte order mark),
keeps the line ends the index already uses, and needs `git` on your PATH.
It says so in the status bar, and changes nothing, when `git` is missing,
another Git command holds the index lock, the file has merge conflicts,
or the file is not UTF-8. Both commands are greyed out when the file has
no committed version, is too large for marks or has no change at the
caret.

Not included: unstage, commit, staging single lines or a selection,
marks that tell staged from unstaged changes, and a diff panel.
