### Added
- Optional Vim key mode: choose Vim under Settings › Keyboard shortcuts › Key mode, or toggle it with the Vim Key Mode command (off by default). The status bar shows NORMAL, INSERT or VISUAL with the pending keys, the caret is a block in Normal and Visual mode and a bar in Insert mode, screen readers announce mode changes, and the layer steps aside while an input method is composing.
## Status
- #959 (slice 2 of #930): setting, Tools › Vim Key Mode command, status segment, caret shape, IME bypass, announcements, too-large notice and the "Vim mode" wiki page, on top of the key-state machine of #958. `/`, `n`, `N` and the `:` line are slice 3.
  Visual mode ends when a click, Page Up/Down, a menu command or an edit
  changes the selection, so an operator acts only on text shown as
  selected (`Editor::vim_sync`); arrows, Home and End extend it; a pending
  operator is dropped when the caret moves some other way.
