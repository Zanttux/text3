## Status
- #1078: `scripts/check.sh` also runs Clippy for Windows on `text3-io` and
  `text3-platform` when they change and the target is installed (`text3-app`
  needs the Windows SDK, so only CI checks it), and an icon pack test no
  longer depends on the tests running beside it.
