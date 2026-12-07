### Changed
- Typing in a large file no longer rescans the whole text for the status bar's line-ending style after every key.

## Status
- macOS type-10mb tail after #748 (#752): with the status bar drawn after the editor, its line-ending style was worked out in the key's own frame, by a scan of the whole text after every edit (about half a millisecond for 10 MB on an Apple M5, more at a low clock), which on main had happened in the frame after. The editor now keeps how many LF, CRLF and CR breaks the text has (`LineEndingCounts`) and, after an edit, counts only the lines it changed again (the lines from `Document::edits_since`, as for the word count, #749), up to 64 KiB of them; a larger change, and the first edit after opening, count the whole text once. The style is the same as a scan of the whole text gives (property test over random edits with every kind of break, and an editor test with Enter, a CR joining an LF, undo and a large replace).
