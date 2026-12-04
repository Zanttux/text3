### Performance
- macOS: while you work in another app, or the window is minimized or covered, Text³ gives back one of the two image buffers its window is drawn into: 10 MB for a window of the default size on a Retina display, up to about 56 MB for a full-screen window on a 5K display. Nothing on screen changes, and typing is as fast as before.

## Status
- macOS idle memory (#326, part of): the spare Metal drawable is freed one second after the last frame while another app is active or the window is not visible (`text3_platform::trim_drawables_when_idle`). Measurements: the #326 comment of 2026-12-04.
