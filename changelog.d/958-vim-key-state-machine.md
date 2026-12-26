### Added
- Groundwork for an optional Vim key mode: a UI-independent key-state machine in the core (Normal, Insert and Visual modes, the motions h j k l w b e 0 $ gg G with counts, operators d c y, x, p/P, i a I A o O, u, Ctrl+R and `.` repeat). Nothing is wired into the editor yet and nothing changes for anyone.
## Status
- #958 (slice 1 of #930): `text3-core/src/vim.rs`, no new crate or setting; the machine is only built when a host turns the mode on (it holds no heap until used). Tested headless on small LF and CRLF buffers with counts, `.`, multi-byte text, empty-buffer edges and a random-key no-panic run. Slices #959 (wiring) and #960 (`/`, `:` bar) remain.
