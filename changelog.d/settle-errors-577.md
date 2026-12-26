### Performance
- Large Markdown files with a syntax error (such as a half-typed table):
  after a typing pause, colours are checked from near the error on, not
  from the start of the file again.

## Status
- #577 (part): settling 2 MiB of Markdown with a syntax error its chunks
  cannot keep (#680). `bench_settle`, macOS arm64, release, one session,
  main → this change: broken table in the middle of the document
  1257 → 263 ms (target 300 ms met); broken table at its start
  490 → 390 ms (target not met). The other three cases are within 2 %
  (190 → 191, 165 → 168, 214 → 217 ms), typing and first analysis
  (`bench_markdown_chunks`) as on main. `Chunked::clean` marks the chunks
  before the error; `Highlighter::tail` parses only from a heading three or
  more chunks before it, under its enclosing headings, and falls back to the
  whole document when the error reaches further back. Both queries stop
  after the last node they can match (`layers::highlights_end`). Left: with
  the error at the start of the file, the block grammar's parse alone takes
  about 310 ms, so 300 ms needs a cheaper parse there. Fuzz with the final
  code: `long_edit_fuzz` seed 20261225, 8000 rounds in each of its three
  modes, and `errors_parsed_from_near_them_equal_the_whole_document` with
  25000 rounds, all equal to a fresh whole-document analysis. No UI
  strings, no new crates. RSS is #821.
