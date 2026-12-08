### Changed
- Developers can run quiet local CI checks with `scripts/check.sh` and install a quick pre-push hook to catch failures before pushing (#771).

## Status
- #771: added local fragment, formatting, changed-crate clippy, locale and optional cargo-deny checks; `--quick` skips clippy and `--full` checks the workspace. Written by Codex for Text³ from the issue and repository CI, without external code.
