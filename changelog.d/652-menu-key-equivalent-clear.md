### Fixed
- On macOS, removing a command's shortcut, or recording a new shortcut in Settings › Keyboard shortcuts, now really frees the key in the menu bar: the menu no longer keeps showing and answering to the old shortcut.
## Status
- #652: muda 0.22 ignores `set_accelerator(None)` on macOS. Text³ now marks such items with a private key equivalent through muda and empties every marked NSMenuItem in text3-platform (`clear_marked_menu_keys`); applied at install, `apply_keymap` and `clear_shortcuts`. Regression test in text3-platform reads the key equivalent and mask after clearing.
