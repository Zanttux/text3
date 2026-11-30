### Packaging
- Microsoft Store package (MSIX) for x64 and arm64, built in CI with the
  store flavour: no update check, no default-apps offer; Windows offers
  Text³ in Open with for the same file types as the installer, and
  `text3 FILE` works in terminals. Not in the store yet: the account,
  identity and price are the owner's.

## Status
- MSIX (2026-11-30, #79): `scripts/make-msix.py` (store feature build,
  logos from `make-icons.py --msix`, manifest template
  `packaging/windows/msix/AppxManifest.xml` with placeholder identity until
  the owner's Partner Center values are set as repository variables,
  `makepri` + `makeappx`, optional `--test-sign` with a throwaway
  certificate). CI job "package (MSIX, x64/arm64)" uploads
  `text3-msix-*` artifacts, kept out of the nightly release. Packaged
  builds keep settings and recovery in the package's `LocalState`
  (`settings::package_root`, `text3_platform::package_family_name`), since
  Windows hides redirected `%APPDATA%` writes from Explorer. The folder
  access grant (`bookmarks::needs_grant`) is now macOS-only. `--register` in
  a Windows store build prints `cli-register-store-windows` (26 locales).
