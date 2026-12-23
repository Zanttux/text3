### Internal
- The start-up measurement (`TEXT3_MEASURE_STARTUP`) also shows where the
  time goes while the window and OpenGL are set up, on Windows and Linux.

## Status
- #554 (slice): start-up marks inside eframe's window and OpenGL set-up and
  first frame (`event_loop`, `main_window`, `gl_config`, `gl_context`,
  `gl_surface`, `gl_painter`, `accesskit`, `painted`, `shown`, `swapped`),
  through a small measuring patch in the vendored eframe; installed only
  when measuring. `run-windows.ps1 -Only start` reports them, so the owner's
  PC can split its span without an instrumented build. This makes nothing
  faster. No start-up numbers were taken (G2: no headless benchmark covers
  window creation). #554 stays open: the owner's PC run, then shortening the
  largest step it shows; the under-120 ms goal is unverified. No UI strings,
  no new crates.
