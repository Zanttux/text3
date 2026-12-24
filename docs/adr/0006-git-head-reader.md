# ADR 0006: Reading a file's committed version without running `git`

- Date: 2026-12-24
- Status: Accepted (PM-delegated decision, senior developer for #466).
  Recorded as D55.
- Issue: #466 (G1 design:
  https://github.com/Zanttux/text3/issues/466#issuecomment-8041645035).

## Context
Change marks in the gutter and Compare with Committed Version need the
bytes of the open file as of `HEAD`. Running the `git` program in a
folder the user just opened can execute code from that repository:
`core.fsmonitor`, `core.sshCommand`, filters (`filter.*.clean`), hooks
and diff drivers are all commands stored in the repository's own
configuration, which an attacker controls in a downloaded project.
Text³ has no workspace-trust prompt and should not need one for a
read-only feature (G6: untrusted input is never executed). The reader
must also stay off the first frame, cost nothing outside a work tree and
keep the binary inside its budget (G2, #310, D39).

Only one question has to be answered: "what are the bytes of path P in
the commit `HEAD` points at?" That is `HEAD` → (symbolic) ref → commit →
tree entries along P → blob, with objects loose or in packs (deltas).
No index, status, history walk, network or writing.

## Options measured
Both were built into the application with the release profile (fat
LTO, D39) on an Apple M5, macOS arm64, stripped binary
`target/release/text3`, from main `2dbb8297`. A: `gix` added to
text3-app with one call (discover, `HEAD` commit, tree lookup, blob)
behind an environment variable in `main`, so the linker keeps it; it
read this repository's `Cargo.toml` correctly. B: this branch, the
whole feature.

| | main | A. `gix` 0.91, `default-features = false, features = ["sha1"]` | B. own reader (`text3_io::git`) |
|---|---|---|---|
| Release binary | 42,312,048 B | 42,894,608 B (+582,560 B, +1.38 %) for `gix` and a one-call probe alone | 42,427,840 B (+115,792 B, +0.27 %) for the whole first slice: reader, worker, diff, gutter drawing, commands, setting and 15 strings in 26 locales |
| New crates in Cargo.lock | — | 63 (gix and 51 `gix-*` crates, jiff, parking_lot, prodash, sha1dc, faster-hex, arc-swap, defmt and others) | 0 (`miniz_oxide`, already built for PNG and the deflated locales, becomes a direct dependency of text3-io) |
| Licences (cargo-deny) | — | `licenses ok`, `bans ok` (MIT OR Apache-2.0) | unchanged |
| `unsafe` in new code | — | lines containing `unsafe` in the new crates' sources: lock_api 374, parking_lot_core 269, faster-hex 266, parking_lot 107, jiff 79, arc-swap 71, defmt 32, sha1dc 24, gix-pack 12 (memory-mapped packs), gix-path 10, and fewer in 10 others | none (`unsafe_code = "forbid"` in the workspace) |
| Can start programs | links `gix-command` (used by gix for credential helpers, filters and similar) though our calls never reach it | no process API is used anywhere in the module |
| Start-up cost | none when lazy (both are only called from the worker thread) | none: no thread, no file-system call before the second frame, and none with the setting off |
| Formats | everything Git has | loose objects, pack index v2, packs with offset and reference deltas, `packed-refs`, symbolic refs, linked work trees (`gitdir:` + `commondir`), SHA-1 and SHA-256; not: alternates, pack index v1, multi-pack-index only, reftable, partial clones with promisor objects (these give no marks, never an error) |
| Code to own | — | about 770 lines plus 360 lines of tests, from Git's published format documentation |

Reading a 4.5 KB file from this repository's own linked work tree (33,333
packed objects, debug build) took 2–7 ms with B, and its bytes matched
`git show HEAD:<path>` for three files (one-off check, not a benchmark).

## Decision
**B, the own read-only reader** (`text3_io::git`), written for Text³ from
Git's documentation of the repository layout and the pack and pack index
formats (G10: no code from another implementation; `gix` was only built
and measured as a dependency, its source not read).

- It never starts a program, reads only `HEAD`, refs, `packed-refs`,
  `gitdir:`/`commondir` files, the `extensions.objectFormat` line of
  `config` and objects, and acts on nothing in the configuration.
- What is bounded, per object read: its inflated size (64 MiB for
  trees, commits and delta bases; the caller's limit, 2 MiB, for the
  blob); the inflated delta data kept for its chain (64 MiB together);
  the bytes delta application writes (256 MiB together); the chain depth
  (4095, Git's largest `--depth`), and a chain that comes back to a
  (pack, offset) already on it fails at once. Also bounded: the symbolic
  ref chain (5), `HEAD`, ref, `gitdir:` and `commondir` files (4 KiB),
  `packed-refs` and `config` (32 MiB), packs looked at (1000); pack index
  tables must fit their file; ref names may not leave `refs/`; only
  regular files are opened (a FIFO or device would block). Not bounded:
  the folders `discover` walks up (one metadata call each, to the root).
  A malformed or hostile repository makes the read fail or costs the
  change-marks thread bounded time (the limits above; the worst case was
  not measured), which shows as
  "no committed version"; the interface thread never reads the
  repository (Compare with Committed Version is read on the worker too).
- Object ids are not re-hashed (no SHA-1 code is needed); a corrupt
  object can give wrong marks, never a write.
- It runs only on the change-marks thread (`text3_app::gitmarks`),
  started on the second frame or later when a shown tab has a file and
  Settings › Editor › "Mark changed lines in the gutter" is on (default
  on), and on demand for Compare with Committed Version and Next/Previous
  Change. Outside a work tree it does a few `stat` calls up to the root
  once per file and stops.

Not chosen: A gives every format for free, but 63 crates (twice the
binary cost of B), memory-mapped packs (unsafe) and process-starting code
linked into the binary for a one-question feature; G5 asks for the
alternative of not adding a crate, and here it is small and testable.

## Consequences
- Repositories using alternates, reftable or a multi-pack index without
  `.idx` files, and blobs missing from a partial clone, get no marks. If
  users report these, extend the reader or revisit A.
- `HEAD` is read again after every save and when the window regains
  focus (a generation counter: every file's `HEAD` is looked at again,
  background tabs included, when next compared); the committed text is
  cached per file and commit on the worker for the 8 most recently used
  files (at most 2 MiB each).
- The reader's tests build repositories byte by byte (loose objects,
  packs with both delta kinds, `packed-refs`, linked work trees,
  SHA-256), never by running `git`.

## Reversal
Remove `crates/text3-io/src/git.rs`, `crates/text3-app/src/gitmarks.rs`
and `crates/text3-app/src/shell/changes.rs`, the three menu actions and
the setting; or swap the body of `gitmarks::committed`/`base_of` for
`gix` (option A) without touching the UI.
