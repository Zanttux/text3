### Fixed
- Linux: when GTK 3 is installed after Text³ was used without it, the first Ctrl+P prints and says once that Go to Anything is now Ctrl+T, as it does after an upgrade. Without GTK 3, a key you set for Print… no longer swallows the key press.
## Status
- #468: G1 finding 1 (re-review 2026-12-24): the "Go to Anything moved" notice is done only while Mod+P prints, so on Linux it is due again whenever GTK 3 is missing and shows at the next switch to Print; a command the build lacks has no shortcut, not even a user's own (`MenuAction::shortcut_if`). Menu item, palette entry and key are tested to come and go together. Linux GTK printing itself landed in #538/#635; the GTK tab holds the three check boxes (finding 2 met). Hand checks on each platform remain.
