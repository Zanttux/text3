# Status

Updated 2026-12-20. Version 0.2.5 (pre-alpha; tagged v0.2.5). `nightly`
pre-release published automatically from main (D23); its macOS build is
signed and notarized, Windows and Linux builds are not signed.
M0 complete except trademark search. M1 and M2 done. M3–M5 features
built, exit gates not all met (IME, screen readers, Linux runtime). Now
in M6 (packaging, docs, beta): store releases, printing, Windows
verification and the public launch.


## Release and launch state (2026-12-20)
- GitHub: v0.2.5 pre-alpha published 2026-12-14; `nightly` follows main.
- Microsoft Store: submission 1 (0.2.4) passed certification, ready to
  publish. The owner presses Publish now on launch day.
- Mac App Store: version 1.0 prepared, never submitted; build 261
  (0.2.4) is valid but not attached. Submitting it is the launch blocker.
- Clearance (#591) is done. Launch point is when the store builds are
  live (#366); the owner writes and posts Reddit/Mastodon himself.
- Full history before 2026-12-20: docs/archive/STATUS-2026-12.md. Read
  only the first 80 lines of this file at session start.

## Issue #417 verification (2026-12-22, Codex)

- Store submission automation is scoped to release-tag packages, with
  credentials supplied only to the upload step in `signing`; existing
  workflow permissions and environment protection are unchanged.
- `scripts/check.sh` passed: fragments, fmt, locale tests and cargo-deny;
  clippy skipped automatically because no Rust crate changed. Cargo-deny
  needed access outside the sandbox to lock its advisory database.
- Workflow syntax passed `actionlint -shellcheck=`. Full actionlint reports
  the same two shell warnings as the unchanged base, in macOS signing.
- All 12 offline submission regression tests passed, including credential
  isolation, metadata preservation, package bytes, draft/version guards,
  publication holds and recovery. Independent G6/G8 review found no
  blocking issues; hosted CI and live upload compatibility remain untested.
- No GUI runs, benchmarks, live Store calls or publication performed.
  GitHub environment secret provisioning and live certification remain
  unverified. No application strings changed; all 26 locales are untouched.

## Day summary (2026-12-13)

- Merged: #803, #761 (macOS idle wait for input), #759, #764, #768 (preview
  measures in fewer frames; deterministic budget test), #769 (editor
  comparison noise limit), #747 (Linux without a GPU draws only damage; D51
  vendored eframe), #580 (wiki published from docs/wiki after merge), #811
  (Markdown preview reparses only touched blocks), #814 (large syntax blocks
  capped by the document), #810 (wiki case collisions), #809 (a missing
  Text³ stops the editor comparison; macOS takes Text³.app), #815 (preview
  block tops moved by an edit).
- Filed: #804, #805 (fixed by #814), #807 (macOS editor comparison must be
  re-run with Text³.app; next GUI window 07:00–16:00), #808, #812, #813
  (damage-screens CI flake: window activation), #816 (macOS preview test
  flake).
- Pending decision: Dependabot egui/eframe 0.38 (#790, #791, #792, #351)
  conflicts with the vendored eframe (D51); #797 asked to rebase.
- Local disk: removed unused worktrees and old project folders (~113 GB).


## Done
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
- #776 sccache: docs-only proposal; speedup unmeasured until sccache is installed.
- shell.rs is now about 3.2k lines instead of 10k (part of #772).
- Open question on idle redraws in the macOS probe closed: not Text³ (#757).
- docs/ARCHITECTURE.md has a code map (feature area to crate, files and entry functions) so agent briefs can point to it instead of searching (#774). Every path and name was checked against main.
- Huge single paragraphs are parsed in a window around the edit; the block-grammar parse (about 0.17 s) is what is left of #760.
- run-windows.ps1 prints each step and reuses unpacked editors (#777).
- #835: macOS editor comparison ignores the window server's ±1–2 recomposite of idle windows (`ROUNDING` in mac-helper.swift, recorded per run as `rounding`); Text³ `type-long-line-end` 39 of 40 keys missed → 0, timeouts 40 → 0; `scroll-long-line-end` passes. Cause shown with a bare Metal and a bare Core Animation window; Text³ draws nothing while idle (docs/BENCHMARKS.md).
- macOS editor comparison key workloads no longer fail on a stale focus reading (#833).
- Editor comparison names the app that took the keyboard (#807).
- Earlier entries: docs/archive/STATUS-2026-12.md. New entries are added here by scripts/collate-changes.py.

## Rebrand to Text³ (2026-11-27)
Owner approved the rename to Text³ (handoff package, D27) and the
repository rename to Zanttux/text3. Branch `rebrand/text3`: assets,
crate rename, branding, data-folder migration with compatibility for
earlier versions, installer/DMG/website. What is kept for upgrades and
rollback: docs/COMPATIBILITY.md.

## Owner decisions (2026-11-25)
Approved: MPL-2.0, egui/eframe, public repository with delegated routine
GitHub operations, single-colour wordmark and icon as working assets.
Standing order: no questions to the owner (D19).

## Owner-only items (never block work)
- Automatic installation of updates needs code-signing certificates
  (Apple Developer ID, Windows Authenticode) and a key for signing update
  manifests. Only the check-and-notify part is implemented.
- Trademark and domain clearance for "Text³"/"text3" (EUIPO, PRH, USPTO,
  WIPO) before any launch announcement (D27).
- The lynx is retired; the T³ mark is the identity (D49, #725). Uploads
  only the owner can make once #725 is merged: the GitHub social preview
  (Settings › General › Social preview: `assets/brand/social-preview.png`),
  the Microsoft Store listing's screenshots (their title bars show the
  old icon; retake from the next build, docs/TESTING.md #408) and any
  store logo entered by hand in Partner Center or App Store Connect (the
  app icons themselves ship inside the packages).

## Repository settings (verified 2026-11-25)
Squash merge only, branches deleted on merge, wiki off, discussions on.
Private vulnerability reporting, Dependabot alerts and security updates,
secret scanning and push protection on. Actions: GitHub-owned actions
only, default token read-only, cannot approve PRs. Ruleset on `main`
(no bypass): PR required, three CI checks required and up to date, no
force push or deletion. Labels from config/labels.json; milestones M0–M8.
Solo-owner policy: PRs need passing CI, no approving review is required
because nobody independent exists; no fake approvals.

## Next
- Windows and Linux runtime smoke test (needs a machine or VM): open,
  edit, save, menus, shortcuts on non-US layouts.
- Manual screen-reader (VoiceOver) and IME pass on macOS.
- Release preparation for 0.1.0: unsigned archives exist (`Package`
  workflow); still SBOM, Linux desktop entry and icon, release notes;
  publishing waits for the owner (signing).
- Smaller: done 2026-11-30: incremental word wrap (no 1 M-character limit) and Mermaid timeline, mindmap and quadrantChart in Markdown preview.
