### Fixed
- Local History keeps finding saved versions after a file opened through a symlink is deleted, or after a differently cased filename is deleted on Windows.

## Status
- #1074 review fix: store the opened spelling alongside its canonical history key only when they differ; search it if the file is gone and the direct key misses. Older entries are found through a dangling symlink or stored Windows path case. The Unix symlink regressions and `scripts/check.sh` passed locally. The locked `text3-io` suite has its existing sandbox mode failure (4755 reads back as 0755). The Windows case regressions need Windows runtime verification.
