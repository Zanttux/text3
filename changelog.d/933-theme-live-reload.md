### Themes
- A chosen user theme file is read again when you save it in Text³ or when
  the window regains focus after another editor changed it, so edits show
  without choosing the theme again. A bad edit keeps the current look and
  the status bar and Settings show the error and its line.

## Status
- #933 (slice 1 of #932): live reload of the chosen theme file. No watcher
  thread or polling: one `stat` of the chosen file on focus regain, and a
  background read on a save of that file in a tab; nothing for bundled
  themes and nothing new before the first frame. Icon-pack reload waits for
  slice 5 (#937). New string `theme-error-kept` in all 26 locales.
