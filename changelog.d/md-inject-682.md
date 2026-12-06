### Fixed
- Code with a syntax error in a Markdown fence (or other embedded code) is coloured the same wherever it sits in the file, including in a large file analysed in chunks. Right after lines are added or removed above it, its colours may still differ until the editor's re-check when typing pauses.

## Status
- An injected layer parsed from scratch is parsed as if it began the text, then moved to its place (#682): Tree-sitter's error recovery counts the lines and bytes before a layer, so a C fence with an error parsed differently in a chunk (found by `long_edit_fuzz` seed 8). An incremental reparse after an edit above still parses in place; such layers have errors, so the settle pass replaces them.
