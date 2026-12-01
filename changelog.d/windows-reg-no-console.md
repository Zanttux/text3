### Fixed
- Windows: installing or uninstalling no longer flashes a command prompt
  window for every file type Text³ registers, and "Open Windows
  Settings" in the default-apps window opens Settings again.

## Status
- #314 (2026-12-01): `shellreg::windows_apply` starts reg.exe with
  CREATE_NO_WINDOW; text3.exe has no console, so each of the ~50 reg.exe
  runs of `--register`/`--unregister` opened one. Follow-up in #314: one
  `reg import` instead of a process per key.
- #316 (2026-12-01): explorer.exe opened nothing for
  `ms-settings:defaultapps?registeredAppUser=Text3` (checked in the
  Windows 11 VM); opened through rundll32 url.dll,FileProtocolHandler
  (ShellExecute) instead. Left for #314's follow-up: reg.exe turns "Text³"
  into "Text3" in the registry (Settings shows "Text3").
