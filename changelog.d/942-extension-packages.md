### Added
- Extension packages, step 1: a folder in `extensions/` with a `package.toml`, `.language` and `.theme` files adds syntax languages and themes (listed as "Name (package)" in Settings › Appearance). Data only, no code runs. Tools › Open Extensions Folder opens it; there is no cost at start when the folder is absent.
## Status
- #942: extension data packages (languages, themes; recipe files are checked and counted, not run: #943). Manifest, caps and symlink rules per ADR 0007; 26 locales; wiki page Extension packages.
