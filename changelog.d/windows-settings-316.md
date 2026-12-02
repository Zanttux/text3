### Fixed
- Windows: Open Windows Settings in the default-apps window opens
  Settings › Default apps on Text³'s page again.

## Status
- #316 Open Windows Settings (2026-12-02): the opener (System32
  `rundll32.exe url.dll,FileProtocolHandler`, from #315) and its
  arguments are now named in `defaults::WINDOWS_SETTINGS_OPENER` and
  `defaults::windows_settings_args`, with a unit test that keeps
  explorer.exe out and the arguments free of anything Rust would quote
  (rundll32 passes such quotes on to the handler).
