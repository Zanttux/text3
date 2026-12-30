### Fixed
- Reopen with Encoding and Open in Log Viewer now refuse named pipes promptly, including paths replaced with a pipe. Regular files still open normally.

## Status
- #1083: Both paths use the shared guarded open from `text3-io`. No new UI text or dependency.
