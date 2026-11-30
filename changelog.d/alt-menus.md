### Fixed
- Windows and Linux: Alt+F opens the File menu (Alt+E Edit, and so on, by
  the first free letter of each translated menu name) instead of typing
  "f"; an Alt+letter chord never types text. Shortcuts you assigned to
  Alt+letter keep working, and AltGr characters such as € still type.

## Status
- #282 Alt+letter menus (2026-11-30): `menu::in_window` takes Alt+letter
  key events (Alt without Ctrl, not bound to a command) out of the frame
  before the editor sees them, drops the chord's text event and opens the
  menu through `Popup::open_id`; access keys from `access_keys` (first
  free letter of the localized title). Tests for access keys, consumed
  chords, bound chords, AltGr (Ctrl+Alt) text and Alt+arrows. Verified in
  the Windows 11 ARM VM (SendKeys %f opens File; file bytes unchanged
  after %q and Ctrl+S) and the Linux VM (xdotool alt+f). Not done: no
  underlined letters in the menu titles, Alt alone or F10 to focus the
  menu bar. Keyboard convention fix with no visual change, so no G1
  review.
