### Fixed
- Log Viewer now shows the restored file's content when an empty log is replaced by a named pipe and then a regular file.

## Status
- #1083 review correction: the display handle is refreshed when the pipe is observed or the restored file has a different length, including when indexing finishes before polling. No UI strings or dependencies added.
