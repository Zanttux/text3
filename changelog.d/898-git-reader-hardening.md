### Fixed
- Compare with Committed Version now says "Could not start reading the committed version." if the background reader cannot start, instead of doing nothing.
## Status
- #898: git reader hardening. `open_file` opens with O_NONBLOCK on Unix before the fstat type check (a FIFO swapped in after the check cannot block); one object database allows at most 40,000 pack index opens (a 4,095-deep ref-delta chain over ~1,000 packs fails with an error instead of taking tens of seconds); `Worker::submit` reports a dead thread and Compare shows a localized status. Tests for each in text3-io and text3-app.
