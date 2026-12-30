### Fixed
- Undoing Indent, Outdent or Toggle Comment on a very large selection no longer freezes the window.

## Status
- #1140: Descending line edits and their ascending inverses compute caret positions in one pass; bulk caret mapping uses indexed displacements for descending edits. Random-transaction property tests compare both paths with the original behavior. A headless release run undid Indent on 1,000,000 lines in 154 ms on macOS arm64; no GUI run or other-platform runtime check was made. No UI strings, locales, assets or dependencies changed.
