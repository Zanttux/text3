### Fixed
- Exporting settings over a symbolic link writes the file the link points to and keeps the link, as saving does; a read-only target is refused. The same goes for Text³'s own settings, macros and other files you have linked elsewhere, and for an import over a link to a file not there yet. Export as PDF no longer replaces a link that leads to a folder or back to itself (#1296).

## Status
- #1296: exports and app-file writes follow links like a save (`text3_io::write_linked`); history and recovery files are written as before.
