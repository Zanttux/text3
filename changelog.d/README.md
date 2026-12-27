# Change fragments

Each pull request adds one file here instead of editing the top of
CHANGELOG.md and docs/STATUS.md (parallel pull requests then never
conflict there). `scripts/collate-changes.py --write` moves the
fragments into those files and deletes them; run it in its own pull
request. `--check` only validates them (CI), `--dry-run` also lists what
`--write` would do; without one of the three the script changes nothing.

A fragment `changelog.d/<slug>.md`:

```
### Section name
- The CHANGELOG.md entry, in user words.

## Status
- The docs/STATUS.md "Done" entry (implementation notes, G1 review).
```

The part before `## Status` goes under `## [Unreleased]` in CHANGELOG.md
(merged into an existing `### Section name` there); the part after it
goes at the top of `## Done` in docs/STATUS.md.

A change from an outside contributor ends its entry with
"Thanks to @login (#pull request)."; the maintainer adds it.

A developer-only change (build, CI, tooling) with nothing for users
leaves out the `### Section name` part: the fragment starts with
`## Status` and adds nothing to CHANGELOG.md.
