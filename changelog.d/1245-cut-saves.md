### Added
- If a crash or a power loss cuts a save short, Text³ now says so at the next start and offers the text the file had before, as a new unsaved tab. It is never written over the file by itself, and the copy stays until you delete it.

## Status
- Cut-short saves (#1245): a document save that writes the file in place keeps a locked record in `save-backups` until it is over; after the first frame the app looks for the ones a crash or power loss left behind, or that could not be undone, and asks about each (Open Old Text, Later, Delete Old Text). An ordinary save does not end a report; saving the restored tab with the newer text to that file, after the dialog was shown, does (the copy stays). Saves through a temporary file and exports do nothing new. Windows never writes records in use, as it does not save in place. The "(old text)" name of the new tab is not kept over a restart (it comes back untitled, with its text). Not checked with a real crash or on a real screen.
