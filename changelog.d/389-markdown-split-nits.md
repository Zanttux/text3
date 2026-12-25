### Fixed
- View › Markdown checks the mode actually shown in distraction-free mode when a split pane other than the first was focused.
- A text file that was once larger than 256 KiB shows the Markdown preview beside it when it is made smaller and saved as Markdown.
## Status
- #389: only Markdown tabs are remembered as above the split limit, and the Markdown column width is recorded in distraction-free mode whichever pane is focused; one headless regression test for each.
