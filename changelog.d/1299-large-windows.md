### Changed
- Linux without graphics acceleration: scrolling and paging in a large window is faster, as only the parts that changed are drawn and sent (#1299).

## Status
- #1299 (first part): in the processor drawing of Linux, `damage.rs` splits a changed tile row at gaps and merges the cheapest pairs down to 8 rectangles, where it took one rectangle around everything; `cpuraster.rs` draws a large part 65 536 pixels at a time, so that backgrounds and text over them meet in the processor's cache. On the 4K server (Opteron X3418, Xtigervnc) a scrolled frame went from about 39 to 23–29 ms and the processor time for 150 steps from 9.8 to 4.3–5.8 s. Which drawing is the default with a graphics chip is not changed here.
