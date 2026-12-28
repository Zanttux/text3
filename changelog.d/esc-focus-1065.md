### Fixed
- Esc in the text no longer makes the editor stop taking keys: what you type next goes into the text.

## Status
- Esc focus (#1065): the editor now always keeps Esc from egui, which cleared the focused widget when there was one caret and nothing to close; typed text was lost until an arrow key, a click or an app switch. F6 still leaves the editor. Regression test `escape_keeps_the_keyboard_in_the_text`; found in the macOS session for #653.
