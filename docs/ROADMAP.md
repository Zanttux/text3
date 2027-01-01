# Milestones
| Milestone | Deliverable | Exit gate |
|---|---|---|
| M0 | License/name clearance, GUI spike, ADRs | Owner approves reserved decisions; Claude selects routine implementation details |
| M1 | Core editing + file IO + minimal GUI | Round-trip and undo tests; keyboard typing |
| M2 | Tabs, sessions, recovery, search | Crash and conflict tests; no silent loss |
| M3 | Syntax, settings, shortcuts, accessibility | Platform smoke and IME tests |
| M4 | Markdown source/split/preview | GFM fixtures, safe offline rendering, Mermaid spike |
| M5 | Smart Views/Actions and diff | Undoable transformations and malformed input tests |
| M6 | Cross-platform packaging, docs, beta | CI matrix, benchmark report, security review |
| M7 | Stable v1 | All P0 gates and human release approval |
| M8 | Logs, history, macros, optional AI/plugins | Separate ADR and threat model per feature |

What the beta (M6) still needs is in [BETA.md](BETA.md). No calendar promises. Each milestone is split into small PR-sized tasks. First vertical slice: open UTF-8 file, edit, undo, save atomically, reopen and verify bytes. Do not build all crates upfront; add boundaries as needed. Track requirement IDs and evidence in STATUS.md.

## Requested by the owner (2026-11-26)
- Done (2026-11-26, #78; default apps #164): shell integration — "Open with Text³" and the Explorer context menu from the Windows installer (optional task, per user, ProgID `Text3.Document`), Finder Open With and default app (Info.plist document types, Launch Services), Linux `.desktop` entry with MIME types. Reversible, no elevation by default.
- Partly done: Mac App Store and Microsoft Store builds, free with an optional support purchase that unlocks nothing (D69, #1262; first planned as paid builds, #79, D31, D40); free downloads and all features stay free. Mac App Store: sandboxed `store` build, listing in 26 languages, CI upload (docs/APP_STORE.md); price 0 €, 0.2.6 set to manual release and not live. Microsoft Store: MSIX for x64 and arm64 built in CI (`scripts/make-msix.py`, docs/RELEASE.md), published (Store ID 9PN9HLX007P7); the price change to 0 € was submitted to certification on 2027-01-01 and is not confirmed live. Left: release on the Mac App Store, the support products on sale in both stores and the W-8BEN treaty update.
- (2026-11-27) Done: new-tab button: a "+" button right after the last tab in the tab strip opens a new untitled tab, as in other editors (#151). Same command as File › New Tab; localized tooltip and accessible name; reachable in the tab-strip focus order.
- (2026-11-27) Gaps from the competitor feature map (PRODUCT.md, Notepad++, Sublime Text, Windows Notepad), by priority:
  - Done (2026-11-27): hot exit — quit without prompts, unsaved and untitled tabs come back on next launch (completes E06; opt-out in Settings › General). Instances sharing the recovery folder leave each other's live snapshots alone (owner files).
  - Done (2026-11-30): start-up and memory measured on macOS (scripts/measure-startup.py), Linux and Windows (scripts/bench/editors.py against eight other editors, #290; workloads incl. typing p95 in PERFORMANCE.md). Warm start p95 150 ms (budget 250) and 100 MB open 0.6 s (budget 2 s) met. Idle memory budget judged on the app's own memory (D34): macOS private footprint 59 MiB. Known: macOS cold-ish p95 1.05 s is the OS's first-launch check of a new binary; a true cold start (after reboot) is unmeasured.
  - Done (2026-11-27): Goto Anything — Cmd/Ctrl+T where Cmd/Ctrl+P prints (macOS since #535, Windows since #536; Ctrl+P on Linux until it prints) fuzzy quick open of open tabs, recent files and the project folder (Find in Folder folder, else the active file's folder; background listing, 50k files, what Git ignores is left out since #1137), with `file:line`, `:line`, `@symbol/heading` (Tree-sitter, 15 languages + Markdown) and `#text` jumps; Cmd/Ctrl+Enter opens in the other pane. Not yet: preview on highlight, `file@symbol`.
  - Done (2026-11-27): status-bar character and word count for the document and the selection (grapheme characters, UAX #29 words, summary popover with lines and bytes; counted in the background, files over 8 MB on demand; Settings › View to hide).
  - Done (2026-11-29): folder sidebar — View › Folder Sidebar (Cmd/Ctrl+Shift+B), File › Open Folder…; the project folder's tree, hidden by default, listed lazily, keyboard and screen-reader ready.
  - Done (2026-12-25): folder sidebar file operations (#928) — New File, New Folder, Rename (also to move, by a path from the project folder), Move to Trash on the row menu, F2 and Delete, and Rename File in the palette; never replaces, never deletes for good (system Trash or Recycle Bin, freedesktop trash on Linux), open tabs and local history follow a rename. Not yet: drag and drop, copy and duplicate, multi-select.
  - Done (2026-11-29): Column Editor — Edit › Multiple Cursors › Insert Text or Numbers… puts text or a number sequence (step, leading zeros, hex, binary; ' for literal text) at every cursor, with a live preview.
  - Done (2026-11-30): spell check for prose with the system's engines — macOS spell checker, Windows Spell Checking API and Linux Hunspell dictionaries; off for code.
  - Done (2026-11-29): line bookmarks (toggle, next/previous, list, clear; follow edits; kept in the session).
  - Done (2026-11-29): minimap (View › Minimap: the document's shape in syntax colours, click or drag to move; off by default).
  - Done (2026-11-29): distraction-free mode (View › Distraction-Free Mode: full screen, chrome hidden, centred column; Esc leaves last).
  - Done (2026-11-30): more highlighted languages, 22 → 39 (Notepad++ ships about 90): Tree-sitter for Batch, CMake, Diff, INI and Makefile; a small lexer for SQL, Kotlin, Swift, Dart, Scala, Haskell, Elixir, Perl, Objective-C and Dockerfile, whose grammars would add 3–13 MB each (R, Zig and PowerShell moved from Tree-sitter to the lexer later, #975: no symbols for them any more).
  - Done (2026-11-29): Markdown formatting commands (Edit › Markdown: bold, italic, inline code, link, heading, lists, quote) in source view.
  - Extensions (E16): ADR 0007 accepted 2026-12-25 (D58); engine spike started ahead of M8. Optional local/BYOK writing tools stay M8.
- (2026-12-03) Gaps from the top-5 competitor map (PRODUCT.md, adds VS Code and TextEdit; #357), by priority:
  - Done (2026-12-25): extensions ADR and threat model accepted (#464, docs/adr/0007-extensions.md, D58); follow-ups #941–#945.
  - Done (2026-12-04): word and keyword completion (#465; PRs #476, #500, #517).
  - Done (2026-12-24): Git change marks, Next/Previous Change and Compare with Committed Version (#466, #896; D55).
  - Done (2026-12-03): user-defined syntax highlighting from `.language` files (#467; PR #480); Tools › Choose Syntax Language… (2026-12-04, #499).
  - Done (2026-12-25): print (#468): ADR 0005 and D46 (#534), macOS print panel (#540), Windows print dialog (#536, PR #607), PDF export on macOS and Windows (#537), Linux GTK printing (#538). The owner verified printing on macOS and Windows on 2026-12-25; Linux printing is not yet verified on a real desktop.
- Done (2026-12-04 onward): toolbar (#548), status bar visual refresh with Sublime Text as reference (#549), optional arrows at the left of the tab strip (#550); each had a G1 design first.
- Done: macro recording and playback (Tools › Macros; saved macros, run many times). E15's search across directories is Find in Folder.
- (2026-12-25) Gaps from the competitor research (PRODUCT.md "Competitor research 2026-12-25"), by priority:
  - Extensions: ADR accepted (#464, D58); engine spike #941, data packages #942, install #943, WASM commands #944, settings #945. Language servers later as a separate opt-in host feature.
  - Done (2026-12-27): folder sidebar file operations (#928, #953).
  - Done (2026-12-26): Stage Change and Discard Change at the caret (#929, #950; docs/wiki/Change-marks.md).
  - Done (2026-12-28): optional Vim key mode, off by default (#930; #958, #959, #960).
  - Done (2026-12-25): Smart Actions Base64, URL, UUID and timestamp (#926, PR #940). Open: reusable pipelines (#927).
- (2026-12-30) Gaps from the feature survey (PRODUCT.md "Feature survey 2026-12-30"), in build order: #1131 terminal, #1133 and #1134 lines and case, #1130 invisible characters, #1136 column guide, #1135 selected word, #1132 closing brackets; then #1137 `.gitignore`, #1138 automatic save, #1139 settings export.

## Cross-cutting gates
M0: name clearance/competition review, brand approval, i18n spike, repository governance approval. M1 onward: localized UI keys and regression tests on every slice. M6: launch locale review, GitHub ruleset verification, security and release dry run. M7: owner-approved name, license, actual funding accounts and verified release artifacts.
