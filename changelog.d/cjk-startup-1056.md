## Status
- #1056: setting up the CJK faces of an English interface on macOS costs 0.14 ms and about 1 MB in a release build (headless); with a window #1041 measured +2.4 % on a warm start, within G2. They stay on the first frame, as loading them later could change the font while typing. docs/performance/cjk-startup-1056.md.
