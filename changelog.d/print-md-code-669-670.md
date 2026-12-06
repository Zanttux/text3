### Fixed
- Printing a Markdown preview: Chinese, Japanese and Korean text keeps its full width on paper, in code blocks and inline code too.

### Changed
- Printing a Markdown preview: a wrapped line in a code block continues slightly indented, so it no longer looks like a new line.

## Status
- Markdown print (#669, #670): CJK runs are drawn with the CJK face egui measured them with (a third print font) and lowered as egui lowers that face on screen. Code blocks are laid out on paper narrower by a hanging indent (1.2 em, about two characters), and the page moves their continuation rows right by it.
