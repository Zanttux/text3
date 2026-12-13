### Changed
- Large Markdown files with a broken construct (a table the parser cannot make sense of) no longer jump to ten times the memory while you type; colours near the error are checked again when typing pauses.

## Status
- Markdown in chunks with a syntax error in the document itself (#680): an edit is analysed in chunks all the same and flagged as may-differ (`Chunked::approximate`), so the worker settles it when typing pauses; the analysis from scratch is then that of the whole document, whose trees are dropped once its spans and folds are taken (`Highlighter::whole`). Typing a broken table into 2 MiB: heap 164 → 17 MiB, 253 → 6 ms a key; the settle pass costs a full parse (about 3 s with the chunk pass before it) with its trees held only while it runs.
