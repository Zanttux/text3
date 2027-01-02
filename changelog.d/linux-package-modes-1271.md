### Fixed
- Linux `.deb` and portable archives now contain files with fixed permissions regardless of the builder's umask (#1271).

## Status
- #1271: package directories and the program use mode 755; other files use 644. Regression tests cover both Linux package paths with umask 002.
