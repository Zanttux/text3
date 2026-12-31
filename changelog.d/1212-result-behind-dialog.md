### Fixed
- A recipe that finishes while a question is open, such as whether to save the tab you are closing, no longer changes the text behind it; the status bar says the text was not changed (#1212).

## Status
- #1212: a finished run applies nothing while a dialog, the quit wait or the encoding picker is open (`Shell::result_fits`, shared with extension commands).
