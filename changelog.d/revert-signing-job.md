### Packaging
- Windows signing job withdrawn for now; it returns once the owner allows
  SignPath's action for the repository (docs/RELEASE.md).

## Status
- #288 reverted (2026-11-30): the repository's Actions policy allows only
  GitHub-owned actions, so naming SignPath's action, even in a job that
  would be skipped, made GitHub refuse to start the package workflow
  (startup_failure on main 70a6091; no nightly). The owner steps in
  docs/RELEASE.md now include allowing the action; the job (#288's diff)
  is added again after that. Not changed by Claude: the repository's
  allowed-actions setting (a permission setting, owner's call).
