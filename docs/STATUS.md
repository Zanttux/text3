# Status

Updated 2027-01-01. Version 0.2.7 (pre-alpha; released 2026-12-28;
published in the Microsoft Store by 2026-12-29). `nightly`
pre-release published automatically from main (D23); its macOS build is
signed and notarized, Windows and Linux builds are not signed.
M0 complete except trademark search. M1 and M2 done. M3–M5 features
built, exit gates not all met (IME, screen readers, Linux runtime). Now
in M6 (packaging, docs, beta): store releases, printing, Windows
verification and the public launch.


## Release and launch state (2026-12-28)
- 0.2.7: GitHub pre-release published 2026-12-28 (#1046). The Store API
  upload of it stopped with HTTP 400 (#1053).
- First outside contributors are in: CONTRIBUTORS.md (#988, #1007, #1034,
  #1035, #1036).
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
- Automation: agents and Codex (D54), 15 min watcher, weekly hosted-runner
  editor comparison (#870, #775); outside PRs merged automatically when
  safe (D61); beta checklist docs/BETA.md and project rules (D62).
- Performance: faster Page Down and 100 MB open (#862, #863, #865), less
  idle memory (#860, #861, #987, #989), parse tables packed (#983, #985:
  42.5 to 27.4 MB on macOS arm64). #821 stays about 9 MiB above target.
- Features: Git change marks, Compare with Committed Version, Stage and
  Discard Change (#896, #950); Base64/URL/UUID/timestamp actions (#940);
  website on text3.app; theme keys, icon packs and theme import (#951,
  #964, #972, #977, #1017).
- 2026-12-27: optional Vim mode (#967 recipes; #970, #973 Vim), folder
  sidebar file operations (#953), extension data packages (#954).
- Safety (2026-12-27): untrusted-folder Git and .editorconfig (#1024),
  private temporary file on save (#1032), preview image limits (#1033),
  releases require cargo-deny (#1031); zbus advisory fixed, no exceptions (#1037).
- Syntax: Groovy (#1045, outside contributor).
- Print (#468): verified on macOS and Windows; Linux unverified on a real
  desktop.
- Open: llvmpipe typing (#874, needs the Linux VM).
- Next: daily five `ready` + `priority` (#1044, #1047, #1048,
  #1049); #577 waits (needs Claude, budget); owner's Windows PC benchmarks
  2026-12-28 (#306, #327, #663).
- #1041 review follow-up: Japanese is first in the macOS CJK fallback for
  non-CJK interfaces, with a test of the selected shared-Han face. Release
  warm start against main: 138.4 → 141.7 ms; 30 s idle RSS: 107.4 →
  108.2 MiB (bare executables; 20 start runs and two idle runs per build).
- Automation: Codex runs fail since 2026-12-25 (configured model not
  available to the account); the loop falls back to Claude.

## Done
- #1271: Linux `.deb` and portable archives now set directory and program
  modes to 755 and other file modes to 644, independent of umask. Headless
  regression tests cover both package paths with umask 002. Package tests,
  129 benchmark-script tests and `scripts/check.sh` passed on macOS;
  `dpkg-deb` was unavailable here. No UI strings, dependencies, assets, or
  measured runtime paths changed.
- #1240 review follow-up: Linux PRIMARY offers are capped at 1 MiB without
  materializing larger selections on the UI thread; over-limit offers clear
  any earlier offer. Middle click reaches visible text at the right edge
  without a vertical scrollbar and still excludes the minimap. Headless
  tests cover the edge, no-scroll minimap, UTF-8/CRLF paste, undo and redo.
  G1/G6 read-only review passed after a minimap overlap was fixed. G2
  headless 3.05 MiB selection-frame measurement against main, same debug
  workload, six interleaved runs each: median of run medians 332 → 343 µs
  (+3.3%). `scripts/check.sh` passed with a writable copy of the advisory
  database; 148 focused view tests passed. `cargo test --workspace --locked`
  passed app and core, then hit the known sandbox-only `text3-io` mode
  assertion (requested 4755, observed 0755). Linux desktop behavior and
  Windows CI have not been verified. No dependency, asset, locale string or
  outside code added.
- #1237 review follow-up: the Linux dialog probe reads the FileChooser
  `version` property after checking portal ownership, so a running frontend
  without that chooser shows the existing localized recovery status. The
  Debian control file recommends portal GTK and Zenity separately. G1
  designer review kept the status message, background work and status race
  guard; headless tests cover the missing interface and generated control.
  `scripts/check.sh`, `cargo test -p text3-app --locked`, and the focused
  Debian packaging test passed. Locked workspace tests passed the app, then
  reached the known sandbox-only `text3-io` 4755 mode assertion. The Linux
  target check stopped before the app at missing `x86_64-linux-gnu-gcc`; no
  Linux GUI or runtime run. No new string, crate or asset; no first-frame
  work or byte handling changed.
- #1255 CI follow-up: the portal appearance tests use a fixed contrast
  setting, independent of the Windows runner; Windows' native contrast
  colour is consulted only for native high contrast. `scripts/check.sh`
  and `cargo test -p text3-app -p text3-platform --locked` passed for the
  app; three platform integration tests needed normal macOS access, then
  `cargo test -p text3-platform --locked` passed (104 tests). Windows CI
  has not run on this local commit. No new dependency or UI string.
- #1191 review follow-up: Cut with carets on a line and the empty line after
  a trailing newline now preserves the uncut line's break; Find and Replace
  seed only from selected text, so a caret line is never materialized for
  search. Headless regressions cover mixed EOF carets, a final line without
  a newline, a million-character caret line, and an actual selection.
  `scripts/check.sh` passed with a writable copy of the advisory database.
  `cargo test --workspace --locked` passed app and core tests, then reached
  the previously known sandbox-only `text3-io` mode assertion (requested
  4755, observed 0755). No GUI, release benchmark or other-platform runtime
  check was made; no dependency, asset, locale string or outside code added.
- #1140: Undoing Indent, Outdent or Toggle Comment on a very large
  selection no longer freezes the window. Descending edits and their
  inverses compute caret positions in one pass, and bulk caret mapping
  uses indexed displacements. Random-transaction property tests compare
  both paths with the original behavior. A headless release run undid
  Indent on 1,000,000 lines in 154 ms on macOS arm64; no GUI run or
  other-platform runtime check was made. No UI strings, locales, assets
  or dependencies changed.
- #1085 review fix: personal dictionary additions now append under a file lock
  or create exclusively, preserving existing bytes, hard links and symlinks;
  read-only, unreadable and invalid text is refused. Regressions cover external
  edits after load, concurrent additions, byte preservation and links. The
  lock coordinates Text³ writers; unrelated programs that ignore locks can
  still race a write. The nine focused dictionary tests and `scripts/check.sh`
  passed (cargo-deny used a writable copy of Cargo's advisory database).
  `cargo test --workspace --locked` reached the previously known unrelated
  `text3-io` mode assertion: the sandbox gives 0755 for requested 4755.
  No GUI run or Windows/Linux runtime verification was made.
- #971 review follow-up: Vim refuses destructive keys on an external selection
  ending inside a grapheme; Escape clears it. Headless editor regressions cover
  both directions. The ASCII motion fast path brings counted horizontal and
  vertical motions on a 4,096-character line within 5% of `main` in two
  alternating headless release runs (method and raw medians in
  `changelog.d/vim-graphemes-971.md`). No new crate or UI string.
- #1069: leaving full screen through the window system ends distraction-free
  mode after full screen was observed, restoring chrome and the existing status
  message. Editor focus is requested only when no other field has focus;
  a headless regression covers typing into the focused field after exit.
  Headless regression also covers delayed or absent full-screen reports.
  Both focused tests and `scripts/check.sh` passed for the review fix.
  For the original change, the workspace suite's app tests passed with four
  threads, but an unrelated `text3-io` permission test
  expects mode 4755 and gets 0755 in this sandbox (also fails alone). GUI
  and Windows/Linux runtime verification were not run.
- #960 (slice 3 of #930): search and command line for Vim mode, on top of #958 and #959. `*` and `#`, search as an operator motion and `:s` are not done.
- #928 (first slice): the above. G1 design approved on the issue. Data
  safety (G4): create uses fail-if-exists, rename is one no-replace system
  call (`renameat2`, `renamex_np`, `MoveFileExW`), recovery snapshots are
  rewritten under the new path, trashed files keep their tabs open. Names
  that Windows cannot keep (CON, NUL, COM1, a trailing dot or space) are
  refused everywhere. Windows trash uses `IFileOperation` after checking
  that the drive has a Recycle Bin that is on and big enough (on a Windows
  11 VM the shell deleted for good on a drive without one, so that case is
  refused first). Linux follows the freedesktop trash incl. the volume's
  `.Trash/$uid` and `.Trash-$uid`. Tested headless on macOS, on an Ubuntu
  24.04 VM (unit tests and a real trash incl. another file system) and a
  Windows 11 ARM VM (real Recycle Bin, and a drive with the bin turned off:
  the file stays). Not run: macOS real Trash, GUI. No new crates. Not yet:
  drag and drop, copy and duplicate, multi-select, undo of file operations.
- #959 (slice 2 of #930): setting, Tools › Vim Key Mode command, status segment, caret shape, IME bypass, announcements, too-large notice and the "Vim mode" wiki page, on top of the key-state machine of #958. `/`, `n`, `N` and the `:` line are slice 3.
  The layer follows the selection on screen (`Editor::vim_sync`): one made
  with the mouse or a command becomes the Visual one, and an operator acts
  only on text shown as selected; arrows, Home and End extend it; a pending
  operator is dropped when the caret moves some other way. A Visual
  selection that ends on a CRLF takes both characters.
- #916: no code change needed. Checked on a Finnish keyboard (macOS 27.2):
  macOS localizes the menu shortcuts, `Cmd+Ä` indents and `Cmd+Ö` outdents.
- #377: winget manifest prepared (packaging/windows/winget); silent install
  and uninstall tested on Windows 11 with and without administrator rights.
- #900: the AppStream file points at docs/screenshots/linux (1280×837, commit
  abecdc21); `appstreamcli validate` passes on Ubuntu 24.04.
- #656: CI types unsaved text into the real app on Linux (Xvfb), sends
  SIGTERM and checks that the text and the session come back.
- #1023: a release is published only when cargo-deny passes for the same
  commit; rustup-init on Windows Arm is a fixed version with a checksum.
- #1000: `remove_empty_lines` in text3-tools; the step id is
  `lines.remove_empty`, with an underscore like the other ids (the issue
  had asked for a hyphen; no release had it). #998: tests for a stale
  comparison and its undo by @vashisht-k (#1035).
- CONTRIBUTORS.md lists everyone whose pull request was merged.
- #1021: the preview decodes three images at a time, 768 MB kept at most.
- Reverse lines recipe step (#999): `reverse_lines` in text3-tools next to
  `sort_lines`, keeping line ending style and final break; `lines.reverse`
  step in `recipe.rs` and listed in docs/SMART_TOOLS.md. Tests
  `reverse_lines_keeps_line_ending_style_and_final_break` and
  `reverse_lines_step`. No menu command, no UI strings, no new crates.
- #1020: temporary save files are created with mode 0600 on Unix.
- #375, #900: Linux screenshots come from scripts/screenshots/shoot-linux.sh
  (Ubuntu 24.04, GNOME's window manager). The AppStream file follows.
- #966: contrast check of user themes, made when the themes folder is read
  in the background.
- #995: first fixes from the security review before the beta.
- #969: the theme import writes the keys of #935 and the font styles of
  #936; keys the source does not have are not written.
- #991: body text is at least 4.5:1 on the selection in every bundled
  theme and in Text³'s own palettes, tested.
- #942: extension data packages (languages, themes, recipes). Manifest, caps and symlink rules per ADR 0007; 26 locales; wiki page Extension packages.
- #967: Editor::apply_recipe checks the captured selection before replacing text; regression test covers selection movement during a run.
- #956: recipes slice 2. text3_app::recipes (listing read only when the palette opens, job thread, preview rule), Editor::recipe_input/apply_recipe, shell/recipes_run.rs. The Tools menu is static, so it holds Run Recipe… and Open Recipes Folder; individual recipes are in the picker and palette. Package recipes: pass extra recipes::Source to list (hook for #954/#942, not wired). 17 new Fluent keys in 26 locales.
- #994 (part of #382): corrections to the Spanish menu and Settings
  texts, and to the messages they show, in `locales/es-ES/main.ftl`;
  82 messages changed. The other messages are still an unreviewed
  machine translation.
- #929: first slice. Stage runs the local `git` plumbing only on the
  command (ADR 0008, D59); the change marks still never start `git`.
  12 new strings in all 26 locales. Not done: change numbers in the menu
  item names, a tip for why the commands are greyed, a stale-file message.
  Stage Change is not offered in the Mac App Store build. No start-up path touched; nothing new on the first frame.
- #910: a scroll up from the preview's end of less than the 1 pt end tolerance is no longer taken back: the end is not re-pinned until the view is at the very end again. Test at 0.5 pt a frame at 1.0, 1.5 and 2.0 px per pt.
- G1 designer review (2026-12-26): reviewed against `docs/UX.md` rule 10 and `docs/QUALITY_GATES.md`. The slow upward gesture follows the user's fingers; a return to the true end restores stable pinning while layout continues. No control, string, style, or focus behavior changes. The headless round-trip test passed at 1.0, 1.5 and 2.0 px per pt; no manual platform or theme screenshots were captured.
- G2 rendering measurement (2026-12-26, macOS arm64): release `shell::preview_bench::preview_frame_times`, `TEXT3_PREVIEW_BENCH=256`, same generated 256 KiB Markdown and 60 wheel frames / 20 end-resize frames per run. Three alternating runs, `main` a598aedd and this branch b3b44a68. Wheel scroll p50/p95 in ms: main 0.31/0.62, 0.29/0.59, 0.29/0.63; branch 0.29/0.61, 0.34/0.72, 0.27/0.57. End resize p50/p95: main 0.98/2.19, 0.83/2.01, 0.84/2.01; branch 0.83/2.10, 0.83/2.00, 0.84/1.97. Median run p95: wheel 0.62 vs 0.61 ms, end resize 2.01 vs 2.00 ms; no median regression above 5%. Headless UI plus tessellation only; no GPU or displayed-frame measurement.
- #899: the bookmark dot fits between the change bar and the line number
  (G1 on screenshots in four themes); test
  `bookmark_dot_is_clear_of_the_change_bar_and_the_number`.
- Project rules: finish before starting, five open pull requests at most,
  milestones Beta and After beta, docs/BETA.md, monthly backlog review and
  tested automation scripts (D62, docs/TEAM.md).
- Screenshot, benchmark and start-up scripts turn the support note (#917)
  off; it opened over every scripted run. Published results are older than
  the note.
- #965: those four themes set their own `match`; `find_match_cue_is_visible`
  also covers Text³'s own palettes and body text on the fill. The outline
  colour is computed once per paint, not per row. Follow-up to #988.
- #965: `find_match_outline` checks the effective match fill (the default
  included, not only a theme's `match`); `find_match_cue_is_visible` now
  requires a 3:1 cue in every bundled theme. Test `find_match_cue_is_visible`.
  No UI strings.
- Automation marks the issue it works on, and checks and merges low-risk
  pull requests from outside contributors: gate, two reviews, then CI (D61,
  docs/TEAM.md, CONTRIBUTING.md).
- #577 (part): settling 2 MiB of Markdown with a syntax error its chunks
  cannot keep (#680). `bench_settle`, macOS arm64, release, one session,
  main → this change: broken table in the middle of the document
  1257 → 263 ms (target 300 ms met); broken table at its start
  490 → 390 ms (target not met). The other three cases are within 2 %
  (190 → 191, 165 → 168, 214 → 217 ms), typing and first analysis
  (`bench_markdown_chunks`) as on main. `Chunked::clean` marks the chunks
  before the error; `Highlighter::tail` parses only from a heading three or
  more chunks before it, under its enclosing headings, and falls back to the
  whole document when the error reaches further back. Both queries stop
  after the last node they can match (`layers::highlights_end`). Left: with
  the error at the start of the file, the block grammar's parse alone takes
  about 310 ms, so 300 ms needs a cheaper parse there. Fuzz with the final
  code: `long_edit_fuzz` seed 20261225, 8000 rounds in each of its three
  modes, and `errors_parsed_from_near_them_equal_the_whole_document` with
  25000 rounds, all equal to a fresh whole-document analysis. No UI
  strings, no new crates. RSS is #821.
- #821: the syntax worker's text buffers are made with 1/64 of room, so
  typing no longer grows a 2 MiB block into a new one at keys 2 and 3.
  `outline_memory` (outline closed, release, macOS): growth after 20
  characters +2.5 to +5.1 MiB (main +7.0 to +9.4), at most 8 % of the
  size after opening, so the ~10 % goal is met; no CPU regression per key
  (docs/performance/typing-memory.md). No UI strings, no new crates.
- #938 (slice 6 of #932): the importer is a hand-written mapping on the XML
  and JSON readers Text³ already has (no new crate); input is capped at
  1 MiB, 32 nesting levels, no DTD subset or entities. It runs only on the
  click, so start-up and typing are untouched (G2: no measured path). Strings
  in all 26 locales. Real-world theme files were not tried (only hand-written
  samples); no GUI run.
- Themes slice 4 of the plan in #932 is in: per-token font styles. Left: a bold face for the editor font, so `bold` shows.
- #372: README signing list matches `dl_sign` in website/build.py, held together by a test in scripts/test_website_build.py. The website text was already right and is unchanged. The signing policy now says SignPath declined (2026-12-03), the wiki Install page says the Linux packages are not signed, and the README links 0.2.6. No app strings, so no locale changes.
- #975: Zig, R and PowerShell moved to the table lexer (D60, ADR 0009); the
  three grammar crates and their queries are gone. Binary size measured
  before and after in the PR. No UI strings, no new crates.
- #924: `floating::window` re-centres on the main window until the window's centre differs from where it was placed (a move or resize by the person); headless regression test.
- #933 (slice 1 of #932): live reload of the chosen theme file. No watcher
  thread or polling: one `stat` of the chosen file on focus regain, and a
  background read on a save of that file in a tab; nothing for bundled
  themes and nothing new before the first frame. Icon-pack reload waits for
  slice 5 (#937). New string `theme-error-kept` in all 26 locales.
- #933 follow-up: a deleted or emptied chosen theme file keeps the current
  look and says so (new string `theme-file-missing`, 26 locales); a bad save
  during another read still reaches the status bar.
- #952: One Dark sets `match` (#4A4326); the bundled contrast test no longer
  lists an exception and requires 4.5:1 there. No UI strings.
- Themes slice 5 of the plan in #932 is in. Only the chosen pack is read, once, before the first frame; none is read by default. Left: reloading the pack when its file is saved (follows the live-reload change for themes, #947), and screenshots in light, dark and high contrast. There are no file-type icons in the sidebar, so packs have none either.
- #955: crates/text3-tools/src/recipe.rs (parse, run, STEP_IDS registry, limits 32 steps / 64 KiB / 64 MiB), documented in docs/SMART_TOOLS.md. No UI, no new crate; JSON read with the existing json::tree. Fluent strings come with #956.
- #333 (investigation): ADR 0009 proposes moving the least-used grammars (Zig, R, PowerShell first, 2.2 MB) to the table lexer and, as a later spike, deflating the tables in the binary (26.56 → 2.50 MB, 6.2 ms to inflate C#'s). Measurement script scripts/measure-grammar-size.py. No production behaviour changed.
- #958 (slice 1 of #930): `text3-core/src/vim.rs`, no new crate or setting; the machine is only built when a host turns the mode on (it holds no heap until used). Tested headless on small LF and CRLF buffers with counts, `.`, multi-byte text, empty-buffer edges and a random-key no-panic run. Slices #959 (wiring) and #960 (`/`, `:` bar) remain.
- #984 (step 2 of ADR 0009 option b): C++, TypeScript, TSX, Ruby and PHP parse tables packed; one list entry per grammar in `text3-language/build.rs`. macOS arm64 binary 35.77 → 27.42 MB, clean release build +1.8 s. Tables stay resident once loaded (2 to 3.5 MB per language used).
- #982 (step 1 of ADR 0009 option b): C# parse tables packed in `text3-language` (build.rs finds the grammar through `cargo metadata`, harness built for the host, deflated with miniz_oxide). macOS arm64 binary 42.53 → 35.77 MB; first-use inflate 2.5 ms warm. Tables stay resident once loaded (up to about 7 MB after the first C# file, all tables are written; not released: tree-sitter trees point at the language). Next: C++, TypeScript/TSX, Ruby, PHP.
- Themes slice 3 of the plan in #932 is in: eleven new optional keys. Left: a warning for low-contrast user themes, and the importer mapping for the new keys once #964 lands. No keys for conflicts or a separate change colour in the comparison: nothing draws them.
- Themes slice 2 of the plan in #932 is in: eleven new optional keys. Left: a scroll bar key (egui has no separate hook), a warning for low-contrast user themes, and keys for the sidebar, status bar, minimap and git marks (slice 3).
- #925: `update.rs` `cmp_pre` implements SemVer §11 (numeric identifiers as numbers, numeric before alphanumeric, shorter list first); test added to `version_parsing_and_order`. No UI strings.
- #926: Smart Actions added as pure functions in `text3-tools::convert`
  (written from the RFCs, no new crates; UUID bits come from the standard
  library's randomly keyed hasher) and a local UTC offset shim in
  `text3-platform`. 17 new strings in all 26 locales. No benchmarks taken:
  nothing runs before first paint and no typing path changed.
- #926 review fixes: read-only documents are left alone, Base64 decode keeps
  surrounding white space and accepts wrapped lines, UUIDs use the system
  random source (`getrandom`, already in the tree), wiki describes the
  timestamp rules and the Windows daylight-saving limit.
- #464: ADR 0007 and D58 added as "Proposed, needs owner approval"; implementation issues follow after approval. No code, no measurements run (costs marked "to measure in spike").
- #917: the note shows once after an update, including from a build that predates this setting; never on a fresh install.
- #380: README section "Why another editor, and where others win"; numbers copied from docs/PERFORMANCE.md (Mac 2026-12-23, Linux VM 2026-12-23).
- #921: shoot.py gained `--theme light` (writes `<scene>-light.png` and `-800/-1600.webp`); website/build.py serves the feature shots as `<picture>` with a `prefers-color-scheme: light` source; the hero is now the light Markdown capture (the old light Rust capture is no longer used by the page). Light PNGs are not committed (regenerate with shoot.py).
- #889: the old Cmd+Option+[ and ] could not be typed on such layouts. Windows and Linux chords and the default preset are unchanged. UX change, needs designer review (G1). Cmd+[ and Cmd+] (Indent, Outdent) have the same layout limit and are left as is.
- #410: en-US texts moved verbatim from the #406 draft; limits from Microsoft Learn (description 10,000, what's new 1,500, 20 features of 200, 7 search terms of 30 and 21 words, short description 1,000 with a 270 warning); copyright/name 200 are conservative guesses, not found in the docs. Search-term length differs between Microsoft pages (30 vs 40); the stricter is enforced. The description contains a URL although Microsoft advises against URLs there; left as drafted for the owner to decide. Partner Center not touched; no product code changed (G2-G5 n/a).
- #918: website redesign built to the G1 direction (ui-ux-designer, 2026-12-25). website/build.py and style.css rewritten (no JavaScript, system fonts, ochre only for the T³ mark, the one download button and rank-1 discs); screenshots as WebP 800/1600 (scripts/screenshots/shoot.py makes them); new tests: no request to another site, every loaded file is published by pages.yml, one download button, direct file links checked against the release (release page if a file is missing), bars share units. Page weight: HTML 32.5 KB, CSS 12.6 KB, hero 83 KB light / 90 KB dark (1600 px), first load ≤ 141 KB. Built on #915 (text3.app).
- #898: git reader hardening. `open_file` opens with O_NONBLOCK on Unix before the fstat type check (a FIFO swapped in after the check cannot block); one object database allows at most 40,000 pack index opens (a 4,095-deep ref-delta chain over ~1,000 packs fails with an error instead of taking tens of seconds); `Worker::submit` reports a dead thread and Compare shows a localized status. Tests for each in text3-io and text3-app.
- #893: test-only. The #819 end sweep now covers fractional scale factors
  and a 0.5 pt per frame scroll up. No product change, no UI strings, no
  new crates.
- #913: website, README, App Store notes and the Pages workflow point to https://text3.app/ (D56). Goes live once the owner's DNS records resolve and the Pages custom domain is set; store marketing URLs change with the next submission (#831).
- #378: `packaging/linux/io.github.zanttux.text3.metainfo.xml`, installed to `/usr/share/metainfo` by `scripts/package.py`. Texts reuse the store listing (no new wording); `scripts/test_metainfo.py` checks the id against the desktop entry, all 26 languages, the current release and the .deb layout, and runs `appstreamcli validate` where it is installed (the CI job with the script tests installs it; it passes with AppStream 1.0.2 on Ubuntu 24.04). Screenshots are the macOS ones; Linux screenshots (#900) and the Flathub submission (#782) are not done.
- #396: a test reads the keys `slot()` accepts in themes.rs and compares them with `COLOUR_KEYS`, so a new theme colour key or a second name for one cannot be missing from the wiki key table. No change in which keys a theme can set.
- #391: the Theme picker releases the arrow keys on the frame its list closes; a headless test closes it with Escape and Return and checks that Down leaves Theme.
- #389: only Markdown tabs are remembered as above the split limit, and the Markdown column width is recorded in distraction-free mode whichever pane is focused; one headless regression test for each.
- #388: the Font size unit is the Fluent message `settings-font-size-value` with the number as `$size`, in all 26 locales (machine translations); a headless test checks the value a screen reader gets in every locale.
- #783 (part): the three workloads already exist in scripts/bench/editors.py (#796); the report shows pending rows. Still owed: the measured run on the owner's machine, and a semantic observer for find's first match and match count (unavailable for every editor today, recorded as such).
- #466 (first slice): own read-only Git object reader `text3_io::git` (ADR 0006, D55: loose objects, pack index v2, packs with deltas, refs, linked work trees, SHA-1/SHA-256; no `git` process, no gix), change marks off the UI thread (`text3_app::gitmarks`, 300 ms settle, 2 MiB / 50 000 line limit), line endings and BOM normalised before diffing. Screenshots for G1 (light, dark, both high-contrast themes with bookmark + fold + change on one line) still owed.
- #819: at the end, the preview draws the content's end at the view's bottom on screen (pixel grid) every frame instead of carrying a sub-pixel offset from the frame before; the offset only follows the end's height change. The end test now sweeps 1–25 blocks measured a frame, wheeled in one and three frames, with 0 px tolerance (#818's 1 px allowance removed), and a new test checks a slow trackpad scroll still leaves the end while measuring. egui's rubber band at the end is unchanged.
- #821 (part): after typing 20 characters in 2 MiB of Markdown
  (`outline_memory`, outline closed, release, macOS), resident memory
  grows by 7.4–9.4 MiB in every run; main grew 8.4–19.2 MiB on an idle
  machine and 14–15 MiB with the other cores busy. Per-key worker time
  is 4–11 % lower (docs/performance/typing-memory.md). The syntax worker sends a
  span patch (`SpanPatch`) and leaves out unchanged folds
  (`Highlighted::folds_same`); the text, fold, heading and line-index
  buffers of the replaced analysis are reused (`Highlighter::recycle`) and
  freed after a 2 s pause. The ~10 % goal (+6.6 MiB) is not met: the
  remaining +9 MiB also shows in main's best runs and comes from
  elsewhere; `malloc_zone_pressure_relief` returned nothing. No UI strings, no new crates.
- #379: package.yml matrix gains ubuntu-22.04-arm, windows-11-arm and macos-15-intel; package-macos-signed is a two-arch matrix (artifacts text3-macos-signed-<arch>); publish downloads by pattern. Locally x86_64-apple-darwin cross-builds on the Apple silicon Mac. Not run on hardware.
- #468: G1 finding 1 (re-review 2026-12-24): the "Go to Anything moved" notice is done only while Mod+P prints, so on Linux it is due again whenever GTK 3 is missing and shows at the next switch to Print; a command the build lacks has no shortcut, not even a user's own (`MenuAction::shortcut_if`). Menu item, palette entry and key are tested to come and go together. Linux GTK printing itself landed in #538/#635; the GTK tab holds the three check boxes (finding 2 met). Hand checks on each platform remain.
- #804: `text3_platform::wait_for_input` event mask extended with Magnify, Swipe, Rotate, SmartMagnify and Gesture; the unused bool return dropped. IME composition arrives as key events, already covered. macOS-only test checks the mask (a pure event-type-to-input mapping shared with the shell was not worth a second source of truth).
- #395: `Preset::overrides_for(mac)` gives the macOS preset; a test fails if a macOS preset binds Cmd+H, Cmd+Option+H, Cmd+M, Cmd+Q, Cmd+Tab or Cmd+Space; wiki table updated.
- #652: muda 0.22 ignores `set_accelerator(None)` on macOS. Text³ now marks such items with a private key equivalent through muda and empties every marked NSMenuItem in text3-platform (`clear_marked_menu_keys`); applied at install, `apply_keymap` and `clear_shortcuts`. Regression test in text3-platform reads the key equivalent and mask after clearing.
- #882: identifiers in text3-platform's doc comments are in backticks (clippy `doc_markdown`), also in the Windows- and Linux-only modules; product names such as AppKit are listed in clippy.toml. Comments and clippy.toml only.
- #881: every public `Result` function in text3-tools now documents its error conditions (`# Errors`); doc comments only.
- #880: every public `Result` function in text3-io now documents its error conditions (`# Errors`); doc comments only.
- docs/TEAM.md describes the three unattended jobs as they run now: the
  hourly dev loop (engine and model by difficulty, review verdict gate,
  held drafts), the 15-minute watcher, and the daily 08:00 PM pass (owner
  2026-12-24). `needs-machine` marks work that needs the owner's Mac.
  G1–G10: docs only.
- #875: `scripts/store/screenshots.py mas|msstore --dry-run|--upload` replaces the App Store desktop screenshot sets (26 locale folders, next editable macOS version) and the Microsoft Store listing screenshots (screenshot-only submission; `ms-submit.py` keeps packages and texts). docs/RELEASE.md. Synthetic-API tests only; not yet run against a real account. G1/G3/G7: operator tooling, no product UI; G2/G4: no runtime paths; G5: no new dependency; G6: fixed hosts, no bearer token on asset uploads, keys never printed; G10: written from Apple and Microsoft documentation.
- #874 stays open: typing and Page Down ranks in the Linux VM are unchanged. Next step needs the Linux VM: skip presenting unchanged frames (needs the Expose event) and measure it.
- #589 and #736: README/website (macOS, `shoot.py`), Mac App Store (26 languages, 2880×1800; only en-US and fi are committed) and Microsoft Store en-US (8 scenes, 1920×1080, Windows 11 ARM VM) sets retaken; `shoot-windows.ps1` picks the window by process id and title (PrintWindow returned black for `MainWindowHandle`). Owner uploads the store sets.
- #733, #755: editor comparison re-measured on 2026-12-23 for macOS and the Ubuntu VM (release build of f3ccd54, load rule written first and extended to the VM host in docs/BENCHMARKS.md). macOS: Text³ first in six rows and second in both memory rows; Linux VM: first in start-up, 100 MB open and 100 MB memory, second in 10 MB open, fifth or sixth in small-file memory, typing and Page Down (no GPU, notes in docs/performance/row-notes.json). Windows rows unchanged (owner's PC). Raw files and host-load logs in bench/results/parts/2026-12-23-*; docs/PERFORMANCE.md, scoreboard and website regenerated by the scripts.
- #776: optional sccache for agent worktrees measured (warm second worktree 57 s vs 87-88 s without; no disk saving), docs/TEAM.md. Developer-only.
- #775: weekly hosted-runner comparison split into two jobs per system; `editors-results` patch artifact. Left: opening the PR automatically needs write permissions for the workflow (owner decision); the full 350-minute runs have not been run yet.
- #554 (slice): start-up marks inside eframe's window and OpenGL set-up and
  first frame (`event_loop`, `main_window`, `gl_config`, `gl_context`,
  `gl_surface`, `gl_painter`, `accesskit`, `painted`, `shown`, `swapped`),
  through a small measuring patch in the vendored eframe; installed only
  when measuring. `run-windows.ps1 -Only start` reports them, so the owner's
  PC can split its span without an instrumented build. This makes nothing
  faster. No start-up numbers were taken (G2: no headless benchmark covers
  window creation). #554 stays open: the owner's PC run, then shortening the
  largest step it shows; the under-120 ms goal is unverified. No UI strings,
  no new crates.
- #851: Dependabot's Tree-sitter 0.27.2 → 0.27.3 bump fixed three
  incremental-parse divergences upstream (JavaScript and Tsx comment
  placement, JavaScript `html_comment`), so `Quirk::JsCommentPlacement`
  and `Quirk::JsHtmlComment`, their tolerance and reproductions were
  dropped. Markdown emphasis and PowerShell/Diff node extent still
  reproduce and stay. Release stress test: JavaScript 0 (was 81) and Tsx 0
  trees unlike a fresh parse. JavaScript is still always settled; trusting
  it is a separate change.
- scripts/check.sh now runs the bench checks CI runs: bench script tests
  and the generated docs/PERFORMANCE.md check. Two PRs
  (#860, #861) failed CI after a hand edit of the generated page that the
  local check did not catch. G1–G10: tooling only, no app code.
- #309 (slice): the Linux window icon is decoded from
  packaging/icons/text3-128.png instead of the 256 px file; Windows'
  fallback and the bare macOS binary keep 256 px (G1 designer review:
  high-DPI Alt+Tab and the magnified Dock want 256). Each platform embeds
  only the PNG it decodes. Measured headlessly (G2, Apple M5, image
  0.25.10, counting allocator, 21 decodes): pixels kept 262,144 → 65,536 B,
  decode peak 660 → 277 KiB, decode 344 → 97 µs median, before the first
  frame. No GUI or VM runs. New test: the window icon decodes at its
  platform's size. No UI strings, no new crates. #309 stays open: the
  Windows target (≤ 58 MiB) waits on #327 (owner's PC) and #292.
- #309 (slice): text3-i18n parses the en-US fallback bundle lazily (only on the first message the chosen locale lacks or cannot format); all 26 locales are complete, so it stays unloaded. Measured headlessly: heap after `Localizer::new` fi-FI 1.08 → 0.54 MiB, ja-JP 1.07 → 0.53, en-US unchanged; build 1.19 → 0.54 ms (fi-FI median). Regression tests in text3-i18n and text3-app (Finnish, German and Japanese windows draw, open and type without parsing en-US). Windows (≤ 58 MiB working set) still open: driver-owned, needs #327 on the owner's PC; macOS target met since #673.
- #855: the four Rust files CodeQL extracts with errors are listed with
  causes in docs/TESTING.md. `print_pdf.rs` (ours) is changed and needs the
  next CodeQL run to confirm; three vendored files (eframe, winit) stay, so
  the banner stays. No query or path is excluded.
- #772 finished: `shell.rs` is about 2.8k lines (from 3.2k; 10k at the start). The window's size and place, the floating windows and closing tabs (with copy path and show in the file manager) moved to `shell/window_place.rs`, `floating_windows.rs` and `tab_close.rs`. Pure move with `pub(super)` where the shell calls it: no behaviour change, no test changed, no new public API, crate, setting or string. Code map updated.
- #760 finished: an edit in a line of a paragraph (in a chunk kept with trees) that cannot change the blocks or folds no longer runs the block grammar. The block tree and folds are moved, and only 16 KiB each way of the edit of the inline text is parsed again (8 KiB highlighted, a paragraph up to 32 KiB whole). Edits that may change blocks (a line starting with a marker, `<`, a closing bracket, a possible link definition or table header, line breaks) take the usual update, so Enter in such a paragraph still costs what it did. Checked by a fuzz test against fresh parses (block nodes, folds, settled colours). Headless `bench_typing_in_large_quote`, release, Apple M5, median ms a key, main → now: one paragraph 372 → 13, one line 1409 → 15, in a heading section 238 → 2.5, loose numbered list 129 → 2.5, paragraphs (path not changed) 5.0 → 5.0–5.5 in five runs. First analysis and memory are unchanged. No GUI run. No new crate, setting or string.
- #492: docs only. The macOS causes are fixed by #496 (D44) and #651 (`sendEvent:` → `keyDown:` 3.45 → 0.12 ms); the rest is system routing, the GPU and the display's refresh, and the other present settings tried were slower or cost memory (docs/BENCHMARKS.md, "Key to screen: what is left"). Left: key-to-screen on Windows and Linux with a graphics driver, including swap interval 0 on Windows, needs a GUI run. No benchmarks run for this step.
- #312, third slice: FNV-1a, the longest part of the load, is computed in eight lanes on one thread with the same value (`text3-io/src/fnv.rs`), so fingerprints and recovery snapshots stay valid. Headless on Apple M5, medians of 64 runs per build: open 100 MB 113.5 → 62.7 ms, ready 140.7 → 90.2 ms; 10 MB open 21.1 → 14.1 ms; 1 MB 4.0 → 3.7 ms (docs/BENCHMARKS.md). No new crate, setting, thread or string. Not measured on Windows: #312 stays open until `scripts/bench/run-windows.ps1 -Only open-10mb,open-100mb` is run on the owner's PC.
- #311: target not met. Text³'s own Page Down work is 0.43 ms headless (about 1.3 ms in the window, 12-01 trace) against 19.3 ms key to screen (docs/BENCHMARKS.md); no code change in this step. Owner/PM to decide whether to park the issue.
- #847: added the owner-operated `scripts/store/mas-submit.py` submission helper (Python standard library + system OpenSSL). GET-only dry run checks a matching macOS build and listing readiness; explicit submission sets MANUAL release, attaches the newest valid matching build and creates/reuses review submission/items. Bounded API pagination, redirect refusal, private key files, redacted errors and cautious rerun handling. `docs/APP_STORE.md` documents setup, owner steps and protocol sources; the existing Developer upload key stays unchanged. Written by Codex from Apple API documentation/RFC formats and original synthetic fixtures, no copied implementation. G1/G3/G7: operator tooling only, no product UI; G2/G4: no runtime/data path changes; G5: no new dependencies; G6/G8: security review and focused regression checks; G9: store release preparation; G10: provenance recorded. Checked: 16 regression tests, including disposable P-256 JWT signature verification; `scripts/check.sh` passed (fmt, locale consistency, cargo deny; no Rust changes so clippy skipped). No live API, real credentials, submission, GUI or benchmarks used. Owner-only remaining: provision the separate App Manager key, reconcile the requested marketing version/build, run the real readiness check and authorize submission; publication stays manual.
- #417 (Codex): Microsoft Store updates on `v*` tags use a dedicated
  `signing` job after both MSIX builds. The standard-library API client
  preserves listing metadata, replaces both architectures, commits and
  polls, with automatic publication or an explicit hold. Pending drafts
  and non-increasing package versions are rejected; read-only polling
  supports recovery without deleting submissions. Release and credential
  setup instructions are in docs/RELEASE.md and docs/SECURITY_SECRETS.md.
  G1/G3/G7: no application UI or locale strings changed. G2/G4/G5: no
  editor paths, user documents or dependencies changed; no benchmarks or
  GUI runs requested. G6/G8: Codex review did not run (usage limit); reviewed by the code-reviewer agent (2026-12-22), findings fixed: strict hold value, recovery message.
  G9: release automation only. G10: code and synthetic fixtures written
  for Text³ from Microsoft API specifications; no copied implementations.
  Live upload, certification and GitHub secret provisioning were not run.
- #856: website/build.py (MS_STORE, MAC_STORE constants; Mac App Store shows "coming soon" until MAC_STORE is set), regenerated website/index.html, style.css `.stores`, README note. Store listing texts untouched.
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
force push or deletion. Labels from .github/labels.json; milestones M0–M8.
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
