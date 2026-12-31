## Status
- #1222: Package run 53018717994 built and signed its artifacts, then GitHub
  rejected creation of the nightly release with HTTP 403. Run 53023721007
  failed at the same call. Workflow changes since the last successful nightly
  are consistent with GitHub's workflow-file permission guard for the
  Actions token.
  The publish step now checks an existing nightly against its target and a
  missing nightly against `main`. It stops before deleting or creating a
  release if that comparison includes workflow changes, including a rename
  away from `.github/workflows/`, or cannot list all changed files. A run at
  the current tip can recreate a missing nightly. Headless tests cover these
  paths; no UI strings, assets or dependencies changed.
