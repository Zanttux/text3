### Added
- **Tools › Export Settings…** and **Import Settings…**: settings, shortcuts, themes, languages, recipes and macros in one file for another computer. Importing first shows what changes and saves the present settings, and deletes nothing. The file holds no paths, recent files or document text (#1139).

## Status
- #1139: the archive is written by our own small zip writer and read back with the checks of extension packages before it is saved; `unzip -t` accepts it. Not tried by hand in the running app, in the App Store or Microsoft Store builds, or between two systems.
