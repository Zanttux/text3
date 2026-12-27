# Status

Updated 2026-12-27. Version 0.2.6 (pre-alpha; tagged v0.2.6). `nightly`
pre-release published automatically from main (D23); its macOS build is
signed and notarized, Windows and Linux builds are not signed.
M0 complete except trademark search. M1 and M2 done. M3–M5 features
built, exit gates not all met (IME, screen readers, Linux runtime). Now
in M6 (packaging, docs, beta): store releases, printing, Windows
verification and the public launch.


## Release and launch state (2026-12-26)
- GitHub: v0.2.6 pre-alpha published 2026-12-21; `nightly` follows main.
- Microsoft Store: owner pressed Publish for the first submission (0.2.4)
  on 2026-12-20. New versions upload through the Store API (#857); no
  live upload has been run from the workflow yet.
- Mac App Store: 0.2.5 was rejected for a private API (#850, fixed by
  #849). 0.2.6 is waiting for review (watcher state, 2026-12-25).
  Versions are submitted through the App Store Connect API (#848).
- Clearance (#591) is done. Launch point is when the store builds are
  live (#366); the owner writes and posts Reddit/Mastodon himself.
- Full history before 2026-12-20: docs/archive/STATUS-2026-12.md. Read
  only the first 80 lines of this file at session start.

## Since 2026-12-20 (to 2026-12-27)
- Automation: PM routes work to agents and Codex (D54); watcher every
  15 min; weekly hosted-runner editor comparison (#870, #775).
- Performance: Page Down in a 10 MB file (#862), 100 MB open on Windows
  (#863), 2 MiB Markdown paragraph (#865), less idle memory (#860, #861),
  comparison re-measured on macOS and the Linux VM (#871).
- Code: shell.rs split further (#866); README, website and store
  screenshots retaken from 0.2.6 (#873).
- Not fixed: #874 (typing and Page Down under llvmpipe) was closed by
  #876, which added a test and findings only. Passing X11 Expose through
  to eframe and measuring skipped presents needs the Linux VM.
- Store screenshots upload through both store APIs (#879).
- Features: Git change marks, Next/Previous Change and Compare with
  Committed Version (#896; screenshots and start-up check in #899);
  Linux Print notice follows GTK 3 (#894, part of #468); downloads for
  Windows Arm64, Linux Arm64 and Intel Macs (#891).
- Fixes: macOS menu and Notepad++ preset shortcuts (#887, #888),
  trackpad input wait (#886), preview end anchor (#892), Settings Theme
  picker keys and font-size suffix (#902, #905).
- Performance: typing in large Markdown reuses buffers (#897); #821
  stays open, about 9 MiB above its target.
- Print (#468): the owner verified printing on macOS and Windows
  (2026-12-25); done. Linux printing is unverified on a real desktop.
- Research: competitor study of more editors added to docs/PRODUCT.md;
  findings became issues #926 (Smart Actions), #927 (pipelines), #928
  (folder sidebar file operations), #929 (Git hunk stage/discard), and
  #930 (optional Vim mode) (D57). #929 is done on main (#950).
- Website redesign on its own domain text3.app (#915, #920, #923); Store
  listing texts in the repository (#909); support note after updates (#919).
- Themes: keys for editor, tabs and window chrome (#951, #968), live reload
  (#947), icon packs (#972), readable One Dark find matches (#961).
- New: Base64, URL, UUID and timestamp actions (#940); recipe schema and
  runner (#962) and Vim key-state machine (#963), neither in the UI yet.
- PR #967: recipe results are discarded if the selection moves while a
  background run is in progress; regression coverage guards the document.
- Binary size: C#, C++, TypeScript, Ruby and PHP parse tables packed and
  inflated on first use (#983, #985), 42.5 to 27.4 MB on macOS arm64.
- Fixes: floating windows stay centred (#948), pre-release version compare
  (#949), Git reader hardening (#911), macOS Fold/Unfold chords (#914).
- Extensions: ADR 0007 accepted with a threat model (#939).
- 2026-12-26: Stage and Discard Change at the caret (#950); TextMate and
  VS Code theme import (#964), bold/italic/underline tokens (#977);
  readable find matches (#988, #997); bookmark dot (#1003); preview end
  (#922); Spanish texts (#1007, outside contributor).
- Memory: Markdown settle pass (#987, part of #577) and #989.
- Process: outside PRs checked and merged automatically when safe (D61);
  beta checklist docs/BETA.md and project rules (D62).
- Next: daily five `ready` + `priority` (#577, #966, #969, #991); draft PRs
  on Vim, recipes, extensions and macOS indent keys; #953 (folder sidebar
  file operations) passed its second data-safety review and merges on
  green CI; owner's Windows PC benchmarks 2026-12-28 (#306, #327, #663).
- Automation: Codex runs fail since 2026-12-25 (configured model not
  available to the account); the loop falls back to Claude.

## Done
- #910 review follow-up (2026-12-26): regression test now scrolls away from and back to the Markdown preview end at 1.0, 1.5 and 2.0 px per pt, then checks end pinning during incremental layout. A reset-removal probe made the test fail. G1 designer review and G2 headless release measurement against main are in `changelog.d/910-preview-end-scroll.md`. `scripts/check.sh` and locked workspace tests passed locally after rerunning the macOS service checks outside the sandbox.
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
