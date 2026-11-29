### Releases
- Every release includes a software bill of materials (CycloneDX JSON)
  for each platform, and its notes list the changes from this file.

## Status
- Release SBOM and notes: `scripts/sbom.py` (CycloneDX 1.5 from cargo
  metadata per target, no new tools) called by scripts/package.py with a
  .sha256; `scripts/release-notes.py` feeds the publish job's notes from
  CHANGELOG.md (tag section required, nightly falls back). The Linux
  desktop entry and icons were already in the .deb (STATUS item was stale).
- Release preparation: packages, SBOM, release notes from CHANGELOG,
  Linux .deb with desktop entry and icons exist; Windows signing waits for
  SignPath (#174).
