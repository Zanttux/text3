# Compatibility with earlier versions

Text³ was published under a previous name up to 0.2.1. A few machine
identifiers from those versions are kept so existing installs upgrade
without data loss. They live only in code and packaging; nothing users
read shows them (D27, D32). The literal values are in the files named
below, not repeated here.

| What | Kept because | Where |
|---|---|---|
| macOS bundle id | changing it loses Launch Services registrations and privacy (TCC) grants; an upgrade under a new id is untested | `MAC_BUNDLE_ID` in `crates/text3-app/src/defaults.rs`, `packaging/macos/Info.plist`, embedded plist in `crates/text3-app/build.rs` (Mac App Store builds use their own id, `io.github.zanttux.text3`, #400) |
| Settings, session and macros file headers | files written by earlier versions are still read; Text³ writes `text3-settings 1`, `text3-session 1`, `text3-macros 1` | `LEGACY_HEADER` in `crates/text3-app/src/settings.rs`, `session.rs`, `macros.rs` |
| Config and recovery folders | copied once on first start (below) | `Settings::legacy_default_dir` in `settings.rs`, `RecoveryStore::legacy_default_dir` in `crates/text3-io/src/recovery.rs`, pairs in `migrate::default_pairs` (`crates/text3-app/src/migrate.rs`) |
| Portable marker | portable folders made by earlier versions keep working | `LEGACY_PORTABLE_MARKER` in `settings.rs` |
| Environment variables | every `TEXT3_*` variable has an older alias; `TEXT3_*` wins | `migrate::var_os` / `migrate::var` |
| Recovery file magic and extension | an older build must still find unsaved work; users never see these files | `MAGIC`, `EXTENSION` in `crates/text3-io/src/recovery.rs` |
| Windows registry keys | `--register` and `--unregister` delete the old Open With entries | `LEGACY_WINDOWS_KEYS` in `crates/text3-app/src/shellreg.rs` |
| Linux desktop entry and icon | removed by `--register` and `--unregister` | `LEGACY_DESKTOP_FILE`, `LEGACY_ICON_NAME` in `shellreg.rs` |
| Inno Setup AppId | the installer upgrades an existing install in place and deletes the old executable, shortcuts and registry keys | `packaging/windows/text3.iss` |
| Linux package and command | the deb replaces the earlier package; deb and tarball ship a command symlink | `scripts/package.py` |
| Release pages of the earlier repository URL | the update check accepts both | `crates/text3-app/src/update.rs` |

## First-start copy
`text3_app::migrate::run`: for each old/new folder pair, if the old folder
exists and the new one has no marker file (`migrate::MARKER`), copy every
regular file the new folder does not already have (never overwriting),
recreate folders with their permissions (recovery stays owner-only), skip
symbolic links, copy through a temporary name so an interrupted copy never
leaves a truncated file, then write the marker with counts. The old folder
is only read and stays as the backup. Copied files are logged on stderr
and announced once in the status bar. Errors are logged and retried on the
next start. Folders chosen by variables or portable mode are not touched.
Only a normal editor start copies; `--help` and usage errors do not.

Tests: `migrate.rs`, `settings.rs`, `session.rs`, `macros.rs`,
`shellreg.rs`, `update.rs`, `recovery.rs` (fresh install, upgrade,
repeated start, both folders present, permissions and symlinks on Unix,
variable lookup order, legacy marker, headers, legacy registrations,
release pages).

Not tested on real machines: Windows installer upgrade and registry
cleanup, Linux deb upgrade, uninstall on Windows and Linux, macOS
drag-install over an existing app (the old app bundle stays beside the new
one; users may delete it, their data is copied).

## Rollback
Users who ran Text³ keep their earlier folders untouched, so going back to
an earlier build loses nothing written before the switch. Settings changed
in Text³ afterwards stay in the `text3` folders; the earlier build ignores
files with the new headers (defaults, no session restore, no macros), but
the formats are otherwise identical and can be copied back by hand.

## Removing an identifier
Each row above needs its own decision and an upgrade test before removal.
Changing the macOS bundle id needs a tested migration of Launch Services
and privacy grants.
