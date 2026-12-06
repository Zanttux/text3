### Changed
- Typing a table into a large Markdown file no longer makes it take ten times the memory while a row is half typed (2 MiB: 17 instead of 200 MiB).

### Fixed
- Large Markdown files: heading sections inside block quotes fold again, and front matter whose first line is indented is recognised.

## Status
- Markdown in chunks keeps a syntax error inside a table in its chunk instead of sending the whole document back to full syntax trees (part of #647); other errors still keep the trees (#680 for errors in the document). The long edit fuzz is reproducible with a seed (`long_edit_fuzz`, docs/TESTING.md).
