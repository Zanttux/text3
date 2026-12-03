### Documentation
- The testing notes record a hand check of the Microsoft Store package on Windows 11 before its first submission.

## Status
- Microsoft Store package hand check (#407) on the Windows 11 ARM VM with the 0.2.4 arm64 MSIX from Package run 47044982417, test-signed in the VM: install, Open with, `text3 FILE` alias, Show in Explorer, spell check, settings and recovery under `Packages\<family>\LocalState`, no update check or default-app offer, title bar colours at start and uninstall all pass. One finding, not store-specific: the spelling context menu wraps its labels mid-word (#413). Results and method in docs/TESTING.md.
