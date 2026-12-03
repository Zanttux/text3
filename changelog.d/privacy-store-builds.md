### Documentation
- The privacy policy now covers the Microsoft Store and Mac App Store versions: they make no network connections, and it lists where each version keeps settings, recovery and local history and what uninstalling removes.

### Fixed
- The Microsoft Store version no longer copies an earlier version's crash recovery, session and local history into a folder it never reads.

## Status
- PRIVACY.md rewritten for the store builds (#409), each statement checked against the code: `package_root` (MSIX LocalState), the macOS sandbox container (bundle id `io.github.zanttux.text3`), portable `data`, `STORE` gating every update check, the Mac App Store `bookmarks` file, and uninstall (Inno uninstaller keeps user data; MSIX removes LocalState). The unimplemented crash-report sentence was replaced by "does not create or send crash reports". Website privacy paragraph and wiki FAQ/Settings match.
- `migrate::default_pairs` skips store builds as well as portable copies (#412): under MSIX it copied earlier recovery/session/history to `%LOCALAPPDATA%\text3`, which the store build never reads. Unit test `store_and_portable_builds_skip_migration`.
