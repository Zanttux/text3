### Fixed
- Removed an unused private macOS window-blur API that caused Apple to
  reject the Mac App Store build (#849).

## Status
- #849 (Codex): winit 0.30.13 is a separately vendored dependency with
  only its private macOS blur calls removed (D53). MAS packaging rejects
  the known private symbols in imports or strings before distribution
  signing, including prebuilt executables. No application UI strings or
  locale changes. G5/G10: original dependency licence/authors/checksum
  retained; new guard and synthetic fixtures written for Text³.
  G6/G8: independent review found no issues. `scripts/check.sh` passed
  (fmt, workspace clippy, locales, cargo-deny); seven Python guard tests
  passed, including real Mach-O import/string fixtures. The macOS arm64
  release store bundle built and passed both `nm -u` and `strings -a`:
  neither private blur symbol remains. All 508 undefined symbols matched
  entries in public framework/library stubs in the installed macOS 27.3
  SDK; linked libraries contain no private framework. This is not Apple
  certification. Workspace library/binary tests and headless integration
  tests passed after platform tests were rerun outside the sandbox for
  macOS services and the signal test with the runner's inherited ignored
  SIGHUP reset to its normal default. The AppKit print integration test,
  ignored tests and other platforms were not run.
  G2 benchmarks and GUI runs not run, as requested. Signing, a fresh build
  number above rejected build 728, upload and resubmission remain owner/PM
  release steps; this change does not publish anything.
