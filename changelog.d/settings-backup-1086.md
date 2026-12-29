### Fixed
- Settings: a settings file that cannot be read or decoded is copied to `settings.N.bak` before the next save replaces it, so hand edits are not lost. A UTF-8 byte-order mark at the start of the file is ignored (#1086). Thanks to @jay23606 (#1108).

## Status
- #1086: the settings backup keeps the original file's permissions and is created with `write_new`, so a backup another window takes first is never replaced.
