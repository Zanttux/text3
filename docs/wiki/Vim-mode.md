# Vim mode

Text³ can take its keys the way Vim does. It is off by default, and
while it is off nothing in the typing path changes. This page lists
what works and what does not; it is a small, honest subset, not a copy
of Vim.

## Turn it on

- **Settings › Keyboard shortcuts › Key mode**: choose **Vim** (the
  other choice, **Standard**, is the default), or
- **Tools › Vim Key Mode** (also in the command palette).

The choice is saved. The editor then starts every tab in Normal mode.

## What you see

- The status bar's left end shows the mode in words: **NORMAL**,
  **INSERT**, **VISUAL** or **VISUAL LINE**, with the keys you have
  typed so far after it (for example `2d`). The words, not a colour,
  carry the meaning.
- The caret is a block in Normal and Visual mode and a thin bar in
  Insert mode.
- Screen readers announce "Normal mode", "Insert mode" and so on when
  the mode changes. The caret and selection are the real ones, so a
  screen reader follows every motion.

## What works

- **Modes**: Normal, Insert, Visual (`v`) and line-wise Visual (`V`).
  `Esc` returns to Normal and clears anything pending.
- **Motions**: `h j k l`, `w b e`, `0 $`, `gg G`, all with a count.
- **Operators**: `d`, `c` and `y` with a motion or doubled (`dd`, `cc`,
  `yy`), with counts.
- **Editing**: `x`, `p`, `P`; `i a I A o O` to start Insert mode;
  `.` repeats the last change.
- **Undo**: `u` undoes and `Ctrl+R` redoes, using the editor's own
  history. A Normal-mode command is one undo step and so is a whole
  Insert session.
- Visual mode is inclusive, as in Vim: the selection includes the
  character under the block caret, in both directions, and line-wise
  Visual selects whole lines with their line breaks. Copy, Cut, Find in
  selection and the Tools commands act on exactly what `y` or `d` would.
- **Counts that would make too much text** (a huge `p` count) are
  refused with a notice in the status bar; nothing changes.

## How it sits with the rest

- Chords with Cmd, Ctrl or Alt are never taken by Vim mode, in any
  mode: Save, Find, Copy, the command palette and the menus keep
  working. The one exception is `Ctrl+R` in Normal mode (redo).
- Arrow keys, Home, End, Page Up and Page Down work in every mode. In
  Visual mode the arrows, Home and End extend the selection. A
  selection made in any other way (mouse, Shift+arrows, Select All, a Find
  match) becomes the Visual selection, and Visual mode ends when the
  selection goes away, so `d` only deletes text that is shown as selected.
- `Esc` belongs to Vim mode while it is on, so it does not leave the
  editor. Press F6 (Focus Next Region, see [Keyboard shortcuts](Keyboard-shortcuts)) to move focus out of the editor; screen reader users should know that Esc does not do it here.
- While an input method (IME) is composing text, Vim mode steps aside,
  so composed text is never taken for commands.
- With several carets, Insert mode types at all of them as usual;
  Normal-mode commands act on the main caret, and `Esc` returns to one.

## What does not work (yet or at all)


- Not yet: `/`, `n`, `N` and the `:` command line. Use Find and the
  menus for now.
- Not planned: macros (`q`, `@`), named registers (only Vim's one
  unnamed register, separate from the system clipboard), marks, text
  objects (`iw`, `i"`), block Visual mode, `:s`, `:set`, key mappings,
  plugins, splits and Vimscript.
