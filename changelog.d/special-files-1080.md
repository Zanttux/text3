### Fixed
- Opening a named pipe (FIFO) or a device file, or a link to one, no longer
  hangs Text³ or uses up memory. Such a file is refused with the open-failed
  message. Files and links to regular files open as before.

## Status
- #1080: the check is in the shared load path, so the file dialog, command line,
  session restore, recent files, links and Compare with Saved all refuse these
  files. Consequence: `text3 <(command)` and `text3 /dev/stdin` (pipes) are now
  refused. Not handled deliberately yet.
