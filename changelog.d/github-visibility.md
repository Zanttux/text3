### Documentation
- Put platform download buttons and project badges at the top of the README,
  refresh the Text³ social preview, and point new contributors to starting
  issues and Discussions. Plan Friday pre-releases when main has user-visible
  changes and CI is green; next planned release: v0.2.5 on 2026-12-11.

## Status
- GitHub visibility (owner 2026-12-09): original Codex wording and card
  composition, existing Text³ mark/lockup reused unchanged (MPL-2.0).
  G1 designer reviewed before implementation; PNG visually inspected at
  1280 × 640, 22,028 bytes. README comparison and screenshots preserved.
  Package workflow and published assets checked: no macOS Intel download;
  versioned filenames require release-page links. Native CI badge retains
  GitHub status colours; Shields badges use neutral colours.
- G2/G5: social card is repository artwork, not an app asset; existing resvg
  reused, no new dependencies or bundled fonts. G3: descriptive image/link
  alternatives. G4/G6/G7/G9: no file handling, execution policy, app strings
  or product scope changes. G10: no external code/artwork/wording copied.
- G8: independent read-only review found no actionable issues. Validation:
  10 existing make-icons tests passed; PNG dimensions/size, README image
  preservation and comparison position, and git diff whitespace checks passed.
  `PATH=$HOME/.cargo/bin:$PATH scripts/check.sh --quick` passed (fragments,
  fmt, locale/i18n tests, cargo-deny; clippy skipped by --quick). The first
  run could not write Cargo's cache; the permitted rerun passed.
  Full workspace tests, clippy, cross-platform CI and live GitHub README
  rendering not run for this documentation/asset change. Local commit only.
