### Fixed
- macOS: saving a document keeps its access control list, and a file without one no longer gets its folder's list. Before, a save could leave a file open to more users than it was.
- macOS: exporting over a file with an access control list leaves the new file to its owner only.

## Status
- Saving (#1250): macOS access control lists are read and set through open files by the new `text3-macacl` crate (its own audited `unsafe`; text3-io still forbids it). Private temporary files in a folder with a list are created with none of it. A list that cannot be set leads to a save in place. Not run: the signed store build's sandbox; the PDF export's partial file still gets the folder's list.
