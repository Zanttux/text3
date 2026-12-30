### Added
- Recipe Editor: make and change recipes without writing JSON. **Tools › Recipes › New Recipe…** and **Edit Recipe…** open a window where you name the recipe, choose steps from a list, put them in order, see what they do to your text and save (#1030).
- When a recipe cannot run, the message names the step as the menus do, for example "Base64 Decode" (#1030).

### Fixed
- Escape closes an open drop-down list in Settings and the other windows, and no longer the window with it (#1030).
- The recipe guide lists the steps `lines.remove_empty` and `lines.reverse` (#1030).

## Status
- #1030: the editor (itemlist.rs is the list shared with Settings › Toolbar, recipe_save.rs writes the files) and its preview (recipe_preview.rs).
