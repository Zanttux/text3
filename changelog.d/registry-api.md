### Performance
- Windows: registering Text³ with Explorer (by the installer, `text3
  --register`, or Open Windows Settings in Default apps) writes the
  registry directly instead of starting a program per key: about 80 ms
  instead of 2 s, and removing it takes about 85 ms instead of 1 s.

## Status
- #314 follow-up, registry API (2026-12-01): `text3_platform::registry`
  (HKCU `set` REG_SZ/REG_NONE, `delete_key` via RegDeleteTreeW,
  `delete_value`, `get_string`, `key_exists`; audited unsafe with SAFETY
  notes; Unsupported elsewhere). `shellreg::windows_apply` reads the
  unchanged `reg.exe`-style lists through `reg_op` and applies them with
  no child process (deletions best effort, additions must succeed; a
  malformed list changes nothing). Windows 11 ARM VM, 5 runs each:
  `--register` 1.87–1.96 s → 76–91 ms, `--unregister` 0.97–1.08 s →
  78–94 ms; a process-start trace saw 282 reg.exe + 282 conhost.exe for
  three registers on main and none on the branch. Finding: main already
  stored "Text³" (U+00B3) in the registry; only `reg query` in a
  non-UTF-8 console shows "Text3". CI round-trip test now reads
  FriendlyAppName, ApplicationName and the menu text back as "Text³" and
  checks every key is gone after unregister; a source test keeps process
  starts out of the apply path.
