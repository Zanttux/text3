### Fixed
- Exporting settings over a read-only file is now refused and the file is left as it was, as Save and Export as PDF do (#1302).

## Status
- #1302: `text3_io::export` refuses a read-only file; Text³'s own files (`text3_io::write_linked` without a link) are written as before.
