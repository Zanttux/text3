# ADR 0008: Staging one change in the Git index

- Date: 2026-12-25
- Status: Accepted (PM-delegated decision, recorded as D59).
- Issue: #929 (G1 design: issue comment 8074090459).

## Context
Stage Change must put one hunk of the open document, including unsaved
text, into the Git index without touching the file in the work tree.
ADR 0006 chose an own read-only reader so that Text³ never starts `git`
in a folder the user merely opened. Writing is different: the user asks
for it, and the index is a binary format (v2 to v4, extensions, split
index, sparse index) that Git rewrites on every operation.

## Options
- **A. Own index writer.** Parse and rewrite `.git/index` with checksum,
  extensions and lock-file protocol. No process, but a corrupt write
  damages the user's staging area, v4 prefix compression, split and
  sparse index and `fsmonitor` extensions all need handling, and a race
  with a running `git` is on us. Large, risky, hard to test on every
  index flavour.
- **B. Run the local `git` plumbing (chosen).** `ls-files -s`,
  `cat-file blob`, `hash-object -w` and `update-index --cacheinfo` do the
  whole job with Git's own locking and index handling. Four short
  processes per command, on a worker thread, only after the user chose
  Stage Change.
- **C. `gix`.** 63 crates and `unsafe` (ADR 0006); not chosen again.

## Decision
B, in `text3_io::gitindex`, the only module that starts a program.
- Only on the Stage Change command; the marks and Compare keep ADR 0006's
  reader and never start `git`.
- Environment cleared except `PATH`, `HOME`/`USERPROFILE`, `SystemRoot`
  and temp folders; `LC_ALL=C`, `GIT_TERMINAL_PROMPT=0`.
- `-C <work tree>` instead of a working directory, `-c
  core.fsmonitor=false` (the repository setting that runs a program on
  index access), `--literal-pathspecs`, `hash-object --no-filters` (no
  clean filter or `.gitattributes` command runs), a `--` before the path.
  The repository's `config` and `hooks` are never read, see below.
- Reads are bounded (2 MiB blob, small listing); stderr is capped.
- Refused without calling Git: files not UTF-8 in the document or the
  index, mode other than 100644 or 100755, merge-conflict entries
  (stage > 0), untracked files.
- The new index text keeps every other byte of the staged file and uses
  the line break the index already uses; only lines of the hunk change.
- The user's global Git configuration applies as for any Git use.

## Git never sees the repository's settings (2026-12-27)
`update-index` runs the `post-index-change` hook, from the `hooks` folder
and, since Git 2.54, from `hook.*` settings, and `cat-file` may fetch a
missing object with a program the repository names. Turning such settings
off one by one misses the next one. So `GIT_DIR` is an empty private folder
made for each command and removed after it; `GIT_INDEX_FILE` and
`GIT_OBJECT_DIRECTORY` point at the repository's index and objects. Hooks
and fetching are also turned off by name.

- `core.sharedRepository` is the one setting carried over, as a checked
  file mode, so a group's repository stays writable for the group.
- An index that is a link is refused: Git would follow it and change
  another repository's index.
- Not applied to the repository any more: `safe.directory` (nothing of the
  repository is run) and `includeIf "gitdir:"` in the user's own settings.
- A missing object in a partial clone is an error, not a download.

## Hardening added in review (PR #950)
- The program is resolved once, off the interface thread: on macOS the
  `git` in the directory `xcode-select -p` names, else Homebrew's
  (`/opt/homebrew/bin`, `/usr/local/bin`); the `/usr/bin/git` stub is
  never started, because without Git it opens the Command Line Tools
  install dialog. Elsewhere the first absolute `PATH` entry with a `git`.
  Found nothing: "Git was not found" and Stage Change is greyed.
- Each command is killed after 10 seconds ("timed out").
- Windows: no console window (`CREATE_NO_WINDOW`) and the `\\?\` prefix
  is removed from the work tree path before `git -C`.
- Allowed environment: `PATH`, `HOME`, `USERPROFILE`, `HOMEDRIVE`,
  `HOMEPATH`, `APPDATA`, `ProgramData`, `SystemRoot`, `TMPDIR`, `TEMP`,
  `DEVELOPER_DIR`, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`.
- **Mac App Store build: Stage Change is not offered** (menu, palette,
  context menu); the sandbox gives no `git` program. Discard Change needs
  no Git and stays.

## Consequences
- Needs `git` on `PATH`; without it the status bar says so. The Microsoft Store (MSIX) build has not been checked for starting `git`;
  the message shows and nothing changes if it cannot.
- Between reading the index entry and `update-index` another program may
  stage the same file; Git's lock makes the write safe but the last
  writer wins for that file. Accepted for a single-user editor.
- Windows: the program is found through `PATH` by the standard library;
  the repository's own folder is never the working directory.

## Reversal
Remove `crates/text3-io/src/gitindex.rs`, `gitmarks::stage*`, the two
menu actions and their strings.
