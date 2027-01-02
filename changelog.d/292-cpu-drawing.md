### Changed
- Linux without a graphics card (virtual machines, remote desktops, virtual displays; X11): Text³ draws its windows itself instead of through Mesa's software OpenGL. It starts sooner, uses about 100 MiB less memory and answers keys faster.
- Linux (X11): a typed key reaches the screen sooner, most of all over a remote connection: Text³ no longer asks the display server for the window's size and place several times for each key.
- Page Up and Page Down lay out only the page they go to, not the one they leave as well (all systems).

## Status
- #292, #1284: D70. `text3_app::cpuraster` draws egui's triangles, `softpaint` shows them (memory shared with the X server where it can be); compared with OpenGL's pictures by scripts/ci/damage-screens.sh.
