### Performance
- Typing in a large Markdown file on macOS keeps about half as much extra
  memory as before (2 MiB file: about 4 MiB instead of 9).

## Status
- #821: the syntax worker's text buffers are made with 1/64 of room, so
  typing no longer grows a 2 MiB block into a new one at keys 2 and 3.
  `outline_memory` (outline closed, release, macOS): growth after 20
  characters +2.5 to +5.1 MiB (main +7.0 to +9.4), at most 8 % of the
  size after opening, so the ~10 % goal is met; no CPU regression per key
  (docs/performance/typing-memory.md). No UI strings, no new crates.
