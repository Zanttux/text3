### Fixed
- Linux: on a virtual display or a remote desktop that does not share the computer's graphics card, Text³ draws only what changed, as it already did on computers without one. Typing and Page Down are faster there.

## Status
- #874: an X11 window is also made through EGL (damage-limited frames) when there is a DRM render node but the X server offers no driver extension (DRI3, DRI2, NV-GLX). Found on the owner's Linux server under Xvfb.
