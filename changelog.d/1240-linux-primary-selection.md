### Fixed
- Linux: selecting text now makes it available for middle-click paste, and middle-clicking in the editor inserts that selection at the clicked position.

## Status
- #1240: the Linux editor sends a settled selection to PRIMARY once per change from the focused pane and handles middle-click paste at the clicked caret as one undo step. The ordinary clipboard, read-only tabs, dialogs, minimap and clicks outside the editor keep their behavior. G1 review approved the existing surface with no new controls or strings; headless event and output tests cover the behavior. Linux desktop verification remains open.
