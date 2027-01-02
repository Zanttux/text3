### Fixed
- Linux and macOS: exporting over a file, saving a recipe, importing settings or finishing a PDF over a file keeps its group, so it is no longer opened to the folder's group. Where the group cannot be kept, the permissions are narrowed instead. Text³'s own settings files also keep the permissions you gave them (#1260).

## Status
- #1260: every non-save replacement keeps group and mode, or narrows the mode; Windows unchanged.
