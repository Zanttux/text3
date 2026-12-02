### Fixed
- Local History keeps the version a file had when you opened it: the first
  save stores that version as well as the saved one, so you can always go
  back to how the file was before you edited it. Copies stay byte-exact;
  how long versions are kept is unchanged.

## Status
- #367 Local History keeps the opened version (2026-12-02):
  `text3_io::save_replacing` returns `Written { before, after }`, the
  bytes the save replaced (already read for the conflict check) and
  wrote, so the save path does no extra I/O and history no longer
  re-reads the file. `Editor` keeps them only up to
  `history::MAX_FILE_BYTES` and hands them over once
  (`take_saved_bytes`). `record_history` starts a background thread that
  first joins the previous one, so versions land in save order;
  `HistoryStore::record_save(before, after)` skips each side when it
  equals the version stored just before it or is too large, so the first
  save adds two entries and later saves one. Writes are serialized per
  store (shared mutex), named after the newest stored version, and never
  replace a version file (`text3_io::write_new`: hard link of a synced
  temporary file, retrying the next millisecond). Retention and purge
  unchanged. `main.rs` now prints a stderr warning when the History
  folder cannot be opened. Store path on Windows:
  `%LOCALAPPDATA%\text3\History` (next to `Recovery`). Tests: store
  (original + saved, no duplicates, second save one entry, retention,
  size limit on each side, concurrent records, no clobber), editor
  hand-over and size limit, shell save/overwrite/Save As then history
  list.
