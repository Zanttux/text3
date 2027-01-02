### Added
- Vim mode: macros. `qa` records, `q` ends it, and `@a`, `5@a` and `@@` play it, as one undo step (#1290).

## Status
- #1290: Vim macros, in `text3-core/src/vim/macros.rs` and `Editor::vim_play`. Searches, `:` and the mouse cannot be part of one.
