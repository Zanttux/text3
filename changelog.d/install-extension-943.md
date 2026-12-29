### Added
- **Tools › Extensions** installs an extension package from a folder or a
  `.zip` file. Before anything is installed, Text³ shows its name, version,
  contents and SHA-256, and Cancel is the default. Installing runs nothing
  and uses no network.

## Status
- #943: install from a folder or `.zip` (own strict reader over `miniz_oxide`,
  no new crate built); copy, validate and hash in `extensions-staging`, then a
  rename; `<id>.text3-kept` is loaded if a replacement stopped half way. Remove,
  enable and a package list are #945.
