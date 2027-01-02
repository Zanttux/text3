### Fixed
- macOS: when several menu shortcuts and typed text reach a busy app at once, each command now stays in its own place among the text and clicks, so a file is saved and a new tab opened where the keys were pressed. Tapping Cmd on its own earlier no longer makes a following command run too early (#1268).
- A shortcut whose Ctrl, Cmd or Shift arrives together with its key no longer waits for the next frame (#1294).

## Status
- #1268: each Mac menu command is placed by its key's release, which the menu does not take. Without a certain match (mouse choice, a repeating key, a release not yet arrived) all run together as before. Not tried in a window.
