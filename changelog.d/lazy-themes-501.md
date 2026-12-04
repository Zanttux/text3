### Performance
- The themes folder is no longer read before the first window appears: only the chosen theme's own file is read at start, and the full list loads in the background when Settings › Appearance opens.

## Status
- Lazy theme loading (#501). `themes::chosen` reads only `themes/<stem>.theme` for a chosen `user:<stem>` (a plain file name, never a path out of the folder; regular files only); `themes::all` runs on a `text3-themes` thread when Settings › Appearance is shown and on focus regain while it is shown, polled per frame like user languages. Tests: the chosen user theme is applied on the first frame, the folder is never listed on the UI thread (a test-only per-thread counter), the list and a broken file's error arrive after the background read. `scripts/measure-startup.py --user-themes N` puts N `.theme` files in the scratch profile and chooses the first.
