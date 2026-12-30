### Added
- Indent guides: thin lines show how deep each block of a code, configuration or data file is, with a stronger line for the block the caret is in. **View › Show › Indent Guides** or Settings › View turns them off (#1157).

### Changed
- Settings has a new page, **View**, for what is shown in and around the text: minimap, invisible characters, guides, marks and the word count moved there from Editor (#1157).

## Status
- #1157: only the lines in view are read, and up to 100 beside a run of blank lines. Not drawn on the wrapped rows of a line. The caret's block is marked while the caret's line is in view.
