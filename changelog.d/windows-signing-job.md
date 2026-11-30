### Packaging
- Windows signing is ready in the release workflow; it starts once the
  project is accepted by SignPath Foundation.

## Status
- #174 (2026-11-30): `package (Windows, signed)` job in package.yml,
  skipped until the `SIGNPATH_*` variables and secret exist in the
  `signing` environment. It sends the Windows setup program and portable
  zip to SignPath (official action v2, pinned), regenerates their
  checksums and uploads `signed-windows`; publish uses it when the job
  succeeded and the unsigned files when it was skipped (a failed signing
  stops the release), and the release notes say which. actionlint: no new
  findings (2 older shellcheck notes in the macOS jobs). Untested against
  SignPath until acceptance.
