### Fixed
- macOS: saving a document keeps its access control list, and a file without one no longer gets its folder's list. Before, a save could leave a file open to more users than it was.
- macOS: exporting over a file with an access control list, and replacing a recipe or settings file that has one, keeps the list and permissions when the folder gives new files that same list; otherwise only the owner can open the new file. A file whose permissions cannot be read is replaced by a private one.
- A save cut short by a crash is always found, also when another program is being started at that moment.

## Status
- Saving (#1250): macOS access control lists are read and set through open files by the new `text3-macacl` crate (its own small, reviewed `unsafe` code; text3-io still forbids it). Private temporary files in a folder with a list are created with none of it. A list that cannot be set leads to a save in place. Not run: the signed store build's sandbox; the PDF export's partial file still gets the folder's list.
