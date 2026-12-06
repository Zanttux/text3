### Fixed
- Spelling underlines no longer jump for a moment on every keystroke: the frame that shows the typed character draws them where the words now are.

### Changed
- The editor area is drawn one layer lighter: the window is cleared with the editor's background colour instead of being painted over with it, which saves work on computers that draw without a graphics driver.

## Status
- #741/#744 (part, split from #747): the spelling underlines are moved through the edits of the frame that draws them (`moved_through_edits` in view.rs; test `spelling_underlines_follow_the_key_typed_in_the_same_frame`, fails on main). Before, the key's frame drew every underline after the caret a character (or a line) out of place until the next frame; in a 10 MB log in the Linux VM that changed 61 % of the window's triangles twice per key. The main editor area (`central_area`) is no longer filled: `Shell::clear_color` clears the window with the canvas colour (`extreme_bg_color`), and the canvas stays the background egui sees for its scroll fades through `UiStackInfo` (without that, the bottom row's fade disappeared). One full-window layer less for software rasterisers (Linux llvmpipe VM: Page Down's first frame 14 → about 11.6 ms with #747's damage tracking; all triangles were 1.34 × the window area). Screens identical to main pixel for pixel: Linux VM (glow, Mesa llvmpipe, scripted session) and Windows VM (glow on GLOn12 and wgpu on WARP); macOS not captured (no GUI runs on the owner's Mac).
