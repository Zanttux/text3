### Fixed
- Adding a word to a personal dictionary with unreadable or invalid text now reports an error without replacing the saved file. Dictionary writes are atomic, and a UTF-8 BOM no longer hides the first word.

## Status
- #1085: re-read the dictionary before each add, refuse read or decode errors, write atomically through existing symlinks, and ignore a leading UTF-8 BOM. Headless tests cover preserved bytes, BOM matching, symlinks and the status error. The error message is in all 26 locales; no GUI run was made.
