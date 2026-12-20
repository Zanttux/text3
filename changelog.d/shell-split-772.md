### Internal
- Complete the shell module split: move the frame loop and window placement into `shell/frame.rs` and `shell/window.rs`, reducing `shell.rs` below 3,000 lines without changing behavior (#772).

## Status
- Completed #772: shell.rs is 2,514 lines; the frame loop and window placement now have separate modules, with existing regression tests retained.
