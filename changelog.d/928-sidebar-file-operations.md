### Added
- Folder sidebar: New File, New Folder, Rename and Move to Trash on the row
  menu (right-click or the Menu key), F2 to rename and Delete (Cmd+Backspace
  on macOS) to move to the Trash, and Rename File in the command palette.
  The name is edited in the row; a path from the project folder moves the
  item there. Nothing is replaced or deleted for good: a taken name is
  refused, files go to the system Trash or Recycle Bin (a folder asks
  first), and if the system cannot, the item stays and you are told.
  Open tabs follow a rename or move with their unsaved changes, and local
  history comes along.

## Status
- #928 (first slice): the above. G1 design approved on the issue. Data
  safety (G4): create uses fail-if-exists, rename is one no-replace system
  call (`renameat2`, `renamex_np`, `MoveFileExW`), recovery snapshots are
  rewritten under the new path, trashed files keep their tabs open. Tested
  headless with temp folders (names with spaces and non-ASCII letters,
  conflicts, retargeting dirty tabs, trash failure) and on macOS; the
  Windows (`SHFileOperationW`) and Linux (freedesktop trash) code compiles
  for those targets and its Linux logic is tested on macOS, but neither was
  run on its system. No new crates. Not yet: drag and drop, copy and
  duplicate, multi-select, undo of file operations.
