### Fixed
- Local History still shows the saved versions of an open file that was
  deleted outside Text³.

## Status
- #1074: the history of a deleted file is found through the real path of the
  nearest folder that is left. Not covered: a deleted file that was opened
  through a link to the file itself, or on Windows with a different letter
  case.
