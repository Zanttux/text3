### Performance
- macOS: while you work in another app, or the window is minimized or covered, Text³ gives back one of the two image buffers its window is drawn into: 10 MB for a window of the default size on a Retina display, up to about 56 MB for a full-screen window on a 5K display. Nothing on screen changes, and typing is as fast as before.

## Status
- macOS idle memory (#326, part of): the spare Metal drawable is freed one second after the last frame while another app is active or the window is not visible (`text3_platform::trim_drawables_when_idle`). The first idle check after the window is back asks for one more frame, so the window server lets go of the drawable that was on screen before; without it, 3–4 of 60 returns kept three drawables (30 MiB) until the window drew again. Switch-away-and-back test, 60 returns per display (LG 4K 60 Hz, built-in ProMotion): 20 MiB back in Text³ in 120 of 120, 10 MiB in the other app in 120 of 120. Numbers: docs/performance/idle-memory.md.
