### Fixed
- Linux, macOS: a file you may write can be saved also when its folder does not let you add files, for example a shared file in a folder of someone else's.

## Status
- Saving (#1236): without the right to make or replace files in the folder, the file is written in place; its old contents are kept meanwhile in `save-backups` in the recovery folder. Replace in Files still refuses such files.
