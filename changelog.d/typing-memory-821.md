### Performance
- Typing in a large Markdown file keeps less memory when the machine is busy: each key sends the
  window only the colours it changed, not a new copy of the whole
  document's colours and folds, and the highlighter reuses its buffers
  between keys instead of making new ones.

## Status
- #821 (part): after typing 20 characters in 2 MiB of Markdown
  (`outline_memory`, outline closed, release, macOS), resident memory
  grows by 7.4–9.4 MiB in every run; main grew 8.4–19.2 MiB on an idle
  machine and 14–15 MiB with the other cores busy. Per-key worker time
  is 4–11 % lower (docs/performance/typing-memory.md). The syntax worker sends a
  span patch (`SpanPatch`) and leaves out unchanged folds
  (`Highlighted::folds_same`); the text, fold, heading and line-index
  buffers of the replaced analysis are reused (`Highlighter::recycle`) and
  freed after a 2 s pause. The ~10 % goal (+6.6 MiB) is not met: the
  remaining +9 MiB also shows in main's best runs and comes from
  elsewhere; `malloc_zone_pressure_relief` returned nothing. No UI strings, no new crates.
