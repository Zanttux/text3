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
  rewritten under the new path, trashed files keep their tabs open. Names
  that Windows cannot keep (CON, NUL, COM1, a trailing dot or space) are
  refused everywhere. Windows trash uses `IFileOperation` after checking
  that the drive has a Recycle Bin that is on and big enough (on a Windows
  11 VM the shell deleted for good on a drive without one, so that case is
  refused first). Linux follows the freedesktop trash incl. the volume's
  `.Trash/$uid` and `.Trash-$uid`. Tested headless on macOS, on an Ubuntu
  24.04 VM (unit tests and a real trash incl. another file system) and a
  Windows 11 ARM VM (real Recycle Bin, and a drive with the bin turned off:
  the file stays). Not run: macOS real Trash, GUI. No new crates. Not yet:
  drag and drop, copy and duplicate, multi-select, undo of file operations.
