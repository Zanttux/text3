### Changed
- Linux without graphics acceleration: scrolling and paging in a large window is faster, as only the parts that changed are drawn and sent (#1299).

## Status
- #1299 (first part): in the processor drawing of Linux, `damage.rs` splits a changed tile row at gaps and merges the cheapest pairs down to 8 rectangles, where it took one rectangle around everything; `cpuraster.rs` draws a large part 65 536 pixels at a time, so that backgrounds and text over them meet in the processor's cache. In a 3840×2160 window a scrolled frame went from 38–41 to 19 ms and Page Down from 43–46 to 25–26 ms (docs/BENCHMARKS.md). OpenGL in software gets the same rectangles and was measured unchanged. Which drawing is the default with a graphics chip is not changed here.
