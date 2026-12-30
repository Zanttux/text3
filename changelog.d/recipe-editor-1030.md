### Added
- Recipe Editor: make and change recipes without writing JSON. **Tools › Recipes › New Recipe…** and **Edit Recipe…** open a window where you name the recipe, choose steps from a list, put them in order and save (#1030).

### Fixed
- The recipe guide lists the steps `lines.remove_empty` and `lines.reverse` (#1030).

## Status
- #1030 part 1: the editor (itemlist.rs is the list shared with Settings › Toolbar, recipe_save.rs writes the files). A preview of the result is part 2.
