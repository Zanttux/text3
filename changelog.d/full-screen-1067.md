### Fixed
- On macOS, Ctrl+Cmd+F enters and leaves full screen, as in other Mac apps.

## Status
- macOS full screen (#1067): the app handles Ctrl+Cmd+F itself; the menu item AppKit adds answered only to fn+F on macOS 27. In distraction-free mode the chord leaves the mode and full screen. A command the user gave the chord wins. G1: reviewed, Esc does not leave ordinary full screen (docs/UX.md). Test `ctrl_cmd_f_toggles_full_screen`; checked in the app on macOS 27.2.1.
