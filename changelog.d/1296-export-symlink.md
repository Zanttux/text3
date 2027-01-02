### Fixed
- Exporting settings over a symbolic link now writes the file the link points to and keeps the link; a read-only target is refused. The target is replaced, so its other hard links keep the old contents, and its extended attributes and access control list are not kept. The same goes for Text³'s own settings, macros and other files you have linked elsewhere. A settings import now writes through a link to a file not there yet, which it used to refuse. A pipe or other special file is no longer replaced, and Export as PDF no longer replaces a link that leads to a folder or back to itself (#1296).

## Status
- #1296: exports and app-file writes follow links (`text3_io::write_linked`); history and recovery files are written as before.
