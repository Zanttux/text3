### Added
- `.language` files: `line_comment_at = space` or `start` says where a line comment may begin, so a `#` inside a value such as `PASSWORD=abc#123` no longer greys out the rest of the line (#1123).

## Status
- #1123: new key `line_comment_at`; files without it are read as before. The server-config example uses it.
