### Fixed
- macOS: Text³ no longer quits with "Unknown option" when started with the system's language-testing options, such as `open -n Text³.app --args -AppleLanguages "(fi)"`. That option now also shows Text³ in the chosen language for that run, without changing the language setting.

## Status
- Cocoa argument domain on the command line (#611). On macOS `cli::parse` passes over `-Key value` pairs whose key is a capitalised name (`-AppleLanguages`, `-AppleLocale`, `-NSDocumentRevisionsDebugMode`, `-ApplePersistenceIgnoreState`, …) and a legacy `-psn_*`; a key without a value, lower-case or `--` keys stay unknown, as everything does on Windows and Linux. `-AppleLanguages` (a property-list array such as `(fi)` or `("fi-FI", en)`, or a bare tag) goes into `Cli::languages`, which `cli::requested_languages` puts ahead of `TEXT3_LOCALE`, the setting and the system for that run; nothing is saved. Wiki Languages page updated.
