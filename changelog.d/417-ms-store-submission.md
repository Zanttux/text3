## Status
- #417 (Codex): Microsoft Store updates on `v*` tags use a dedicated
  `signing` job after both MSIX builds. The standard-library API client
  preserves listing metadata, replaces both architectures, commits and
  polls, with automatic publication or an explicit hold. Pending drafts
  and non-increasing package versions are rejected; read-only polling
  supports recovery without deleting submissions. Release and credential
  setup instructions are in docs/RELEASE.md and docs/SECURITY_SECRETS.md.
  G1/G3/G7: no application UI or locale strings changed. G2/G4/G5: no
  editor paths, user documents or dependencies changed; no benchmarks or
  GUI runs requested. G6/G8: Codex review did not run (usage limit); reviewed by the code-reviewer agent (2026-12-22), findings fixed: strict hold value, recovery message.
  G9: release automation only. G10: code and synthetic fixtures written
  for Text³ from Microsoft API specifications; no copied implementations.
  Live upload, certification and GitHub secret provisioning were not run.
