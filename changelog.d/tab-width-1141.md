### Fixed
- A tab now reaches the next stop of the tab width that is set. It was drawn four columns wide whatever the width was. This holds in the editor with and without word wrap, in very long lines, in the comparison, the minimap and in print; indent guides, carets and the pointer follow (#1141).

## Status
- #1141, #1167: tabs are moved to their stops in rows that are laid out already, once for each row in view, so a tab-indented file costs what it did before within the 5 % of G2 (docs/performance/tab-width-1141.md). The columns of very long lines follow edits instead of being read again.
