### Added
- Vim mode: the motions `f`, `F`, `t` and `T`, the text objects `iw`/`aw`, quotes and `()`, `[]`, `{}`, and `/`, `?`, `n`, `N` in Visual mode.

### Fixed
- Vim mode: an unsupported key after an operator, or `/` or `:` in Visual mode, no longer lets the keys after it run as commands and change the text (#1276).

## Status
- Vim mode takes an unsupported command with all its keys; `f`/`t`, the common text objects and Visual search work (#1276).
