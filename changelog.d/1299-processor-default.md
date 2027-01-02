### Changed
- Linux with X11: Text³ draws its windows itself also on computers with a graphics card. It starts in about half the time, uses about 80 MiB less memory, and typing and Page Down reach the screen sooner. In a very large window on a slow processor scrolling can be a little less smooth; `TEXT3_RENDERER=glow` brings OpenGL back. Wayland is unchanged (#1299).

## Status
- #1299: D71. Measured on the Linux server's own 4K screen: first in five of six rows, second in memory. Animations drawn on the processor keep to the monitor's refresh rate (`soft::Pace` in the vendored eframe); `TEXT3_FRAME_PACE=0` turns that off for measuring what a frame costs (workloads.py does).
- #1310: the front page has one line with a link about the real Linux screen; the numbers are in docs/BENCHMARKS.md.
