### Fixed
- A crash in the instant between making the safety copy for a save and noting it no longer leaves a forgotten copy of the text in Text³'s own folder (#1314).

## Status
- #1314: a save in place writes its record once the backup is whole and on the disk, but before it gets its name; a record of a backup that is not there is removed at the next look. One folder sync does for both names, as before.
