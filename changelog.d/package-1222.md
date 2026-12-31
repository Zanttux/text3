## Status
- #1222: Package run 53018717994 built and signed its artifacts, then GitHub
  rejected creation of the nightly release with HTTP 403. Run 53023721007
  failed at the same call. Workflow changes since the last successful nightly
  are consistent with GitHub's workflow-file permission guard for the
  Actions token.
  The publish step now fails before deleting an existing nightly when the
  comparison shows workflow changes (or cannot list all changed files).
  Headless tests cover both cases. The owner must restore the missing nightly
  with a workflow-authorized credential; no UI strings, assets or dependencies
  changed.
