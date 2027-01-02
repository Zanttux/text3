### Fixed
- If Text³ or the computer stopped in the middle of a save, a half-made copy as large as the document could stay in the app's own recovery folder for good. Text³ now removes such copies at the next start once they are a day old. Your documents and the whole copies kept for you are not touched (#1311).

## Status
- #1311: the background look for saves cut short ends with `text3_io::remove_old_temporaries` for `save-backups` and the recovery folder: only plain files named as `TempFile` names them, unchanged for 24 hours, so that a second running window keeps its own. Found while trying the sandboxed store build (#1246). A whole backup without a record (a crash between the two) still stays, as nothing tells whether it is the only copy.
