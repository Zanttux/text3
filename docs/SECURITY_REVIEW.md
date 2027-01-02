# Security review before the beta (#995)

Reviewed 2026-12-27 on main plus the theme-import and extension-package
branches, which are now in main. Published after 0.2.7, the first release
with the fixes for findings 1 to 5 and 7.

| # | Severity | Finding | State |
| --- | --- | --- | --- |
| 1 | High | Stage ran a repository's Git hook | Fixed in 0.2.7 (#1024); never in a numbered release |
| 2 | High | Stage could run a command through a lazy fetch | Fixed in 0.2.7 (#1024); never in a numbered release |
| 3 | Medium | A hostile `.editorconfig` froze Text³ | Fixed in 0.2.7 (#1024); **0.2.6 and older are affected** |
| 4 | Low | Temporary save files briefly readable by others | Fixed in 0.2.7 (#1020) |
| 5 | Low | No limit on image decodes in the preview | Fixed in 0.2.7 (#1021) |
| 6 | Low | Build code can reach the signing steps | Open, #1022, after the beta |
| 7 | Low | Releases did not wait for the dependency check | Fixed in 0.2.7 (#1023) |

Stage came to main after 0.2.6, so findings 1 and 2 were only in nightly
builds. The descriptions below are of the code as it was when reviewed;
line numbers are from then.

## Threat model

Assets: the user's files and unsaved text, their account (code execution), privacy (no
unexpected network), the released binaries and signing keys.

| Attacker | Controls | Needs from the user |
| --- | --- | --- |
| Author of a downloaded folder, archive or repository | files, `.git`, `.editorconfig`, images | open a file, sometimes one click |
| Author of a theme, `.language`, recipe or package | that data | import or copy it |
| Another local user on a shared computer | shared directories | nothing |
| Network or release-feed attacker | the update response | update check enabled |
| Supply chain | a dependency or CI action | a release build |

Out of scope: malware already running as the user, and a compromised OS or GitHub account.

## Method

Static reading and grep only. Nothing in the repository was built, tested or run. The Git
findings were reproduced with stock `git` 2.54.0 in a throwaway repository,
using the same arguments and environment as `gitindex.rs` (Text³ itself was not started).
CI, ruleset, environment and alert state were read with `gh api`.

## Findings

### 1. HIGH: "Stage" runs a repository's `post-index-change` hook
`crates/text3-io/src/gitindex.rs:255-276, 332-337`
`update-index --cacheinfo` writes the index, and Git then runs the `post-index-change` hook
from `.git/hooks` or the repository's `core.hooksPath`. The module comment ("The plumbing
commands used run no hooks", line 17; also ADR 0008) is wrong.
Scenario: the user extracts a zip or tar that contains `.git` with an executable hook (on
Git for Windows no executable bit is needed), opens a changed file and uses Stage. The hook
runs as the user. A plain `git clone` does not carry hooks, so delivery is an archive, USB
stick or shared folder. `safe.directory` does not help: the user owns the files.
Reproduced: the hook's marker file was created.
Fix: add `-c core.hooksPath=/dev/null` to every call; add a regression test with a hook.
Done: every Git call runs with `core.hooksPath=/dev/null`.

### 2. HIGH: "Stage" can run a command through a lazy fetch of a missing blob
`crates/text3-io/src/gitindex.rs:309` (`cat-file blob`)
If the repository config declares a promisor (partial clone) remote and the index names a
blob that is absent, `cat-file` fetches it. The repository also chooses
`remote.<name>.uploadpack`, which Git runs through a shell. A lazy fetch can also use the
network, against PRIVACY.md (including in a Microsoft Store build if it can start git; not
checked).
Scenario: as in 1, with a crafted `.git/config` and index. HEAD stays valid, so the change
marks and Stage appear normally.
Reproduced: the `uploadpack` command ran.
Fix: set `GIT_NO_LAZY_FETCH=1` and `GIT_ALLOW_PROTOCOL=` (empty). The second also covers
older Git and overrides repository `protocol.*.allow` (checked: "transport 'file' not
allowed"). Consider also refusing Stage when the repo config has `partialclone`/`promisor`,
and test both cases. `-c protocol.allow=never` alone is not enough.
Done: both variables are set for every Git call.

### 3. MEDIUM: a hostile `.editorconfig` hangs or crashes Text³ on open
`crates/text3-app/src/editorconfig.rs:68-113, 155-175`; called on the UI thread from
`crates/text3-app/src/shell.rs:998`
- The glob matcher backtracks without memo: a section like `[**a**a**a**a**a**a**a**b]` is
  exponential in the path length.
- `{...}` recurses once per brace group and copies the rest of the pattern each time: a
  header with very many `{}` exhausts the stack or memory.
- `read_to_string` has no size or file-type check, in every parent folder: a huge file, a
  symlink to `/dev/zero` or a FIFO in an archive exhausts memory or blocks forever.
Scenario: extract an archive, open any file in it: frozen or killed, unsaved work in other
tabs depends on the last recovery checkpoint. If the session reopens the file, it can repeat
at each start (inferred, not tested).
Fix: regular files only, size cap (e.g. 64 KB), cap on section length and brace count, and a
matcher with a step budget.
Done: a size cap (128 KiB), a pattern length cap (1024) and a step budget.

### 4. LOW: temporary save files are briefly more readable than the original
`crates/text3-io/src/file.rs:578-600` (also `write_new` at 621, backup in `write_in_place`)
The temp file is created with `0666 & umask`, the content is written, and only then are the
original's permissions applied. Another local user who can list the directory can open a
`0600` file's new content in that window (large files, slow volumes).
`fs::set_permissions(&tmp.path, ..)` at 591 also acts by path: in a directory where the
attacker can rename entries (group-writable, no sticky bit), swapping the temp name for a
symlink changes the permissions of another file of the victim.
Fix: create with mode 0600 when permissions will be copied, and set them on the open handle
(`File::set_permissions`) before writing.
Done: #1020.

### 5. LOW: Markdown preview has no limit on concurrent image decodes or total textures
`crates/text3-app/src/imagecache.rs:77-105`
One thread per distinct image, each up to 256 MiB of allocation; textures are never evicted.
Scenario: an archive with a `.md` and hundreds of large, highly compressible PNGs; opening
the preview exhausts memory. Per-image limits (20 MiB, 8192 px) do not bound the total.
Fix: a small worker pool, and a budget for total decoded pixels.
Done: three decodes at a time and a memory budget (#1021).

### 6. LOW: dependency code can reach the signing steps in the same CI job
`.github/workflows/package.yml:229-260` (and 307 for the store job)
Building before importing the keys keeps build scripts from *running* next to the keys, but
a build script runs as the same user on the same runner: it can append to `$GITHUB_ENV`,
change `scripts/package.py` or plant a tool on `PATH`, which later steps execute with the
certificate and notary key present.
Needs: a malicious dependency version accepted into `Cargo.lock`.
Fix: build in a job without secrets, sign its artifact in a second job that compiles
nothing; or correct the comment and accept the risk.
Open: #1022.

### 7. LOW: releases are not gated on the dependency check
Ruleset "main" requires only the three `rust (...)` checks: not `cargo-deny`, not CodeQL,
0 approving reviews. `publish` (`package.yml:382`) needs only the package jobs, so a push
with a failing advisory check still replaces the nightly.
Fix: make `cargo-deny` a required check.
Done: `cargo-deny` runs in the package workflow and publishing needs it (#1023).

### Info
- Fixed in #1031: Windows Arm jobs downloaded `rustup-init.exe` without a checksum (`package.yml:78, 131`); one
  of them produces a released binary.
- `settings`, `session`, `recent`, `macros` are written with umask permissions
  (`settings.rs:524`, `session.rs:343`, `macros.rs:120-122`). On a multi-user Linux system others
  may read file paths and recorded macro text. Recovery and history are 0700/0600.
- Saving replaces the inode. Fixed in #1235: owner and group are kept, so a group-specific mode
  no longer applies to a different group. Fixed in #1242 for document saves, through open handles:
  on Linux the POSIX access control list, `user.` attributes and the SELinux label are kept, and a
  list that the folder's default gave the temporary file is removed; on macOS the attributes are
  kept, quarantine among them. A save goes in place instead when a Linux list cannot be read, set
  or removed, when a file with a list cannot keep its owner and group, or on macOS when the names
  cannot be listed or quarantine cannot be read or set (a refusal is accepted when the new file
  already has a quarantine mark, as the store sandbox may give one). The list is set last, so by
  mode and list the temporary file is the writer's alone until it is complete. Not copied:
  `security.capability` (a write clears it); the rest of Linux `security.`, `trusted.` and
  `system.`; on macOS what the system keeps (`com.apple.provenance`, `macl`, `rootless`,
  `decmpfs`, `com.apple.system.`), code signatures of the old contents (`com.apple.cs.`), names
  flagged `C` or `N` (xattr_flags(3)) and an encoding claim that is no longer true; values over
  1 MiB and what exceeds 4 MiB in all. A `user.` attribute, label or macOS attribute other than
  quarantine that cannot be set is lost without a message. `user.` attributes that describe the
  old contents, such as checksums of other programs, are kept and are then stale.
  Exports, the PDF swap, recipe saves and settings imports copy no attributes. Where the old file
  has a macOS or Linux list, the list may deny somebody what the mode allows (and on Linux the
  group bits are its mask), so only the owner keeps rights to the new file. The exception (#1250): on
  macOS, when an empty file made in the folder gets exactly the old file's entries, flags included,
  and its owner and group, that list and the old mode are kept (not for hard-linked files written in place, which keep both
  anyway). The PDF swap's partial file gets the folder's list either way. A file whose metadata cannot
  be read is taken to be 0600. On Linux the owner-only rule also covers a
  file that may be written but not read, as a list can still be asked about. Still open there: a file without a list, in a folder
  with a default list, gets that list, and the copied group bits become its mask.
  Fixed in #1250: a document save keeps a macOS access control list (`text3-macacl`, the
  reviewed `unsafe` calls). In a folder with a list, private temporary files and backups are made
  with none of its entries, from the moment they exist; the old file's list is set after the
  content and before the mode, so a file without one stays without. A list that cannot be set
  leads to a save in place, as does one that denies deleting (the temporary file is emptied, its
  list taken off and it is removed). A list that denies reading it also denies `stat`, so such a
  save is refused, as before. Still open: the PDF swap makes its partial file in the ordinary way,
  so it gets what the folder passes on, also over a file with another list; on a file system that
  cannot make a file without its folder's list, the save goes in place. Since #1258, where a folder
  with a list would let no temporary file be removed or take the file's place (`delete_child`
  denied), the system is asked first (access(2) with `_DELETE_OK` and `_RMFILE_OK`, only in such a
  folder or for a file with a list) and none is made: documents and exports are written in place,
  recipe saves and settings imports fail and say why. A file whose own list lets it be deleted is
  still replaced by a document save, and by an export or recipe save when the folder hands that list
  on. Left behind there: one empty file for each file newly made, as only the temporary file shows
  what the folder hands on; one each time for a locked file, a file whose group cannot be kept or
  whose list denies reading it, a recipe save of a missing file, an export through a link in such a
  folder, and a save that could replace the file but fails while writing or cannot set its list
  (#1298); and, when `save-backups` cannot be used, the backup beside the file. Linux folders set
  append-only by root (`chattr +a`), and NFSv4, CIFS and Windows lists that deny deleting, are not
  asked about and can still keep an empty temporary file of each save (read from the code, not run).
  What the signed Mac App Store build's sandbox does with these calls has not been run. NFSv4 and CIFS lists are not
  POSIX lists and are not seen, so such a file can become open to more users. Not yet known:
  what the signed Mac App Store build lets a save do with quarantine; it has to be run to see.
  A file that cannot be given to its owner again is written in
  place behind a private backup, as files with several hard links are and, since #1236, files in
  a folder that lets no file be made or replaced. The backup (`.NAME.text3-backup`) is in
  `save-backups` in the recovery folder, or next to the file when it cannot be there. So in
  portable mode it is on the portable drive for a moment, and it is only as durable as the disk
  that folder is on. A
  crash or power loss during that write can leave the file cut off; the old text is then in the
  backup, which only the user who saved can read. Since #1245 a document save also keeps a
  record beside it in `save-backups` (mode 0600: the file's full path, time, encoding, lengths
  and FNV-1a hashes), written and synced before the file is touched and locked until the save
  is over; `cut_saves` finds those left behind. The app asks after the first frame. Records are read as untrusted input: at most 256 KiB, one exact form, no links. A
  record holds no path of a file to remove, only a 32-digit token in our own name for the
  backup, in `save-backups` or next to the file. The token is new for every save, and the
  backup is removed only while it holds the recorded old length and hash, and only after the
  record. Nothing is removed before the saved file has been flushed to the disk. A save whose
  old text could not be written back is marked and always reported, as a later flush can
  succeed though data was lost; an ordinary save does not remove a reported record. A record goes
  when the user chooses Delete Old Text, or when the dialog about it has been shown and the tab
  restored with the newer unsaved text for that file is then saved to it (not after that tab has
  taken the file's text again; the backup stays, and a record locked by another instance is
  left). A later successful Overwrite by the process whose save failed removes its own
  unreported record. If marking fails, only that process knows; a restart within the
  same boot is not covered, nor is an app killed while the old text is being written back
  after a sync error. A file system that refuses the token's name for its length gets the
  numbered backup name and no record. Without file locks or a writable folder there is no record and
  the save goes on. Two machines sharing a recovery folder on a mount without working locks
  are not protected from each other. Windows writes no records in use, as it does not save in
  place. Left behind by a crash at an unlucky moment, and not cleared: a backup without a
  record, or a half-written `*.text3-save-new` with only the path in it. A file in a
  group its owner does not belong to is replaced, and changes group, only when the group may do
  the same as everybody else.
- The "open this link?" dialog (`shell/dialogs.rs:523`) shows the URL unfiltered; bidirectional
  characters or `user@host` can mislead. Only http, https and mailto get that far.
- A portable Windows copy run from a folder with foreign DLLs is exposed to DLL planting
  (no `SetDefaultDllDirectories`; helper programs are already started by full path).
- `serde`, `serde_core`, `serde_derive` 1.0.229 and `pin-project-lite` are reported yanked by
  the last green `cargo-deny` run on main. Look up why and update when a fix exists.

## What was checked, per scope item

1. **Files** (`text3-io/src/file.rs`): atomic temp + `create_new` + rename + fsync; symlink
   chain bounded and preserved; read-only refused; hard links written in place with backup;
   external change by length, mtime and FNV hash. The check-then-rename race is inherent.
   FNV is not cryptographic, which is acceptable for accidental change. Folder search skips
   symlinks and dot entries; replace uses `SaveMode::Expect`. Findings 4.
2. **Recovery, session, settings** (`recovery.rs`, `history.rs`, `session.rs`, `settings.rs`):
   folders 0700, files 0600, checksum and length checks, size caps. Info item on the rest.
3. **Markdown** (`text3-markdown/src/lib.rs`, `mermaid*`, `images.rs`, `preview_pane.rs`):
   raw HTML stays text; no remote loading; UNC and `file:`/`data:` blocked; images outside
   the folder need consent (canonicalized); depth 48; Mermaid size, node and edge caps;
   web links need confirmation; relative links only open a regular file as text. Finding 5.
4. **Network** (`update.rs`, grep for sockets and HTTP): one GET to api.github.com, HTTPS,
   15 s and 1 MiB limits, release page prefix validated, nothing downloaded or run. No other
   network code found in project crates. Exception: finding 2 (through git).
5. **Untrusted data** (`extensions.rs`, `theme_import.rs`, `themes.rs`, `user.rs`,
   `recipes.rs`, `recipe.rs`, `search.rs`, `json.rs`, `markup.rs`, `yaml.rs` caps, `git.rs`):
   packages are well bounded (no links, `O_NOFOLLOW`, strict manifest, caps, no overriding
   built-in languages); import is size and depth limited and never overwrites; JSON tree is
   iterative with iterative drop; XML entities not expanded; regex has a size limit; the Git
   object reader is bounded and executes nothing. Finding 3 is the exception. Icon paths are
   compiled in (no icon packs are loaded).
6. **Shell, command line, instances** (`cli.rs`, `shellreg.rs`, `recovery.rs`): there is no
   socket or pipe handover; instances only share files, so nobody can connect. `--` ends
   options; registry and desktop entries quote the path; Windows system programs by full path.
7. **Printing, PDF** (`text3-platform/src/print*.rs`, partial reading): partial files are
   created with `create_new`, flushed, then linked or swapped; GTK is loaded by soname.
8. **Child processes and git**: the `Command::new` sites of the app, platform and io crates
   reviewed (not the build script). No shell is used
   by the application. `gitindex.rs`: environment cleared, `fsmonitor` off, `--literal-pathspecs`,
   `--no-filters`, `--`, timeout. Findings 1 and 2.
9. **Packaging and CI** (all workflows except parts of `editors.yml`, `text3.iss` partial,
   entitlements, manifest): actions pinned by SHA and limited to GitHub-owned; default token
   read-only; no `pull_request_target`; no untrusted event text in `run` steps; signing
   environment limited to `main` and `v*`; per-user installer; minimal store entitlements;
   hardened runtime; release attestations. Findings 6 and 7.
10. **Unsafe code**: forbidden workspace-wide; only `text3-platform` (about 476 matching
    lines, 435 `SAFETY` mentions) and `text3-language/src/packed.rs` (3) relax it to deny.
    Sampled and found sound as stated: `packed.rs:54` (length check, `OnceLock`),
    `unmap.rs` dlopen `RTLD_NOLOAD`, `signals.rs` handler (atomics and `write` only, errno
    restored), `print.rs` fsync, `xbel.rs` `geteuid`, the Windows system
    folder calls in `lib.rs`. Added after this review and not part of it: the StoreKit calls
    of the Mac App Store build, `store/macos.rs` (#1262), with test doubles in
    `store/macos_tests.rs`. Likewise the Windows.Services.Store
    calls of the Microsoft Store build, `store/windows.rs` (#1262): one `unsafe` block
    (`IInitializeWithWindow`, the app's own HWND), callbacks that no panic leaves, and the
    decisions in `store/addons.rs`, tested with a made-up store on every system. The GTK and fontconfig `transmute` tables depend on hand-written
    signatures; they were not compared with the C headers.
11. **Dependencies**: `deny.toml` had no ignored advisories and no license exceptions when
    reviewed (one was added later the same day: D63, #1037);
    unknown registries and git sources denied; `Cargo.lock` used with `--locked`. No open
    CodeQL or Dependabot alerts returned by the API (CodeQL analysed Rust 2026-12-27).
    `vendor/eframe` and `vendor/winit` are documented patches.

## What was NOT checked

- No dynamic testing, fuzzing, or run of Text³; findings 3, 4, 5 and 6 are from code only.
- Findings 1 and 2 not tried on Windows or with older Git versions.
- Most `unsafe` blocks, especially `print/win.rs`, `print/macos.rs`, `title_bar.rs`, `drawables.rs`.
- `vendor/` was not diffed against upstream; third-party crate source was not audited.
- Tree-sitter grammars, comrak, image decoders and parser robustness against crafted input.
- Spell-check engines, fonts, `migrate.rs`, `bookmarks.rs` (Mac sandbox), local history purge,
  CSV editing and log views in depth, website and `scripts/store`.
- Built installers, signatures and notarization of actual release files.
- Signing keys and `~/.config` were deliberately not read.
