### Fixed
- Mac App Store version: files opened or saved outside a chosen folder can be saved, also under a new name, and settings can be exported there.

## Status
- Mac App Store (#1246): the sandbox refuses the temporary file of a save. New files are then made directly under their own name; existing ones are written in place since #1236. Tested in a sandbox that imitates this limit, not yet in the signed store build. 0.2.6, in review, has the fault; no version of the app has been in the store yet.
