### Fixed
- Recipes leave the document untouched if the selection changes while a background recipe runs.
## Status
- #967: Editor::apply_recipe checks the captured selection before replacing text; regression test covers selection movement during a run.
