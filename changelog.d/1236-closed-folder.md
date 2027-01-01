### Fixed
- Linux, macOS: a file you may write can be saved also when its folder does not let you add or replace files, for example a shared file in someone else's folder.

## Status
- Saving (#1236): without the right to make or replace files in the folder, the file is written in place. In-place saves keep the old contents meanwhile in `save-backups` in the recovery folder. Replace in Files still refuses such files. Windows is unchanged.
