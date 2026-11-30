### Performance
- Page Down and Page Up show the new page in the same frame instead of
  the next one (about 17 ms sooner at 60 Hz).
- Key presses reach the screen up to a frame sooner: one frame is queued
  for the display instead of two.
- Linux: Text³ draws with OpenGL, falling back to wgpu if OpenGL is not
  available. It starts sooner and uses less memory: in the test virtual
  machine the window shows in 123 ms instead of 227 ms, with 40 MiB less.
- Windows without a working graphics driver (virtual machines, remote
  desktops): typing appears on screen about 20 ms sooner.
- Opening a large file with word wrap on (the default) is finished much
  sooner: the wrapped rows of a 100 MB file are ready in about a tenth of
  the time.
- After opening a file, Text³ finishes its start-up work sooner: the
  spelling dictionary loads right after the first frame instead of half a
  second later, which used to draw one more frame then.

## Status
- #290 fixes from the editor comparison (2026-11-30):
  - Page Up/Down: `EditorView::page_offset` sets the new offset when the
    scroll area starts and `request_discard` reruns the pass. Before,
    `scroll_with_delta` landed two passes later, so the page showed in the
    next frame. Test `page_down_shows_the_new_page_in_the_same_frame`.
  - Spell engine: no 0.5 s warm-up. Hunspell (Linux) loads at once in
    the background; the macOS and Windows engines load in the second pass.
  - wgpu `SurfaceConfig::LOW_LATENCY` (frame latency 1); Windows wgpu
    (the OpenGL-failure path) `AutoNoVsync` (D36).
  - `wrap::RowMap::build`: one pass over `rope.lines()` instead of a
    lookup per line, and lines that are ASCII, tab-free and no wider than
    the window get their single row without wrapping char by char. 100 MB
    log in the Linux VM: 900 → 90 ms on the wrap thread. Test
    `build_matches_wrapping_every_line_char_by_char`.
  - Linux renders with glow by default, restarting into wgpu after an
    OpenGL failure as on Windows (D36). Linux VM: start window 227 →
    123 ms, idle RSS 191 → 151 MiB, open 10 MB ready 412 → 316 ms.
  - Bench driver: `pagedown` scenario (`workloads.py pagedown-10mb`); a
    discarded pass is not counted as a frame.
  - Linux VM (Xvfb, llvmpipe), 2000-line file: last CPU burst after
    start 1085 → 209 ms, main-thread CPU 390 → 70 ms.
