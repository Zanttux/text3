### Fixed
- Linux: a temporary copy of the recent-files list left behind when Text³ quit in the middle of updating it is removed the next time the list is written.

## Status
- Linux recent files follow-up (#754, from the review of #729): `xbel::save` removes `.recently-used.xbel.text3-<pid>` files in the list's folder whose process no longer exists (checked with `kill(pid, 0)`; only plain files of the user; the running process's own and other programs' temporary files stay). Quit gives the helper thread half a second, so it can stop between writing the temporary list and renaming it; the list itself was never damaged. New tests: the worker end to end on Linux (`tests/recent_documents_linux.rs`: two `note` calls and `finish` leave both files in `$XDG_DATA_HOME/recently-used.xbel`, a second `finish` with nothing pending returns at once, no temporary file is left) and the cleanup (`temporary_lists_of_ended_processes_are_removed`). Run on the Ubuntu 24.04 VM.
