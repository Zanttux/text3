### Fixed
- Reopen with Encoding and Open in Log Viewer refuse a named pipe at once
  instead of waiting for it (#1083).
- Log Viewer reads a log again from the start when another file takes its
  place, also when the new file is longer (#1083).

## Status
- #1083: both paths use the guarded open of `text3-io`; the log viewer starts
  over when the file behind the path changes. On Windows a replacement that
  keeps the creation time is seen only when the file gets shorter.
