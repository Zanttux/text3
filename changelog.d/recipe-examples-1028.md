### Added
- Five example recipes are built in: Tidy lines, Unique sorted lines, Decode Base64 to readable JSON, Minify JSON for a URL, and Spaces and LF. They follow your own recipes in the command palette and Run Recipe…, marked "(example)". Tools › Recipes › Copy Example Recipe… copies one to your recipes folder to change it, and Settings › Editor › Show example recipes hides them.

## Status
- #1028: built-in example recipes per the G1 design on the issue. `text3_app::recipes::EXAMPLES`, parsed only when the recipe list is first asked for; `copy_to` never overwrites. New command `tools.copy-example-recipe` with its own icon, new setting `show_example_recipes` (default on), 11 Fluent keys in 26 locales.
