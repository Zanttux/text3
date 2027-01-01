### Fixed
- Linux, macOS: saving a file keeps its owner and group, so a file shared with others stays theirs. A file you may not write is no longer replaced by a copy of your own; use Save As instead.

## Status
- Saving (#1235): a file that cannot be given its old owner or group again is written in place behind a private backup; a group that may do no more than everybody else is let go instead. Access control lists and extended attributes are still lost when a file is replaced.
