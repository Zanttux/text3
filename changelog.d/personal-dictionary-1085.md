### Fixed
- Adding a word to a personal dictionary with unreadable or invalid text now reports an error without replacing the saved file. Additions preserve the existing bytes, file links and read-only state; a UTF-8 BOM no longer hides the first word.

## Status
- #1085: read the dictionary under a file lock before each add, refuse read, decode and read-only errors, then append through the existing file or create it exclusively. Existing bytes, symlinks and hard links stay intact. Headless tests cover preserved bytes, BOM matching, links, concurrent additions and the status error. The error message is in all 26 locales; no GUI run was made.
