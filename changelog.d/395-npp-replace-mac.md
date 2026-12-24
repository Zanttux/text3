### Fixed
- On macOS the Notepad++ shortcut preset no longer binds Replace to Cmd+H (the system's Hide): Replace keeps Cmd+Option+F, and Fold and Unfold use Cmd+Option+[ and ].
## Status
- #395: `Preset::overrides_for(mac)` gives the macOS preset; a test fails if a macOS preset binds Cmd+H, Cmd+Option+H, Cmd+M, Cmd+Q, Cmd+Tab or Cmd+Space; wiki table updated.
