### Fixed
- Settings: a settings file that cannot be read or decoded is copied to `settings.N.bak` before the next save replaces it, so hand edits are not lost. A UTF-8 byte-order mark at the start of the file is ignored (#1086).
