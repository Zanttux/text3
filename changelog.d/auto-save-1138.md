### Added
- **Settings › General › Save files automatically** (off): a file that has a name is saved when you leave its tab or the window, close it or quit, and after a two-second pause in typing. A file that changed or went on the disk is never replaced or made again: the tab shows **!** and the status bar says why (#1138).

## Status
- #1138: an automatic save holds the window for 26 ms with 1 MiB and 41 ms with 10 MiB (median, release build, macOS). Tested in the shell with real files; not tried by hand in the running app, with a screen reader or on a network disk. A shutdown, a sign-out or Quit in the macOS Dock keeps unsaved text for the next start as before and does not write the files.
