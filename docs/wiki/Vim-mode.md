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
- **Motions**: `h j k l`, `w b e`, `0 $`, `gg G`, and `f F t T` with the
  character to find on the line, all with a count.
- **Operators**: `d`, `c` and `y` with a motion or doubled (`dd`, `cc`,
  `yy`), with counts.
- **Text objects**, after an operator or in Visual mode: `iw` and `aw`;
  `i"` `a"` `i'` `a'`; `i( a( ib ab`, `i[ a[` and `i{ a{ iB aB` (either
  bracket of a pair names it). A count takes more words or the pair
  further out. Quotes and words are looked for on the caret's line only,
  and brackets inside quotes or comments count like any other.
- **Editing**: `x`, `p`, `P`; `i a I A o O` (and the Insert key, as `i`) to start Insert mode;
  `s`, `S` and `C` (as `cl`, `cc` and `c$`), also in Visual mode, where
  `S`, `C` and `R` change whole lines;
  `.` repeats the last change; a closing
  bracket Text³ put in counts once you type it yourself. After an Insert
  session in which something else changed the text (Tab, Paste, typing over
  a selection or at several carets) it does nothing, rather than repeat a
  part of it.
- **Undo**: `u` undoes and `Ctrl+R` redoes, using the editor's own
  history. The caret goes to the start of the change. A Normal-mode command is one undo step and so is a whole
  Insert session.
- Visual mode is inclusive, as in Vim: the selection includes the
  character under the block caret, in both directions, and line-wise
  Visual selects whole lines with their line breaks. Copy, Cut, Find in
  selection and the Tools commands act on exactly what `y` or `d` would.
- **Search**: `/` searches forward and `?` backward, using Find's
  matches (the same highlights and the same Match case, Whole word and
  Regular expression options). The match is shown as you type; Enter
  stays on it and `Esc` goes back to where you were. `n` repeats the
  search in the same direction and `N` the other way, with a count, and
  both wrap around the document. The status bar says which match you are
  on, or that the pattern was not found. The search line is a real text
  field named "Search"; the pattern is plain text unless Regular
  expression is switched on in Find.
- **Search as a motion**: `d`, `c` and `y` take `/`, `?`, `n` or `N`,
  with a count (`d2/foo`), and act up to the match, as in Vim; a match
  at the start of a line keeps that line, and from the line's indent
  takes whole lines. Enter on an empty search line repeats the last
  search. With `Esc` or no match nothing changes, and
  leaving the search line by moving the caret or going to another pane
  gives the command up. `.` does not repeat such a command.
- **Search in Visual mode**: `/`, `?`, `n` and `N` move the end of the
  selection to the match. The selection moves when you press Enter.
- **Command line**: `:` opens a one-line field named "Command line"
  above the status bar. `:w` saves, `:q` closes the tab (asking about
  unsaved changes like Close Tab does), `:wq` and `:x` save and close,
  `:e` opens the file dialog and `:e path` opens that file, `:42` goes to
  line 42. `:q!` and `:w path` are deliberately not commands, so
  nothing is discarded or written by a slip. Anything else shows "Not a
  Text³ command" in the status bar.
- **Macros**: `q` and a letter or digit records the keys that follow,
  which work as usual meanwhile; `q` ends it. `@` and the name plays it,
  with a count (`5@a`), and `@@` plays the last one again. A capital
  (`qA`) adds to the macro, and a macro may call others or itself. It
  ends at the first command that cannot be carried out, so `99@a` stops
  at the end of the text, and it is one undo step. The status bar shows
  `qa…` while recording. Brackets are not closed for you then, so that the
  macro types what you typed. Searches and `:` cannot be played back, nor
  can what the mouse, arrow keys and menus did to the text or the caret:
  a macro with one is not recorded, and the status bar says so when you
  end it. Macros belong
  to the pane they were recorded in and are forgotten with its tab; they
  are not the macros of the Tools menu. One that runs for more than two
  seconds, or adds more than 64 MiB, is stopped.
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
  With several selections (Select All Occurrences, Select Next), Visual
  `d`, `x` and `c` act on every one; `y` copies the main one.
  `V`, a count, `g` or a motion first drops the other selections, so what
  follows acts on the main one only.

## What does not work (yet or at all)

A command that is not listed on this page changes nothing, and the keys
that belong to it are taken with it: the letter after `i`, `'`, `r`,
or `m`, and the motion or object after `>`, `gU`, `!` and the like.

Some commands are followed by typed text or more commands. After these
Text³ ignores every key, says "Nothing was changed. Press Esc to
continue." and shows the command with `…` in the status bar until `Esc`:

- a `c` that cannot be carried out (not supported, nothing to act on, no
  match, or no earlier search), and a `!` that cannot;
- `R`, `gi`, `gI`, `gR`, `gh`, `gH`, `Q`, `gQ`, and `I` and `A` in
  Visual mode;
- `q:`, `q/`, `q?` and `q"`;
- `v` or `V` between an operator and its motion, and `Ctrl+V` in Normal
  mode on macOS (elsewhere it is Paste);
- a command after `"` and a register's name, other than `p`, `P`, `x`,
  `X`, `D`, `Y`, `d` and `y`, which are only skipped. Only the unnamed
  register exists.

`:` after an operator or in Visual mode, and `!`, open a command line
whose command does not run; Enter says so.

- Not yet: `*` and `#`, `D`, `J`, and `:` commands on a Visual selection.
- Not planned: named registers (only Vim's one
  unnamed register, separate from the system clipboard), marks, other
  text objects (`ip`, `it`, `iW`), `;` and `,`, block Visual mode, `:s`, `:set`, ex ranges, key mappings,
  plugins, splits and Vimscript.
