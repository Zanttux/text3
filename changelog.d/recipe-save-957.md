### Added
- Tools › Recipes › Save Last Actions as Recipe… saves the Tools actions you just used (such as trim, sort and remove duplicates) as a recipe of your own: type a name and press Return.

### Fixed
- Run Recipe…: pressing Return while the recipe list is still arriving no longer runs a recipe that was not yet shown.
- Recipes: Format JSON uses the file's line endings, as Tools › Format JSON does.

## Status
- #957: Save Last Actions as Recipe… per the G1 design on the issue. `text3_app::recipe_save` (history per tab as a chain of undo positions, atomic save that replaces only a valid user recipe of the same name), `text3_tools::recipe::file_text`, command `tools.save-recipe` with its own icon, 8 Fluent keys in 26 locales. Also the two palette leftovers of the #1089 review.
