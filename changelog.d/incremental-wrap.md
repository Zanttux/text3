### Changed
- Word wrap now works in documents of any size the editor opens; before,
  documents over 1 million characters were shown unwrapped. Typing
  re-flows only the lines it changes, and re-flowing a large document for
  a new window width happens in the background.

## Status
- Incremental word wrap (2026-11-30): `RowMap::update` (text3-core::wrap)
  re-wraps only the lines an edit touched, using the new
  `Document::edits_since` (the edit log behind `map_since`); folds next to
  the edit are taken in, folds changed elsewhere fall back to a full
  build. Rows are packed into 12 bytes (u32 line/start/end, last-row bit)
  and the line index into u32. A fresh wrap (first wrap, new width, folds
  toggled) of a document over 2 M characters runs on a background thread;
  meanwhile the rows already there (older width) or plain lines are shown.
  The 1 M-character limit is gone (cap: `wrap::MAX_CHARS`, 2^31 chars).
- Core timing (release, Apple M5, 50 MB of 108-char lines at 80 columns):
  full build 274–334 ms (925 925 rows); a keystroke's update 34 µs, an
  Enter 0.24 ms. Tests: 1 200 random edits incl. undo/redo and following
  folds equal a full build (15 000 in a one-off stress run); the view
  wraps 1.5 M and 2.5 M character documents (the latter in the
  background) and updates them in place.
- Workloads (`scripts/bench/workloads.py`, new type/scroll 1 MB and 10 MB
  in the full set), release builds of main 874fc53 and this branch built
  the same way, 2 rounds × 3 runs, medians. Wrap off: unchanged (ui p95
  and peak RSS within ±0.3 ms / ±0.5 MiB at 1, 10 and 50 MB). Wrap on
  (main left these files unwrapped, so this is the cost of wrapping them):
  ui p95 type 0.6→0.7 / 4.3→4.6 / 4.9→5.1 ms and scroll 3.0→3.6 /
  3.3→4.1 / 3.3→4.2 ms at 1 / 10 / 50 MB; peak RSS +0.2 / +14 / +20 MiB
  (type) and +2 / +4 / +12 MiB (scroll); 1 MB first text shown 37→57 ms
  (one 6 ms wrap at open plus run-to-run noise of about ±10 ms). Binary
  +38 KB.
- Not done: re-wrapping incrementally when only folds change (a fold
  toggle re-wraps the document, in the background above 2 M characters);
  no on-screen check of the background switch in a 50 MB file beyond the
  workloads.
