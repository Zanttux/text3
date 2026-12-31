### Fixed
- A tab now reaches the next stop of the tab width that is set. It was drawn four columns wide whatever the width was. This holds in the editor with and without word wrap, in very long lines, in the comparison, the minimap and in print; indent guides, carets and the pointer follow (#1141).
- `tab_width` in an `.editorconfig` file sets how wide tabs are also when `indent_size` is another number (#1141).

## Status
- #1141, #1167: tabs are moved to their stops once for each row in view. Tab-indented files cost what they did; a window full of lines over 4,096 characters costs up to 0.4 ms more for a page (docs/performance/tab-width-1141.md).
