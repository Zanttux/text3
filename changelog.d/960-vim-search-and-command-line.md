### Added
- Vim key mode: `/` and `?` search (the matches are highlighted as you type, Enter jumps, Esc cancels), `n` and `N` step through them and wrap around the document, and the `:` command line runs `:w`, `:q`, `:wq` (also `:x`), `:e` (with or without a path) and `:42` (go to line). `:q` asks about unsaved changes like Close Tab; unknown commands say so in the status bar.
## Status
- #960 (slice 3 of #930): search and command line for Vim mode, on top of #958 and #959. `*` and `#`, search as an operator motion and `:s` are not done.
