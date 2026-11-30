### Security
- Signed macOS and Mac App Store builds are compiled before the signing keys are put on the build machine, so no dependency's build script or proc macro runs next to them.

## Status
- #174 hardening (2026-11-30): package.yml builds in a step without secrets; `package.py --no-build` and `TEXT3_NO_BUILD=1` (macos-bundle.sh, package-mas.sh) keep cargo out of the signing steps. Repo audit the same day: gitleaks over 365 commits and the tracked tree, no leaks; Apple secrets only in the `signing` environment (main and v* tags); fork PRs get no secrets; Actions pinned by SHA, default token read-only.
