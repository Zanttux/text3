# ADR 0004: Update channel (stable / nightly) and the first-start question

- Date: 2026-12-01
- Status: Accepted (Claude, owner request #295; G1 review on the issue).
  Amends D23: the in-app update check may now look at the `nightly`
  pre-release, but only when the user chooses that channel. Recorded as D38.

## Context
The owner asked (#295) for an update check at start-up and a way to follow
nightly builds. Until now Settings had one check box, "Check for updates
once a day", off by default; an automatic check that found a release
opened a dialog at start-up, and the check ignored the rolling `nightly`
pre-release (D23). Builds are unsigned on Windows and Linux (#174), so any
automatic download or install would let whoever compromises a release run
code on every user's machine.

## Decision
- **Setting.** One combo box, "Check for updates": Off / Stable releases /
  Nightly builds, default Off (`update_channel` in the settings file).
  Earlier versions' `check_updates=true` reads as Stable; `check_updates`
  is still written so an earlier version sharing the file keeps working.
- **Stable** is unchanged: newest versioned release by semantic version.
- **Nightly** fetches `releases/tags/nightly` with the same HTTP client,
  15 s timeout, 1 MiB response limit and user agent as the stable check,
  at most once a day, at start-up, and never when Off. A build published
  by GitHub Actions from a push to Zanttux/text3 records its commit and
  build time (build.rs, from `GITHUB_SHA`; nothing is added to the
  workflows); pushes to main are also marked nightly. The nightly release
  is newer when its `target_commitish` differs from this build's commit
  and it was published after this build was made. A local build knows no
  commit and is told about any nightly. Notices name the nightly's date
  (UTC), not a version.
- **Manual check** (Check for Updates…) with checks Off asks the channel
  the build came from (nightly builds: nightly).
- **Notice, not modal.** An automatic check that finds a newer build shows
  a status-bar button ("Text³ 0.3.0 is available", "A newer nightly build
  is available (2026-12-01)") until it is clicked or Text³ quits. It is the
  status bar's first keyboard stop (F6, Tab) and is announced politely.
  Clicking opens the existing Update dialog, which links to the release
  page. A manual check keeps the dialog.
- **First start.** The default-apps window becomes "Set Up Text³" and gets
  one unticked check box, "Check for updates once a day", saved as soon as
  it is toggled; on a nightly build ticking it chooses Nightly. A separate
  `updates_asked` flag means people who already answered the default-apps
  offer see the question once; copies that cannot change default apps
  (portable, macOS outside Text³.app) show only this check box and Close.
  The App Store build never checks and never asks.
- **No download or install** of any kind, and no control for it, until
  builds are signed and each update is checked against a Text³ update
  signature (#174). The UI never mentions signing either way, nor says
  "verified" or "safe": the nightly detail says only that nightlies are
  made from every change and not tested like releases (PM decision
  2026-12-01 on #317: "not signed", as the review proposed, is false for
  the macOS nightly, which is signed and notarized).
- **Preselection** (PM decision on #317): on a nightly build, the
  first-start check box and a manual check with checks Off use Nightly;
  the Settings combo box is always an explicit choice.
- **Review fixes on #317**: the window is titled "Set Up Text³" only when
  it asks about updates; from Settings › Default apps it keeps "Open files
  with Text³". A window with only the update question makes no
  default-apps queries (no `xdg-mime` before the first frame). On a
  nightly build the check box's detail says it checks for nightly builds,
  which are not tested like releases. A missing `nightly` release (main's
  Package run deletes and recreates it) is reported like a network error,
  not as "no releases". `scripts/measure-startup.py` answers both
  first-start questions, so start-up numbers stay a plain start.
- **First check**: ticking the first-start box saves the choice; the first
  automatic check runs at the next start, because the start-up check runs
  before the window is shown (accepted on #317).

## Alternatives
- A separate first-start prompt for updates: two interruptions instead of
  one (UX rule 7).
- A dialog for an update found at start-up (the old behaviour): with a
  nightly channel it would interrupt almost every day.
- Comparing nightly builds by date alone: our own nightly is published
  after it is built, so it would always look newer; by commit alone: a
  build newer than a failed nightly publish would be offered an older one.
- A build-time variable in the Package workflow: needs a workflow change;
  GitHub already exports `GITHUB_SHA`, `GITHUB_REF` and
  `GITHUB_EVENT_NAME` to build scripts.
- Automatic install: rejected until #174 (signing and an update signature).

## Consequences
- One request to api.github.com per day at most, only after the user opts
  in; nothing about the user or their files is sent (PRIVACY.md).
- Nightly users who choose Nightly builds hear about every merged change.
- Local builds with the Nightly channel are always told about the nightly.
- Benchmarks and screenshot scripts write `updates_asked=true` so the
  first-start window stays out of their runs.

## Reversal
Drop the Nightly channel (`UpdateChannel::Nightly`, `NIGHTLY_API`,
`nightly_status`, `build_info` in build.rs); `update_channel=nightly`
is then unknown and the `check_updates=true` written beside it reads as
Stable. The notice can go back to the dialog in
`Shell::update_found`.
