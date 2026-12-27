### Added
- Recipes: run a chain of Smart Actions from the command palette ("Recipe: Name") or Tools › Recipes. They work on each selection, or the whole document, in one undo step, with a preview for the whole document and large input, and a Cancel for long runs. Tools › Recipes › Open Recipes Folder opens the folder; the new Recipes wiki page explains the file format.
## Status
- #956: recipes slice 2. text3_app::recipes (listing read only when the palette opens, job thread, preview rule), Editor::recipe_input/apply_recipe, shell/recipes_run.rs. The Tools menu is static, so it holds Run Recipe… and Open Recipes Folder; individual recipes are in the picker and palette. Package recipes: pass extra recipes::Source to list (hook for #954/#942, not wired). 17 new Fluent keys in 26 locales.
