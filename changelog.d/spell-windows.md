### Added
- Spell check on Windows, with the languages Windows itself offers for
  spelling. Add to Dictionary adds the word to your Windows dictionary
  as well. Nothing is downloaded or bundled.

## Status
- Spell check slice 2, Windows (2026-11-30): `text3-platform` wraps the
  Windows Spell Checking API (ISpellCheckerFactory/ISpellChecker through
  the `windows` 0.62 crate already in the tree; every unsafe block has a
  SAFETY note). Made and used on the UI thread like NSSpellChecker; COM
  initialised there if winit has not. Languages come from
  `SupportedLanguages` ("en-US", "fi-FI"), matched to the interface
  language as before; Add to Dictionary calls `ISpellChecker::Add`.
  Without a spelling language the toggle says to add one in Windows
  Settings (`spell-needs-windows-language`, 26 locales). Verified in the
  Windows 11 ARM VM (aarch64-pc-windows-gnullvm): clippy -D warnings,
  text3-platform and text3-app tests including the new
  `windows_engine_when_installed`, and a release build that underlines
  "recieve", "teh" and "tomorow" in a .txt file (wgpu renderer forced,
  since the glow fallback, #268, was not on this branch). Not verified:
  x86-64 Windows, suggestions in the right-click menu by hand, languages
  other than English.
