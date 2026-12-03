### Fixed
- Reloading the themes folder (for example each time the window regains focus with Settings open) no longer uses a little more memory every time when the theme files have not changed.

## Status
- `themes::all` interns user palettes by value (#420): `intern` reuses the `&'static Palette` leaked before when an equal one exists (global `Mutex<Vec<&'static Palette>>`), so only new or edited themes allocate; the `&'static` API is unchanged. Regression test `reloading_unchanged_themes_leaks_nothing_new` reloads 50 times and checks pointer identity and one leaked copy via the `leaked_equal_to` test hook.
