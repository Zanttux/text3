### Documentation
- Mac App Store screenshots are retaken in all 26 languages from the
  current build.

## Status
- #442 (2026-12-03): Mac App Store screenshots retaken for all 26
  languages with `shoot.py --mas --all-locales` from a store build of
  main 4a9d1a1 (MacBook Pro M5, macOS 27.2.1, 5K display). Checked with
  check_metadata.py and a pixel diff of every locale against en-US: only
  the status bar, find bar, CSV toolbar and log filter bar differ (no
  spell-check underlines, sample content identical), and those bars were
  read by eye per language. en-US and fi in the repository are replaced
  (green focus ring from #438; the second split pane is now
  syntax-highlighted). The other 24 stay ignored by git. Hungarian's log
  shot was taken once more: the first capture came before the ERROR
  filter had applied. Found: the unchecked task box in the Markdown
  preview is larger in Korean (#453).
