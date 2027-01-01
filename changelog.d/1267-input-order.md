### Fixed
- Text typed just before a shortcut no longer goes to another tab or misses the save, also on a slow computer or with a large file: input is applied in the order it was given (#1267).

## Status
- #1267: input that arrives in one slow frame is cut around shortcuts, clicks, screen reader requests and Vim's `/`, `?`, `:` (`shell/input_order.rs`); the rest waits one frame. A typing frame costs about 0.9 µs more (frame about 106 µs, headless). Not tried by hand in a window, nor the Mac's own menu.
