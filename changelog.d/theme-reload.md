### Fixed
- Edits to the theme you are using now show when you come back to Text³ with Settings › Appearance open; you no longer have to choose the theme again or restart.

## Status
- Theme reload re-applies the current theme when its colours changed (#394): `apply_theme` caches on (choice, theme id, system contrast) only, so a reloaded palette under the same id was skipped. `reload_themes` now clears `applied_theme` when the chosen palette differs. Regression test `reloading_themes_reapplies_an_edited_current_theme`.
