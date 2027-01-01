### Fixed
- The view now follows the caret after pasting, undoing or redoing many lines in a short document, after pasting a long line with wrapping off, and after Paste from the editor's context menu.

## Status
- #1272: the scroll area was sized from the document before the frame's edits, which capped the scroll to the caret. When the caret to be shown lies past that content, downwards or sideways, egui now runs a second layout pass; this replaces the separate "wider than seen" and middle-paste passes. Typing frames stay single-pass (headless test). G2, headless release build, medians of 30 rotated runs against the base branch: typing frame 18.1 → 17.6 µs (wrap off) and 19.4 → 19.4 µs (wrap on), 3 MiB paste frame 1.87 → 1.88 ms and 16.2 → 15.9 ms; an earlier 12-run round read up to 11 % slower and did not repeat. Not tried in a window.
