### Documentation
- Code signing policy (docs/CODE_SIGNING_POLICY.md): what gets signed, by
  whom, and the privacy statement; owner steps for Windows signing through
  SignPath Foundation in docs/RELEASE.md.

## Status
- #174 Windows signing (2026-11-30): prepared what the SignPath Foundation
  application needs (policy page with team roles and privacy statement;
  exact owner steps; the official action and its commit to pin). The
  application itself is made in the owner's name. The CI job waits for
  acceptance so it can be tested against the real project.
