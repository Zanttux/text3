### Fixed
- Windows: installing or uninstalling no longer flashes a command prompt
  window for every file type Text³ registers.

## Status
- #314 (2026-12-01): `shellreg::windows_apply` starts reg.exe with
  CREATE_NO_WINDOW; text3.exe has no console, so each of the ~50 reg.exe
  runs of `--register`/`--unregister` opened one. Follow-up in #314: one
  `reg import` instead of a process per key.
