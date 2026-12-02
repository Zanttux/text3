### Fixed
- Local History keeps the version a file had when you opened it: the first
  save stores that version as well as the saved one, so you can always go
  back to how the file was before you edited it. Copies stay byte-exact;
  how long versions are kept is unchanged.

## Status
- #367 Local History keeps the opened version (2026-12-02):
  `text3_io::save_replacing` returns the bytes the save replaced (already
  read for the conflict check, so no extra read or latency on the save
  path); `Editor::take_replaced` hands them to `record_history`, whose
  existing background thread calls `HistoryStore::record_save(before,
  after)`. Each is skipped when it equals the version stored just before
  it, so the first save adds two entries and later saves one. Retention
  and purge unchanged. `main.rs` now prints a stderr warning when the
  History folder cannot be opened (it was silently disabled). Store path
  on Windows: `%LOCALAPPDATA%\text3\History` (next to `Recovery`).
  Tests: store (original + saved, no duplicates, second save one entry,
  retention), editor hand-over, shell save then history list.
