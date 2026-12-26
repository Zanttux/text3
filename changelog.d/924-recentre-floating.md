### Fixes
- Floating windows (Settings, About, the support note, Set Up) stay centred when the main window is resized or restored right after opening, until you move them yourself.
## Status
- #924: `floating::window` re-centres on the main window until the window's centre differs from where it was placed (a move or resize by the person); headless regression test.
