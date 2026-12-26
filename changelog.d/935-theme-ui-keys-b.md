### Themes
- Theme files can set optional colours for the sidebar (`sidebar`), toolbar (`toolbar`), status bar (`statusbar`), minimap (`minimap`, `minimap-view`), comparison lines (`diff-add`, `diff-remove`), change marks in the gutter (`git-new`, `git-modified`, `git-deleted`) and the keyboard focus ring (`focus`). Files without them look as before (#935).
## Status
- Themes slice 3 of the plan in #932 is in: eleven new optional keys. Left: a warning for low-contrast user themes, and the importer mapping for the new keys once #964 lands. No keys for conflicts or a separate change colour in the comparison: nothing draws them.
