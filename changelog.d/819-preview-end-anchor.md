### Fixed
- The Markdown preview no longer moves its last line by a pixel while a wheel glides to the end of a long document that is still being laid out: at the end, the end now stays exactly at the bottom of the view.
## Status
- #819: at the end, the preview draws the content's end at the view's bottom on screen (pixel grid) every frame instead of carrying a sub-pixel offset from the frame before; the offset only follows the end's height change. The end test now sweeps 1–25 blocks measured a frame, wheeled in one and three frames, with 0 px tolerance (#818's 1 px allowance removed), and a new test checks a slow trackpad scroll still leaves the end while measuring. egui's rubber band at the end is unchanged.
