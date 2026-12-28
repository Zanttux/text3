### Fixed
- Local History still shows saved versions when an open file is deleted outside Text³.

## Status
- #1074: history lookup resolves the surviving parent after a file is deleted, preserving existing history folders. A regression with `sub/../notes.txt` failed before the fix and now reads the saved bytes. `scripts/check.sh` passed; the locked workspace suite stopped on the existing sandbox failure in `text3-io`'s 4755 permission test. No new strings or dependencies. Windows runtime and GUI verification were not run.
