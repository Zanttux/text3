### Fixed
- Vim mode: `d`, `c` and `y` followed by a search (`/`, `?`, `n`, `N`) now act up to the match, as in Vim. Before, the typed pattern ran as commands and changed the text (#1269).

## Status
- #1269: an operator waits for its search (`KeyCode::SearchTo`, `text3-core/src/vim.rs`), one undo step; `.` does nothing after it. Escape, an empty or unmatched pattern, a changed document, a caret moved by other means, another pane or a left prompt drop the operator. In a slow frame input is also cut after `n` and `N` outside Insert mode. Still open: search in Visual mode and other unsupported keys after an operator (`f`, `t`, `i`, `a`, `^`, `%`) still run what follows as commands. Not tried by hand in a window.
