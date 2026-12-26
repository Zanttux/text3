# Code signing policy

Text³'s release builds are signed so that operating systems can confirm
they come from this project and were not changed afterwards (D28, #174).

- macOS: Developer ID signing and Apple notarization through the
  maintainer's Apple Developer account. In use since 2026-11-28.
- Windows: not signed yet. The SignPath Foundation's free signing for
  open-source projects declined Text³ on 2026-12-03 as too new; the project
  will apply again after the launch. If it is accepted, this page will carry
  the statement SignPath requires: "Free code signing provided by
  [SignPath.io](https://about.signpath.io), certificate by
  [SignPath Foundation](https://signpath.org)". Until then, Windows builds
  are unsigned.
- Linux: unsigned packages with SHA256SUMS; GPG-signed checksums later.

All nightly and tagged release downloads, including Linux and Windows,
carry a GitHub/Sigstore build attestation. Verify a downloaded file with
`gh attestation verify <file> -R Zanttux/text3`.
Build attestations establish provenance; they do not replace Windows
code signing or remove SmartScreen warnings.

## What gets signed
Only builds made by this repository's GitHub Actions workflow
(`.github/workflows/package.yml`) from the `main` branch or a `v*` tag of
https://github.com/Zanttux/text3, from source in this repository.
No locally built binaries, and no third-party binaries except the
open-source components that are compiled into Text³ from source and listed
in THIRD_PARTY_NOTICES with their licences.

## Team roles
- **Committers and reviewers:** the maintainer (GitHub
  [@Zanttux](https://github.com/Zanttux)), and Claude (Anthropic), which
  writes most changes under the maintainer's direction as described in
  [AI_POLICY.md](../AI_POLICY.md). Every change goes through a pull request
  with required CI checks (format, lints, tests on Windows, macOS and
  Linux, dependency licence checks) on a protected `main` branch.
- **Approvers:** the maintainer only. Signing secrets live in the
  GitHub environment `signing`, which deploys only from `main` and `v*`
  tags, and only the maintainer can change them. Nightly pre-releases are
  built automatically from `main` after each merged pull request (owner
  decision D23): today only their macOS package is signed and notarized;
  signing the Windows nightly is planned (#174), and Linux packages are
  unsigned. Versioned releases (`v*` tags) need the maintainer's approval.

Signing keys are never stored in the repository or printed in logs.

## Privacy
Text³ does not send any information to other networked systems unless the
user asks it to: "Check for Updates", or the daily update check, which is
off by default, each send one HTTPS request to api.github.com for the
latest release, or for the `nightly` pre-release when the user chooses
Nightly builds (D38). Text³ does not download or install updates by
itself. Links the user clicks open in their browser only after a
confirmation. Details: [PRIVACY.md](../PRIVACY.md).
