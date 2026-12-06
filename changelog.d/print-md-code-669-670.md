### Fixed
- Printing a Markdown preview: Chinese, Japanese and Korean text keeps its full width on paper, in code blocks and inline code too.

### Changed
- Printing a Markdown preview: a wrapped line in a code block continues slightly indented, so it no longer looks like a new line.

## Status
- Markdown print (#669, #670): CJK that egui measured with its CJK fallback face is drawn with that face (a third print font, only for documents with CJK) and lowered as egui lowers it on screen. Code blocks, marked where the preview lays them out, wrap 1.2 em narrower on paper and their continuation rows hang by that much. Print fonts share their bytes instead of copying them (a zh-CN document's print: peak footprint 65 → 17 MB).
