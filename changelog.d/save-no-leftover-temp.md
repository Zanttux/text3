### Fixed
- macOS: saving in a folder that forbids deleting no longer leaves an empty `.text3-save-*.tmp` file behind each time (#1258).

## Status
- Saves, exports and recipe saves ask before making a temporary file that a folder's access control list would not let go; one empty file can still stay for each file newly made there, and for each try on a locked file and in a few rarer cases (docs/SECURITY_REVIEW.md, #1298).
