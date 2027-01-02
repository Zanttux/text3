### Added
- Vim mode: the motions `f`, `F`, `t` and `T`, the text objects `iw`/`aw`, quotes and `()`, `[]`, `{}`, `s`, `S` and `C`, and `/`, `?`, `n`, `N` in Visual mode.

### Fixed
- Vim mode: a command that is not supported no longer lets the keys or text after it run as commands and change the text (#1276, #1289). Where text would follow, keys are ignored until Esc and the status bar says so. The Insert key now starts Insert mode from Normal mode.

## Status
- Vim mode takes an unsupported command with all its keys and says when keys are ignored; `f`/`t`, the common text objects, `s S C` and Visual search work (#1276, #1289).
