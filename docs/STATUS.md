# Status

Updated 2026-12-13. Version 0.2.4 (pre-alpha; tagged v0.2.4). `nightly`
pre-release published automatically from main (D23); its macOS build is
signed and notarized, Windows and Linux builds are not signed.
M0 complete except trademark search. M1 and M2 done. M3–M5 features
built, exit gates not all met (IME, screen readers, Linux runtime). Now
in M6 (packaging, docs, beta): store releases, printing, Windows
verification and the public launch.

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

## Issue #731 — macOS Assets.car 0.7 MB smaller (2026-12-12)

- `actool` stores the flattened 1024 px icon twice (512 pt @2x and 1024 pt @1x,
  715 KB each). `scripts/car_dedupe.py` (called by `scripts/make-icons.py`
  after actool) rewrites the compiled catalog without the @1x twin: the
  RENDITIONS entry, its key copy, the icon size list and the header count
  change, nothing else. `Assets.car` 1,746,152 -> 1,031,080 bytes; the layered
  icon, appearances and all other sizes are untouched (`assetutil --info`
  diff shows only the removed rendition and the size list; CoreUI renders
  64/256/1024 px identical to the old catalog). Pending: a Dock, Finder and Get
  Info check on macOS 26 (outside the owner's GUI hours). No budget change.

## Issue #783 — extended editor comparison (2026-12-09)

- Added deterministic 5 MiB single-line JSON open/type-at-end/Page Up-from-end,
  find input in the 100 MB log, and 60 s idle CPU accounting after opening
  10 MiB. macOS reports interrupt wakeups; Linux/Windows explicitly cannot.
  Find first-match/count-completion metrics remain unavailable: the separately
  named CPU-quiet proxy does not establish semantic search results. Endpoint
  CPU accounting excludes transient children; docs/BENCHMARKS.md records limits.
- G2: harness-only change, no product startup/rendering path or published
  measurement changed. G6: original scratch fixtures, strict process counters,
  foreground guards before input and during idle; no dependencies (G5).
  G1/G3/G7: no application UI or locale change; report additions follow the
  existing table style and only appear for new results. G9: everyday large-file
  comparison. G10: code and JSON generator authored by Codex for Text³ from
  this issue and our existing harness; no external implementation or assets.
- G8: resumed-worktree review found and fixed loss of unavailable reasons
  when every run fails; regression coverage added. The standalone report now
  groups find and idle once rather than repeating section headings. This is a
  partial implementation of #783: first-match and count-completion observation
  still need a shared semantic method; the issue remains open. No GUI/editor
  comparison, Linux/Windows desktop validation or new measured results.
  Validation: 77 headless benchmark tests passed (including the Swift
  helper compile/synthetic-image self-test), both targeted and default dry
  plans passed, and `report.py --check` confirmed unchanged historical reports.
  `PATH=$HOME/.cargo/bin:$PATH scripts/check.sh --full` passed with Cargo
  advisory-cache access. The sandboxed locked workspace suite failed three
  macOS system-service tests; `cargo test --workspace --locked` then passed
  with system-service access. Local commit requested; no push.


## Website redesign — owner 2026-12-10 (completed 2026-12-11)

- Regenerated the English page through the existing strings table and release
  resolver. Hero, complete measured comparison, original inline feature icons,
  screenshots and factual information retain the badge and PRIVACY link.
  The owner's green-only website accents supersede the older ochre button/rank
  guidance for this redesign; the existing brand asset stays byte-identical.
  Its white panel is intentional in dark mode. Hero platform links use the
  owner's requested `releases/latest`; detailed downloads retain the resolved
  versioned release because GitHub's latest endpoint excludes prereleases.
- G1: designer reviewed before implementation and inspected the final desktop,
  mobile and dark first viewports. No blocking findings; mobile navigation
  wraps. G8: a fresh read-only reviewer found no actionable code issues.
  Codex agents authored the layout, CSS, SVG geometry and copy from Text³'s
  existing content; no external design/code/assets/fonts/dependencies (G5/G10).
- G2 transfer measurement: headless Chrome, local uncompressed HTTP server,
  cache disabled, all four screenshots loaded, unique response transfers
  including headers, favicon, manifest, lockup and external ProductsBoost badge:
  **1,909,801 → 1,913,255 bytes** total; excluding screenshots,
  **46,165 → 49,619 bytes (+3,454 bytes)**, below the +30 KB budget.
  HTML + CSS bodies: **32,542 → 36,037 bytes (+3,495)**; the 41-byte
  difference in transfer deltas is the unchanged external badge response.
  These are local transfer measurements, not production compression timings.
- G3/G7: exact browser viewports 1440/390 px light and 360 px dark fit without
  page overflow. JavaScript disabled: all content, images and links render.
  Keyboard skip reaches downloads, visible focus throughout, and the complete
  download table scrolls with arrow keys. At 360 px, 200% CSS zoom and longer
  navigation/feature text also reflow without page overflow. Forced-colors
  emulation uses system colors. Text contrast: buttons 5.05:1; muted text
  6.84:1 light / 8.17:1 dark; main text higher. Artwork remains decorative.
  Native screen-reader testing and other browser engines were not run.
- Evidence: `target/web-shots/desktop-1440.png`, `mobile-390.png`,
  `after-360-dark-viewport.png`, full-page before/after captures and JSON
  network/layout reports. Requested headless Chrome CLI captures were run;
  its narrow-window capture clipped the effective viewport, so final images
  use Chrome DevTools' explicit viewport dimensions. Screenshots are local
  ignored artifacts, not bundled website assets.
- Checks: 15 website generator tests and `git diff --check` pass.
  `PATH=$HOME/.cargo/bin:$PATH scripts/check.sh --quick` passes fragments,
  fmt, locale/i18n tests and cargo-deny (rerun with advisory-cache access after
  sandbox denied its lock). Clippy is explicitly skipped by --quick; full
  workspace tests and cross-platform CI were not run for this static website.
  Local commit only; no push or publication. Pre-existing untracked agent-work
  notes were left untouched.

## Issue #780 — toolbar appearance (2026-12-09)

- Owner's G1 design applied: reuse the toolbar context menu and Settings ›
  Toolbar, radio choices for labels and size, a built-in icon picker and reset
  for the selected action. No new chrome, dependency, image files or data path.
  Defaults omit new settings entries and retain the compact drawing geometry.
- G3: headless rendering and AccessKit/keyboard tests cover the modes, size,
  persistence, picker and reset. Menu dismissal restores Settings focus;
  Escape closes the menu alone. Picker choices scroll into view on focus.
- G2: appearance UI is constructed only when requested; hidden toolbar still
  returns before resolving commands. No icon catalogue or extra first-frame
  task is created. Release A/B timing against main has not been run.
- G7/G10: all 26 locales supplied; drawings reuse Text³'s own icons.rs.
  This session found the initial #780 implementation already uncommitted,
  reviewed it and authored the follow-up fixes/tests directly as Codex.
  No external source code, assets or translation text were consulted.
  The added argument-count exception on Bar::show keeps its borrowed inputs
  explicit, matching row(), without another lifetime-bearing view model.
- Checks: `scripts/check.sh --full` passed (fragments, fmt, workspace clippy
  with warnings denied, locale consistency, cargo-deny); `cargo test -p
  text3-app --locked` passed (324 library + 514 shell unit tests, 28 ignored
  measurement/picture tests, integration checks; disk-full fixture not set).
  A further drawing-override regression passes in the workspace run.
  G8: a fresh read-only reviewer inspected the diff and reported no actionable
  findings; this session’s implementation edits were made by the primary agent.
  `cargo test --workspace --locked` also passed, including 515 shell unit
  tests after the final regression was added. The first sandboxed workspace
  run failed three unchanged macOS bookmark/default-app tests; the rerun
  with access to system services passed them. The first check-script run
  also required write access to Cargo’s advisory cache for cargo-deny.
  No GUI session, cross-platform CI or native screen-reader pass run;
  owner requested a local commit only, with no push.

## Issue #779 — toolbar icon coverage (2026-12-08)

- Review follow-up: merged `origin/main`, including D52/CLEAN_ROOM, then
  Codex redrew Move Tab Left/Right as horizontal shafted arrows; previous/
  next remain shaftless chevrons. G1 designer agent reviewed before editing;
  its high-contrast spacing concern was addressed with a 2.5 px gap between
  tab-edge and arrow-tip centerlines. Geometry is original work from this
  issue and existing Text³ paths (G10). Same segment/point counts, renderer,
  colours and labels; no dependency or data-path changes.
- Follow-up checks: `cargo fmt`, `cargo clippy -p text3-app --all-targets --
  -D warnings`, `cargo test --locked -p text3-app toolbar` (25 passed,
  3 explicitly ignored picture/measurement tests), and the four
  `icons::tests` passed. Separately ran `toolbar_779_picture` successfully
  and inspected `/tmp/text3-779-review.png` in all four themes. macOS spell
  service emitted sandbox warnings during toolbar tests; no test failed.
  Full workspace tests, performance measurements and cross-platform GUI/CI
  were not run for this four-line geometry correction; no push requested.
- Codex authored the code and geometry directly for this issue; no external
  code, icon library, artwork, new dependency or user-visible string.
- Audit: the Add Command palette and toolbar resolve `MenuAction::ALL`,
  filtered by `available()`. Of 137 actions, 31 had icons and 106 fell
  back to their labels. The complete missing-action inventory follows.
- G1 design review performed by Codex before implementation, per the owner's
  request to write everything directly: retain the 16 px stroke grid and
  existing theme colours, 1.5/2 px strokes, target sizes, tooltip shortcuts
  and translated AccessKit names. Related actions share a silhouette with
  distinct operation marks; standalone formatting actions use distinct paths.
  No new controls or settings. G3/G7: headless translated-name and compact
  target checks cover en-US, fi-FI, de-DE and ja-JP. G4/G6: no data or
  execution changes. G5/G9: no dependencies or feature expansion.
- G2: static path data only; default toolbar drawing and hidden startup path
  unchanged. Main-versus-branch startup/performance measurements not run.
  G8: local checks and screenshot results recorded below when complete;
  cross-platform CI, real screen readers and independent review not run.

Previously missing icons (Rust action names):

SaveAs, Quit, SelectAll, DuplicateLine, DeleteLine, MoveLineUp, MoveLineDown, CloseTab, ReopenTab, NextTab, PrevTab, MoveTabLeft, MoveTabRight, FindNext, FindPrev, ZoomReset, JsonValidate, JsonFormat, JsonMinify, SortLines, SortLinesDesc, UniqueLines, TrimTrailing, UpperCase, LowerCase, ToLf, ToCrLf, OpenFolder, RevealInSidebar, LogFollow, CompareIgnoreWhitespace, IndentDefault, IndentSpaces, IndentTabs, IndentWidth2, IndentWidth4, IndentWidth8, IndentToSpaces, IndentToTabs, IndentSettings, ChooseLanguage, StructuredView, ReopenWithEncoding, SaveWithEncoding, Fold, Unfold, UnfoldAll, CheckUpdates, LocalHistory, ClearHistory, OpenLog, PinTab, UnpinTab, OpenLanguagesFolder, AddCursorAbove, AddCursorBelow, CheckSpelling, NextSpellingError, PrevSpellingError, DistractionFree, GoToLine, GoToHeading, NextBookmark, PrevBookmark, GoToBookmark, ClearBookmarks, SelectNextOccurrence, SkipOccurrence, InsertAtCursors, PlayMacro, PlayMacroTimes, SaveMacro, PlaySavedMacro, DeleteSavedMacro, CompareSaved, CompareClipboard, CompareFile, ClosePane, FocusNextPane, FocusPrevPane, FocusNextRegion, FocusPrevRegion, About, XmlValidate, XmlFormat, YamlValidate, OpenRecent, Revert, CompleteWord, MdBold, MdItalic, MdCode, MdLink, MdHeading, MdBullet, MdNumbered, MdTask, MdQuote, IndentLines, OutdentLines, CloseOthers, CloseAll, CopyPath, Reveal, Toolbar, ExportPdf

## Summary for the owner

### State on 2026-12-08 (token-saving mode, D50)
- Work runs in token-saving mode until Friday 2026-12-11: code changes
  are built with Codex on the owner's Mac, Claude only briefs, reviews
  results and merges (owner 2026-12-08). From Friday the D50 rules apply.
- New rules merged (#770): token budget (D50), own work only / clean
  room, quality gate G10 and docs/CLEAN_ROOM.md, working rules in
  docs/TEAM.md (D52, #778). Open-source libraries Text³ needs, egui
  included, stay allowed as dependencies.
- serde_json 1.0.157 for RUSTSEC-2026-0649 and -0650 (#784): cargo-deny
  passes again on every PR.
- Open, waiting for a Codex review: toolbar icons for every placeable
  action (#785, #779), Sigstore build attestations for every download
  (#786, #781; workflow permissions approved by the owner).
- Windows installer icon (#313): the CI-built setup .exe carries the
  correct icon group, matching packaging/icons/text3.ico byte for byte;
  the missing icon has to be reproduced on Windows 11 (branch
  fix/313-installer-icon holds a resource checker, not merged).
- Next: toolbar customisation (#780) after #785, comparison workloads
  long line, find in 100 MB and idle CPU (#783), Flathub package (#782),
  then the reviewed queue 753, 719, 724, 715, 728, 767, 763 and the
  unfinished #769, #765, #768, #761, #747, #752.
- Windows editor comparison 2026-12-07 (owner's PC, complete): Text³
  first in opening 10 MB and 100 MB files and in 100 MB memory, second
  in start and typing, third in small-file memory, fourth in Page Down;
  to be published in the table with the reasons.
- 0.2.4 published (2026-12-03): installers and portable builds for
  Windows, macOS (signed and notarized) and Linux; nightly builds follow
  every change; website https://zanttux.github.io/text3/, user wiki
  https://github.com/Zanttux/text3/wiki.
- 302 pull requests merged, each with CI on Linux, Windows and macOS;
  independent code review on every PR since 2026-11-28 (G8). Main CI
  2026-12-04: 1044 automated tests pass on macOS, 1042 on Linux, 1032
  on Windows.
- Merged since 0.2.4 (61 PRs), user-visible: user-defined syntax
  languages from `.language` files (#480, keywords in completion #500);
  word and keyword completion (#476, typed case #517); Tools › Choose
  Syntax Language… (#499); jumps land at once without scroll animation
  (#521); Markdown preview lays out only what is in view, jumps and the
  first parse without full layouts, edits parsed off the UI thread, the
  end stays at the end through resizes (#434, #518, #452, #545); faster Page Down frame (#491); spell check reads only the
  drawn parts of very long lines (#498, #542); macOS shows the frame of
  an input instead of replacing it (#496, D44); window size, place and
  maximized state remembered (#432); one keyboard focus ring (#444);
  smaller downloads (LZMA dmg, xz Linux packages, #488). CI stability:
  uncounted warm-up runs (#475), two flaky tests fixed (#507).
- In progress: printing (#468): ADR 0005 and D46 (#534), macOS print
  panel (#540), Windows print dialog (#536, no PR yet); idle memory, D45 (#530).
- Owner-tested on Windows 11 (AMD Radeon 660M) with 0.2.3/0.2.4: title
  bar buttons in every theme (#341), Local History, Markdown split view,
  minimap drag (#402), installer icon in Explorer (#405).
- Mac App Store: 0.2.4 with the store bundle id fix (#400) uploaded;
  waiting for Apple.
- Microsoft Store (#79): Text³ reserved (Store ID 9PN9HLX007P7);
  submission 1 (0.2.4 x64 and ARM64, 26 listing languages, 4.99 €, D40)
  sent to certification 2026-12-04 with a publish hold. Later updates by
  API (#417).
- Windows signing: SignPath Foundation declined (2026-12-03: project too
  new, too little visibility); reapply after the launch (#174, #366).
  Once listed, Microsoft Store builds are signed by Microsoft.
- New owner requests (2026-12-04), each waiting for a G1 design: toolbar
  (#548), status bar refresh (#549), tab strip arrows (#550).
- Not verified by a person yet: Linux at runtime, screen readers, IME.
- Waiting on the owner: Publish now in Partner Center once certification
  passes; W-8BEN tax treaty update; launch posts (#366).

## Done
- #771 (2026-12-08): quiet local CI checks and opt-in pre-push hook, written
  directly by Codex from the issue and repository CI (G10). No product/UI,
  dependency or measured-path changes (G1–G7/G9 not applicable). G8: shell
  syntax and diff checks passed; 86 script tests passed, then all 8 local-check
  regressions passed after adding staged/unstaged and docs-only coverage.
  `scripts/check.sh --full` ran once: fragments, fmt, workspace clippy and
  locale tests passed; cargo-deny failed on the sandbox's read-only advisory
  lock, then `cargo deny --locked check` passed with cache access (existing
  yanked-crate warnings). `cargo test --workspace --locked` stopped at three
  macOS platform failures with sandbox access errors: file/folder bookmark
  round-trips and default-editor lookup; the full suite is not green here.
  No Rust code or tests changed.
  CI workflow unchanged; cross-platform CI and independent review remain
  for the PR. Install: `git config core.hooksPath scripts/hooks`.
- #722 (2026-12-06): recent files in the app icon's menu, in three PRs
  (#723 macOS, #727 Windows, then Linux). Open Recent stays the single
  source; each file the user opens or saves (and `text3 FILE`) is also
  handed to the system from the frame after it, never on the first
  frame. macOS: `NSDocumentController noteNewRecentDocumentURL:` (Dock
  menu; a choice arrives as the existing `odoc` event). Windows:
  `SHAddToRecentDocs` on a helper thread (Jump List Recent where Text³
  is registered for the type: installer "Open with", Default apps,
  MSIX file types). Linux: `recently-used.xbel` written directly, no
  GTK, honouring GNOME's File History and GTK's `settings.ini`. Nothing
  in portable mode, benchmarks or with `TEXT3_CONFIG_DIR`. Not yet seen
  by hand: the Dock menu, the Jump List, the MSIX and Mac App Store
  builds.
- #402 (2026-12-03): minimap drag jitter, three causes. (1) The drag
  sent egui a scroll delta measured against this frame's offset, but
  egui applies a delta through its animation target a frame late, so
  deltas added up, overshot to the end and swung back and forth while
  the pointer was held still (all documents); the drag now sets an
  absolute offset. (2) The strip's top came from the content origin,
  which egui rounds to pixels, so it moved by part of a pixel with the
  offset and the drag (about 6 scroll points per strip point) turned
  that into a new offset each frame; the strip now takes its top from
  the scroll area's clip. (3) In documents longer than the strip the
  pointer was mapped through the strip's current window, which moves
  with the view; the mapping now depends on the pointer only and uses
  the real scroll range (text plus 4 end rows). Tests:
  `minimap_hold_still_keeps_the_view_still` (press and hold in a 100-
  and a 3000-line document at 1.0, 1.25 and 1.5 scale; failed before
  with the view swinging 955–1537) and
  `minimap_drag_is_stable_while_the_strip_scrolls` (fixed point,
  monotonic).
- #400 (2026-12-03): Mac App Store upload of 0.2.3 rejected (ITMS-90334); fixed for the next tag (#400).
- #371 (2026-12-02): macOS CI find-50mb find_ms failed four jobs at
  651–1167 ms (budget 450) with no code change. In 105 macOS workloads
  jobs of 2026-12-01/02 (315 runs) find_ms is bimodal: 294 runs median
  153 ms (p95 295), 21 runs at 1077–1250 ms, i.e. a fixed ~1 s stall,
  only on the 3-vCPU "Apple M1 (Virtual)" runners (0 of 15 runs on the
  5-vCPU M2 Pro ones) and on both runner images (20261123.0526.1 and
  20261130.0538.1). find_regex_ms stalled once in 315 runs. Plain and
  regex search use the same regex engine (the plain query is escaped),
  so no CPU-feature path; stalls hit runs 1–3 alike, so no first-run or
  page-cache effect. The plain find was the only timed search that
  started in the frame that opened the bar. The driver now opens the bar,
  waits five frames (`find_bar_ms`), then times both searches, and
  records frames and the longest frame per search. Apple M5, 10 runs:
  find_ms median 29.6 → 33.2 ms (p95 43.0 → 38.6), find_regex_ms 30.9 →
  28.3 ms, find_bar_ms 69.3 ms. New find_bar_ms limits, about 3x the
  medians: 210 ms shared (M5), Linux 380 (ubuntu 125.8), macOS 720 (M1
  runners 232-242), Windows 2650 (WARP, 856-877); find_ms and
  find_regex_ms limits unchanged.
- #358 wiki content (2026-12-02): 15 pages plus `_Sidebar.md` and
  `_Footer.md` in `docs/wiki`, wiki-style links. Settings placement
  follows #385 (Font and Font size under Appearance). Checks:
  `menu::wiki_check` compares the shortcut tables with the default and
  Notepad++ keymaps on the platform the tests run on (Windows and Linux
  column, or macOS column; CI covers all three) and requires every
  command with a shortcut to be listed; bold `Menu › Item` and
  `Settings › Section › Setting` paths must exist (menu tree, settings
  sections, `settings-*` labels that shell.rs uses); `[[links]]` must
  resolve and every page be in the sidebar; no previous name (D32).
  `themes::slot` replaces the parser's match (same behaviour), and the
  test-only `COLOUR_KEYS` lists its keys; tests load `docs/wiki/examples/harbour-night.theme`
  with the real parser and the themes folder, check the contrast rules
  the page recommends, that the page shows the file unchanged, that its
  key table equals `COLOUR_KEYS`, and that every `ini` snippet parses.
  Not checked: which section a setting sits in (moves between sections
  pass as long as the label exists), and prose outside bold paths and
  the shortcut tables. `.github/workflows/wiki.yml` publishes them to
  text3.wiki.git after each merge that changes docs/wiki (#399).
- #367 Local History keeps the opened version (2026-12-02):
  `text3_io::save_replacing` returns `Written { before, after }`, the
  bytes the save replaced (already read for the conflict check) and
  wrote, so the save path does no extra I/O and history no longer
  re-reads the file. `Editor` keeps them only up to
  `history::MAX_FILE_BYTES` and hands them over once
  (`take_saved_bytes`). `record_history` starts a background thread that
  first joins the previous one, so versions land in save order;
  `HistoryStore::record_save(before, after)` skips each side when it
  equals the version stored just before it or is too large, so the first
  save adds two entries and later saves one. Writes are serialized per
  store (shared mutex), named after the newest stored version, and never
  replace a version file (`text3_io::write_new`: hard link of a synced
  temporary file, retrying the next millisecond). Retention and purge
  unchanged. `main.rs` now prints a stderr warning when the History
  folder cannot be opened. Store path on Windows:
  `%LOCALAPPDATA%\text3\History` (next to `Recovery`). Tests: store
  (original + saved, no duplicates, second save one entry, retention,
  size limit on each side, concurrent records, no clobber), editor
  hand-over and size limit, shell save/overwrite/Save As then history
  list.
- #362 Settings › Appearance redesign (2026-12-02): a 2-column grid
  (Theme, Match system detail, Open Themes Folder with wrapped file
  errors, Font, Font size, preview). `font_picker` is generalised into
  `grouped_picker` (rows of value, label, group and an optional swatch,
  separators between groups, an optional filter field, Up/Down/Return/
  Escape, and an accessible name), and the 16 theme radios become one
  Theme picker (`theme_rows`, `theme_swatch` with a 1 px control edge).
  `font_preview` draws the sample in the theme's syntax colours and is
  cut at the frame's width. The Theme, Font and Font size controls are
  named. While the list is open, Return and Space are taken before the
  drop-down's button sees them as a click (which closed the list
  unchanged), and Escape keeps the focus on the drop-down.
  `detail_text_at` wraps at the column's width, at most 440 px (el-GR
  Appearance had widened Settings to 818 px). The section list is
  measured in the button text style. Docs: FONTS.md, BENCHMARKS.md, THEMES.md. No new setting
  (no line spacing) and no new strings. Tests: names, focus order, Match
  system description, Tab to Theme then Space, Down, Down, Return
  chooses Dark (browsing alone changes nothing, Escape keeps the focus),
  theme groups, 40 pt preview does not widen the page, el-GR Appearance
  as wide as Shortcuts at the narrowest page. Not fixed here: in el-GR
  General and Editor still widen Settings through long check boxes and
  the unwrapped language note.
  G1 review on the issue.
- #361, #363 Settings list and shortcut table (2026-12-02): the section
  list's items are laid out left to right with the text 8 px in and
  vertically centred, its width measured from the widest translated name
  (140–200 px, wrapping beyond); the page's minimum width is 440 px. The
  shortcut table measures one set of columns per frame across all groups
  (`shortcut_columns`: widest shortcut ≥ 64 px, Change + Reset always
  reserved, the name takes the rest ≥ 120 px), names and the recording
  prompt wrap inside their columns, the buttons are 24 px tall, and the
  page scrolls sideways only below the minimum. Tests: tab text inset and
  centring in en-US, el-GR, fi-FI and ja-JP; keys column x shared by
  every row, names never reach the keys, the prompt does not move the
  column, in en-US, fi-FI, el-GR and uk-UA. G1 review on the issues.
- #364 Markdown split by default (2026-12-02): `md_mode` in shell.rs gives an untouched Markdown tab `MdMode::Split`, and `Source` above `DEFAULT_SPLIT_MAX_BYTES` (64 KiB then; 256 KiB since #436, D47, below `preview::MAX_PREVIEW_BYTES`, so no "too large" pane on open) or when the pane's two columns and the gap between them do not fit 2 × 320 pt (`MIN_MD_COLUMN`, split again once wider). A tab that goes past the limit is remembered in `md_auto_source` and stays the source when it shrinks back, so the preview does not turn off and on while editing at the limit; picking a mode or closing the tab clears it. A mode picked from the menu is kept per tab and wins over both. The View › Markdown check mark uses the width the focused pane was last drawn at (`md_pane_width`), falling back to the window's. The cap is there because the preview lays out every block each frame: a headless run on a loaded M5 took about 4 ms per frame at 64 KiB, 30 ms at 256 KiB and 110 to 180 ms at 1 MiB, and the first try (cap at 2 MiB) put a 1 MiB Markdown file at 558 ms to the first frame against 218 ms on main. A tab's first preview waits one frame, so the opening frame has no parse or layout; the first-frame numbers below therefore exclude the preview, which appears on frame 2. `scripts/measure-startup.py` against main, M5, 20 warm runs, medians: 16 KiB Markdown launch to first frame 145.7 → 144.4 ms, 1 MiB Markdown 146.3 → 149.0 ms (opens as source), 4 KB Rust 130.4 → 130.4 ms, empty window 124.9 → 122.8 ms; idle resident size for the 16 KiB Markdown file 118.4 → 124.8 MiB (+6.4 MiB, the preview's laid-out text, the same as choosing the split on main), accepted as the cost of showing the preview. Markdown modes are not saved in the session today, so a restored Markdown tab opens with the default. No setting and no new strings. `scripts/measure-startup.py` gains `md-warm` (16 KiB) and `md1mb-warm` (1 MiB) Markdown runs. Follow-up: lay out only the visible part of the preview, then raise the cap. Tests: `markdown_opens_with_source_and_preview_side_by_side`, `large_markdown_opens_as_source`, `narrow_pane_shows_markdown_source_until_wide_enough`, `markdown_mode_the_user_picked_is_kept`, `markdown_opens_split_unless_picked_or_too_large`, `markdown_past_the_split_limit_stays_source`, `markdown_check_mark_follows_a_narrow_pane`, `save_as_to_and_from_markdown`, `first_preview_of_a_tab_waits_one_frame`.
- #313 Windows installer icon check (2026-12-02): text3.iss already set
  SetupIconFile and UninstallDisplayIcon; the missing icon came from the
  PNG-compressed small sizes, fixed by #320. New
  `scripts/check-windows-icon.py` (stdlib only) checks that text3.iss
  sets both, that the .ico named by SetupIconFile and text3.rc exists,
  and that it holds 16/32/48/256 px with sizes below 256 as bitmaps; given
  built files it reads the PE icon resources of the setup .exe and of
  text3.exe in the portable zip. Runs in CI (sources) and in the Package
  workflow's Windows job (built files). Verified on CI artifacts: the
  build of run 46853898100 (after #320) passes; the build of run
  46551624002 (before #320) fails with "PNG-compressed" for 16-128 px in
  both the installer and text3.exe. Not checked by eye on Windows:
  shortcuts and Apps & features use text3.exe's icon, which the check
  covers. No UI change, so no G1 review.
- #316 Open Windows Settings (2026-12-02): the opener (System32
  `rundll32.exe url.dll,FileProtocolHandler`, from #315) and its
  arguments are now named in `defaults::WINDOWS_SETTINGS_OPENER` and
  `defaults::windows_settings_args`, with a unit test that keeps
  explorer.exe out and the arguments free of anything Rust would quote
  (rundll32 passes such quotes on to the handler).
- #341 caption repaint after first present (2026-12-02, PR #359), not
  yet confirmed on the owner's PC. Owner's report (nightly cc13324, x64
  PC, AMD `atio6axx.dll`, glow, 125 %): at install the caption was dark
  (#0a0a0a) with DWM dark attribute 1 but the close button row light
  (#f1f4f4), a stale non-client paint; a focus flip fixed it.
  `text3_platform::repaint_caption(hwnd, now)` runs from `keep_title_bar`
  on the first frame after the first present on which the window is
  shown (`WS_VISIBLE`, not minimized; `IsWindowVisible` also asks the
  desktop, false in a session without one), and again at least 200 ms
  later (a frame is requested for then); never again for the window.
  Each repaint has the default window procedure draw the frame inactive
  and then as it is (`DefWindowProcW(WM_NCACTIVATE)`, not `SendMessageW`:
  through winit's procedure that would emit `Focused(false/true)` and
  clear egui's keys and modifiers), then `RedrawWindow` on the
  non-client region only (`RDW_FRAME | RDW_INVALIDATE | RDW_UPDATENOW |
  RDW_NOCHILDREN`, window less client rectangle). Winit's procedure gets
  no activation or focus message. Each repaint writes a report entry
  ("shown, caption repainted", "caption repainted again").
  `title_bar_report_path` trims ASCII whitespace (cmd's `set X=1 &&`
  stores `1 `). The report head now names the colour theme: the owner's
  report said theme System yet preference Dark on a light system; the
  only paths to that are a chosen bundled dark colour theme
  (`set_override` sets the preference from the palette's darkness while
  `settings.theme` stays System) or Windows high contrast (reported
  false). No feedback loop: winit's `set_theme` changes neither
  `current_theme` nor `ThemeChanged`, and egui's system theme comes from
  `should_use_dark_mode` (reported Light).
  Tests: report path trimming; Windows test window: hidden and
  minimized give `Hidden` and send nothing; shown, repaints at the first
  call and at +200 ms only (`More` with the remaining wait between,
  `Done` after), no `WM_NCACTIVATE`, `WM_ACTIVATE`, `WM_SETFOCUS` or
  `WM_KILLFOCUS` to the window's procedure (also for the foreground
  branch), foreground window kept, `WM_NCPAINT` on each repaint where
  the desktop is visible. Verified in the Windows 11 ARM VM (gnullvm):
  `text3-platform` and `text3-app` clippy pass; `text3-platform` tests
  pass over SSH and, with the `WM_NCPAINT` check forced on, in the
  desktop session.
- #355 Team (2026-12-02): owner asked for a marketing expert in the team.
  New advisory `marketing-strategist` agent (.claude/agents) and a row in
  docs/TEAM.md. It drafts launch plans and texts from measured facts; all
  posting, publishing and spending stay owner decisions.
- #341 reopened, title bar under "Match system" (2026-12-02, PR #352).
  NOT fixed: the owner's case (x64 PC, vendor GPU driver, default glow
  renderer) still shows nearly invisible caption buttons even with an
  explicit Dark theme, while `TEXT3_RENDERER=wgpu` is fine; it does not
  reproduce in the VM, and the report is for that PC.
  What changed: #346 kept only an explicit Light or Dark and left "Match
  system" to winit, whose system mode (`ShouldAppsUseDarkMode`) need not
  be the theme egui resolved, and winit sets only the undocumented
  `WCA_USEDARKMODECOLORS`, never `DWMWA_USE_IMMERSIVE_DARK_MODE`. Now
  `theme::title_bar_dark(ctx)` is `ctx.theme() == Dark` for every
  preference, and `keep_title_bar_theme(hwnd, dark, follows_system)`
  sets the DWM attribute at install (second frame) and when the drawn
  theme changes. With an explicit theme it is put back right after
  winit's `WM_SETTINGCHANGE`; under "Match system" winit's switch is
  left alone (no flash back to the old theme) and a one-shot 300 ms
  window timer checks once the change has settled. Under Windows high
  contrast the attribute is not touched. Compare before set,
  `WM_NCACTIVATE` only on a change, same thread contract and unhook.
  Report (`TEXT3_DEBUG_TITLEBAR=1` only, always
  `%TEMP%\text3-titlebar.txt`, never a path from the environment):
  Windows build, colour registry values, high contrast, composition,
  loaded GL/DXGI driver DLLs; at install, theme change, setting change,
  settle and (de)activation the styles, DWM attributes, pixel format and
  on-screen colours of the caption and close button. Two windows-sys
  features, no new crate, nothing per frame.
  Verified in the Windows 11 ARM VM (build 26300.9974) with OpenGL via
  Microsoft's OpenCL/OpenGL Compatibility Pack (GLOn12), default glow
  renderer: "Match system" × AppsUseLightTheme 0/1 ×
  SystemUsesLightTheme 0/1 × ColorPrevalence 0/1 (8 runs, registry
  restored): attribute 20 and caption always matched the drawn theme;
  explicit Dark (glow, wgpu) on a light system and Light (glow) on a
  dark one matched; a raw Win32 OpenGL window kept DWM non-client
  rendering and a dark caption. Tests: title bar follows the resolved
  theme; report only for `1`; Windows hook test (install, put back,
  refresh only on change, follow then settle, report lines).
- #348 Windows open budgets (2026-12-02): 105 windows-latest workload jobs of 2026-11-30 to 2026-12-02 split by runner kind (90 WARP, 15 faster adapter). open-10mb shown_ms medians: WARP 239.9 ms (p95 348.7, max 587.8), faster 84.4 ms; open-100mb: WARP 446.1 ms (p95 529.0, max 693.9), faster 332.7 ms. Open call unchanged (23.5 / 217 ms) and WARP medians equal before and after #323 (238.7 vs 241.9 ms): runner variance, not a regression; both over-limit commits passed on rerun. Windows limits: open-10mb 450 -> 720 ms (about 3x the WARP median), open-100mb 600 -> 900 ms (about 2x, half of it is CPU time); new Windows open_call_ms limits 75 / 660 ms (about 3x the WARP medians) keep the CPU part guarded. PM decision (D37) in PR #349; tighten after a warm-up run is added.
- #341 title bar theme (2026-12-02): root cause in winit 0.30. egui sends
  the window theme (`ViewportCommand::SetTheme`, `sync_window_theme`),
  but winit's `set_theme` on Windows does not store it, and its
  `WM_SETTINGCHANGE` handler (sent for many unrelated changes) sets the
  title bar back to the system's app mode. `text3-platform::
  keep_title_bar_theme` wraps the main window's procedure once (from the
  second frame) and, after winit, reads `DWMWA_USE_IMMERSIVE_DARK_MODE`
  (20, 19 on 1809–1909); only when winit changed it away from Light or
  Dark does it set the attribute and `SetWindowTheme` back and refresh
  the caption. "Match system" stays with winit. The window procedure is
  restored on `WM_NCDESTROY`; 64-bit Windows only. No new crate (`raw-window-handle` was already in the tree),
  no per-frame work. Windows regression test (a test window whose own
  procedure resets the attribute on `WM_SETTINGCHANGE`, like winit) and
  a preference-mapping test. Upstream tracking issue: see #347. Verified in
  the Windows 11 ARM VM (build 26300, wgpu): apps mode Light/Dark ×
  Text³ System/Light/Dark, before and after a broadcast setting change;
  main went light (attribute 0) under a dark Text³ and dark under a light
  one, the fix kept the chosen theme in all six cases. Not tested: glow
  renderer (no OpenGL in the VM), Windows 10. Left: with "Match system",
  winit reads the system mode one setting change late, so title bar and
  window both switch on the next one (unchanged, consistent).
- First window on small screens (2026-12-01, #342): Windows only. On the first frame (window still hidden) the window is moved inside its monitor's work area (`text3_platform::work_area`: MonitorFromRect + GetMonitorInfoW rcWork, any taskbar edge, any monitor) and shrunk only if it does not fit (never below 360×240); pure function `text3_app::screenfit::fit` with unit tests. macOS and Linux unchanged (their window managers place the window). Verification: the rcWork version is not verified in a VM (Windows Arm VM clippy clean; its GUI run was not repeated); the earlier monitor-size estimate version was verified in the Windows 11 Arm VM at 1024×768, 100 % (four cascaded windows all inside the 1024×720 work area).
- #332 no scan without a dictionary (2026-12-02): `spell_view` asks
  `spell_unavailable` before `spell_has_words`; once the language is known
  without asking the system (set in Settings, or the languages already
  listed), no matching dictionary or a failed engine for that language
  returns at once, so no line is read or cached. A failed engine for
  another language no longer skips the word check (an empty tab after a
  language switch loads nothing), and the macOS/Windows key-press guard no
  longer depends on `failed`, so a switch away from a failed language does
  not make the system checker in a typing frame. `spell_language` reuses
  `spell_languages` instead of copying the list. Tests: no dictionary
  reads no lines and keeps none after the first frame lists the languages
  (a test-only `system_langs` stands in for the system); a failed language
  reads no lines; the key-press guard after another language failed;
  switching from a failed language waits for a word. G2: removes per-frame
  work only; no start-up or open path changed.
- Update channel (#295, D38, ADR 0004): `UpdateChannel` setting (migrates `check_updates`), nightly check against `releases/tags/nightly` by commit and publish time (build.rs records `GITHUB_SHA` and build time for push builds of Zanttux/text3, nightly for main), status-bar notice for automatic checks, `updates_asked` first-run flag in the Set Up Text³ window. G1 review on #295 ("build with changes"); CODE_SIGNING_POLICY.md no longer claims nightlies are signed on every platform. No auto-install until #174. PM decisions on #317: the nightly detail drops the signing clause (the UI does not mention signing; macOS nightlies are signed); preselecting Nightly applies to the first-start box and manual checks, the Settings combo box stays explicit; the first automatic check after ticking the first-start box runs at the next start. Settings detail-row overlap seen in the screenshots: #318. Review fixes: no default-apps queries when only the update question is shown; "Set Up Text³" title only with the update question; nightly-specific first-start detail; nightly 404 reported as a network error; measure-startup.py seeds both asked flags.
- #311 Page Down frame, first slice (2026-12-01): `spell_view` keeps the
  misspellings per line for each tab shown and its revision
  (`SpellLines`, cleared on an edit, a change to or from Markdown,
  Add/Ignore or a new engine; lines with a word left unchecked are not
  kept), so a frame reads and checks only lines new in view. Headless
  measurement `shell/frame_bench.rs` (whole window `ui`, both passes,
  plus tessellation, 1000 × 700 pt at 2×, the `pagedown-10mb` file;
  Apple M5, release): Page Down frame `ui` p50 / p95 0.63 / 0.80 →
  0.43 / 0.58 ms, pointer move 0.20 → 0.07 ms, typing 0.63 → 0.63 ms.
  Linux VM workloads (llvmpipe): pagedown-10mb `ui` 0.66 / 0.72 →
  0.47 / 0.53 ms, type-10mb 0.75 / 1.08 → 0.69 / 1.00 ms. The frame's
  own work is about 0.5 ms of the 20 ms key to screen on the M5; the
  rest is event delivery, presenting and compositing (next slice).
  Workload driver fix: its keys and text never reached the editor in a
  window without focus (Xvfb without a window manager, ssh sessions):
  the type and scroll workloads of CI's ubuntu and windows-11-arm jobs
  and of the Linux and Windows VM runs measured idle frames (`inserted`,
  `lines_moved` 0; macOS and windows-latest were real); it now marks its
  frames focused, and `workloads.py --check` fails a type, scroll or
  Page Down run that inserted or moved nothing. `pagedown-10mb` joins
  the CI `--quick` set; type, scroll and Page Down limits per OS are
  about 3x the first real CI medians (bench/budgets.json); Windows
  scroll and Page Down `ui` limits (30 / 24 ms) are set from the
  windows-latest runners with a fast adapter (11-16 ms frames), whose
  app time has a one-frame tail on main as well. Regression tests `frames_after_page_down_read_only_new_lines`
  and `only_lines_new_in_view_are_read_again`. docs/BENCHMARKS.md.
- Binary size (2026-12-01, #310, D39): fat LTO, dependencies at opt-level "z" except the hot paths (kept at 3 with the application crate, whose level the whole-program pass uses), wgpu with one backend per platform (fallback checked at run time: Vulkan/lavapipe in the Linux VM, Direct3D 12/WARP in the Windows VM). Breakdown and every profile tried in docs/PERFORMANCE.md "Binary size" (`docs/performance/binary-size.md`, included by `scripts/bench/report.py`). Hot paths within ±2 % in a headless benchmark on the M5; budgets in bench/budgets.json lowered to 53 MB binary, 15 MB download. Not reached: the issue's 20 % (Tree-sitter parse tables are 24 of 46 MB). Clean release build 64 → 103 s on the M5.
- #331 tall preview images (2026-12-01): `images::Rgba` carries the file's
  natural size through `fit`, `ImageView::Ready` passes it on and
  `preview::image_size` lays the image out from it instead of the
  (possibly downscaled) texture size. No new texture memory: the texture
  stays capped at 4096 px; an oversized image is shown slightly softer at
  its real size. Layout-only fix, no new UI, so no G1 review.
- #306 Editor comparison on a real Windows PC (2026-12-01): typing and
  Page Down read ~285 ms for every editor with 80 % of keys missed: the
  harness, started from a terminal, could not take the foreground, so
  keys went to the terminal. `Win.prepare` now lifts the foreground lock
  with AttachThreadInput, `Win.key` refuses to type when another window
  has the keyboard (run fails: "another window took the keyboard"), and a
  run where more than half the keys changed nothing fails ("most keys not
  seen on screen"). Every Text³ run sets TEXT3_MEASURE_STARTUP; start
  rows gain the in-process marks (settings, window, first_frame...);
  `--text3-wgpu` (run-windows.ps1 passes it) adds "Text³ (wgpu)": the VM
  started in 294 ms with wgpu/WARP, the PC 661 ms with OpenGL. The
  same PC: start 661 ms (4th of 5), open 10 MB 352 ms (1st), 100 MB
  876 ms (2nd, Notepad++ 606 ms), start memory 92 MiB (3rd).
- #325 lazy spell checker (2026-12-01): `spell_view` asks for the engine (and the list of languages) only once the visible lines (± margin) of a checked tab hold a word outside Markdown code and markup; on macOS and Windows the system checker is made in the next frame without a key press, so the first typed word does not wait for it. Linux VM (glow, llvmpipe), anonymous memory 8 s after start, medians of 5: empty window 43.5 → 39.4 MiB (−4.2 MiB); 2000-line .txt 45.9 → 46.0 MiB (unchanged: the dictionary is needed there). Windows and macOS not measured in this change (#309 measured −1.4 MiB on Windows by turning the checker off). Tests: `an_empty_window_loads_no_engine_until_a_word_is_typed`, `a_code_file_loads_no_engine_and_a_text_file_does`, `markdown_code_alone_loads_no_engine`, `the_system_checker_waits_for_a_frame_without_typing` (macOS and Windows only).
- #319 xdg-mime by full path, off the UI thread (2026-12-01):
  `defaults::xdg_mime` looks in `XDG_MIME_DIRS` (/usr/bin, then
  /usr/local/bin; never PATH, G6); absent → `Support::Unavailable` and the
  new `default-apps-unavailable-xdg` message (26 locales, wording from a
  G1 designer review). `open_default_apps` runs `current_defaults` and the
  Apply button runs `apply` on a `text3-default-apps` thread; the window
  polls a channel (Apply disabled while busy; a late status ticks
  groups only if the user has not changed ticks). Tests: lookup order and
  absence, late status, closed channel, the xdg-utils message. Verified
  in the Linux VM: a planted `xdg-mime` first on PATH is not run;
  without /usr/bin/xdg-mime `--default-apps` reports unavailable.
  `update-desktop-database` the same way (#337, skipped when absent).
  Review fixes: an apply whose worker is lost reports
  `default-apps-failed`; a process-wide apply flag (`ApplyRunning`,
  Condvar) makes a reopened window's status query wait for a running
  apply.
- #314 follow-up, registry API (2026-12-01): `text3_platform::registry`
  (HKCU `set` REG_SZ/REG_NONE, `delete_key` via RegDeleteTreeW,
  `delete_value`, `get_string`, `key_exists`; audited unsafe with SAFETY
  notes; Unsupported elsewhere). `shellreg::windows_apply` reads the
  unchanged `reg.exe`-style lists through `reg_op` and applies them with
  no child process (deletions best effort, additions must succeed; a
  malformed list changes nothing). Windows 11 ARM VM, 5 runs each:
  `--register` 1.87–1.96 s → 76–91 ms, `--unregister` 0.97–1.08 s →
  78–94 ms; a process-start trace saw 282 reg.exe + 282 conhost.exe for
  three registers on main and none on the branch. Finding: main already
  stored "Text³" (U+00B3) in the registry; only `reg query` in a
  non-UTF-8 console shows "Text3". CI round-trip test now reads
  FriendlyAppName, ApplicationName and the menu text back as "Text³" and
  checks every key is gone after unregister; a source test keeps process
  starts out of the apply path.
- #318 Settings detail rows (2026-12-01): `setting_detail` and the "Match
  system" theme detail share `detail_text`, which lays the muted text out
  top-down in a frame indented to the check box's text (no horizontal
  row, which centred several lines on one line's height). The indent now
  applies too. Headless test `wrapped_details_push_the_next_row_down`
  lays out General and Appearance in en-US, fi-FI and de-DE and checks
  that each detail ends above the next row. Screenshots before/after
  from the Linux VM (Xvfb).
- #324 glyph atlas width (2026-12-01): `raw_input_hook` caps `max_texture_side` at 4096 px (`ATLAS_SIDE_MAX`), so egui's font atlas starts 4096 px wide instead of 16384 (two copies: image and texture). 2048 px was rejected: a headless test filling a 1512 × 982 pt window at 2× with distinct glyphs at the largest font size (40 pt) left a 2048 px atlas 65 % full, near the 80 % at which egui clears it every frame; at 4096 px it is 15 %. Markdown preview images above the cap are scaled to fit (`images::fit`, on the decode thread), as egui expects. Linux VM (glow, llvmpipe), anonymous memory 8 s after start, medians of 5: empty window 43.5 → 40.5 MiB (−3.0 MiB), 2000-line .txt 45.9 → 43.0 MiB (−3.0 MiB). Windows and macOS not measured in this change. Tests: `atlas_width_is_capped`, `capped_atlas_holds_a_screen_of_large_glyphs`, `large_images_are_scaled_to_the_texture_limit`.
- #309 step 1 (2026-12-01): idle memory breakdown on 45a251b in the Linux
  VM (smaps, valgrind massif at idle, A/B builds) and the Windows VM
  (working set by module with the new `scripts/bench/wsmap.ps1`); macOS
  estimated, not measured. Text³'s own heap is small; the glyph atlas
  (16384 px wide, CPU and GPU copies) and the spell checker loaded for an
  empty window are the measurable app-side items (−3.5 and −4.2 MiB
  anonymous on Linux). Fix issues: #324 atlas, #325 spell checker,
  #326 macOS drawables, #327 Windows PC renderer. `report.py` includes
  the hand-written `docs/performance/idle-memory.md`.
- #321 app icon on a plate (2026-12-01): `app_icon` in
  scripts/make-icons.py draws the mascot on a #FFFFFF plate with a
  #D4D4D4 rim (no recolouring); face at 16/24 px, head at 32 px, a new
  BUST crop (head, paw, document top, cut by the plate edge) from 48 px;
  the white HALO filter is gone. Chosen from five rendered variants
  (fuller crop with halo, plate, ink outline, crop plus outline, plate
  plus bust) on #1F1F1F and #F3F3F3. Changes text3-*.png, text3.ico, the
  MSIX logos, favicon-32 and icon-192; text3.icns, document icons, wizard
  and DMG art unchanged; write_ico untouched (#313). Not yet checked on a
  real Windows desktop at 100/150/200 % scaling.
- #313 (2026-12-01): text3.ico stored every size PNG-compressed; the Inno
  Setup wizard's window/taskbar icon stayed empty (Explorer showed the
  icon). scripts/make-icons.py now writes 16–128 px as 32-bit DIBs with
  an AND mask and only 256 px as PNG (decoded with a small PNG reader, no
  new dependency); pixels checked against the source PNGs.
- #314 (2026-12-01): `shellreg::windows_apply` starts reg.exe with
  CREATE_NO_WINDOW; text3.exe has no console, so each of the ~50 reg.exe
  runs of `--register`/`--unregister` opened one. Follow-up in #314: one
  `reg import` instead of a process per key.
- #316 (2026-12-01): explorer.exe opened nothing for
  `ms-settings:defaultapps?registeredAppUser=Text3` (checked in the
  Windows 11 VM); opened through rundll32 url.dll,FileProtocolHandler
  (ShellExecute) instead. Left for #314's follow-up: reg.exe turns "Text³"
  into "Text3" in the registry (Settings shows "Text3").
- D37 team model (2026-12-01): docs/TEAM.md and `.claude/agents/`
  (senior-developer, ui-ux-designer, qa-performance, code-reviewer); the
  main session is project manager and keeps at least five `ready` issues.
- hdiutil flake (2026-12-01): main b34ca49 Package (macOS, signed) failed with "hdiutil: convert failed - Resource temporarily unavailable"; a re-run passed. `package.py` `run_retrying` (4 tries, 2/4/6 s apart, `-ov`).
- Frame pacing (2026-12-01, #300 follow-up to #301): `shell/pacing.rs`, a non-input frame waits until 8.3 ms after the previous one started. On an Apple M5 no difference (log workload CPU 0.61-0.63 s either way); CI macOS log-filter times rose after #301 (medians ~750 → ~1400 ms on shared paravirtual runners, noisy), which this is meant to rule in or out.
- #300 (2026-12-01): renderer logging (#302) shows every Windows CI run uses wgpu on Direct3D 12 WARP ("Microsoft Basic Render Driver"), with ~200 ms frames already on 2026-11-29 (40495e5: frame_ms_p50 236 ms), so not a regression from #293. open-10mb shown_ms medians 213-251 ms sat at the shared 250 ms limit and failed main; Windows limit 450 ms (about 2x the median), decision in PR.
- #300 step 1 (2026-12-01): `benchprobe::set_renderer` from the app creator (wgpu backend, adapter and device type, or OpenGL's renderer string); `workloads.py` prints it per workload. CI history: Windows open-10mb shown_ms is bimodal on the same commits (≈70 ms or ≈220 ms; slow runs also have ≈200 ms frames), so the 250 ms budget fails on slow runners.
- macOS editor comparison (2026-11-30): `scripts/bench/editors.py` Mac backend through `scripts/bench/mac-helper.swift` (line-based server: window list, process list and rusage through libproc, AX window placement, CGEvent keys, ScreenCaptureKit frames with display times for the Typometer loop). Needs Screen Recording and Accessibility. Each file is opened from an APFS clone in the scratch profile (TextEdit saves typed text in place). Sublime Text is skipped on macOS (no separate profile). Results on an Apple M5 (Text³ 7a74a97, with #298 and #301): 1st in start-up (287 ms), 10 MB open (279 ms), 100 MB open (566 vs TextEdit 571 ms) and typing in 10 MB (16.5 ms); 2nd in memory and Page Down (VS Code 7.4 ms with 12 of 90 keys missed); 4th in small-file typing (22.0 vs TextEdit 16.8 ms, within run-to-run noise).
- D36 amended (2026-11-30): `wgpu_present_mode()` is AutoNoVsync on macOS as on Windows. Measured with the new macOS editor comparison (`--candidate`); idle CPU unchanged.
- Spell check while typing (2026-11-30): found by the new macOS editor comparison, where typing in a 2000-line .txt file (spell-checked) was slower than in a 10 MB .log file (not checked). `spell_view` skips the word at the caret while typing; test `the_word_being_typed_is_not_checked`.
- README scoreboard (2026-11-30): `docs/performance/scoreboard.svg`, one row per test (start-up, memory small/100 MB, open 10/100 MB, typing, typing 10 MB, Page Down), one column per system; ranks from the latest `editors` results (Linux, Windows) and the macOS `compare` result. macOS rows past start-up and memory are "not measured yet" until editors.py has a macOS backend.
- Editor comparison: can be run on the owner's own Windows PC (scripts/bench/run-windows.ps1).
- #174 hardening (2026-11-30): package.yml builds in a step without secrets; `package.py --no-build` and `TEXT3_NO_BUILD=1` (macos-bundle.sh, package-mas.sh) keep cargo out of the signing steps. Repo audit the same day: gitleaks over 365 commits and the tracked tree, no leaks; Apple secrets only in the `signing` environment (main and v* tags); fork PRs get no secrets; Actions pinned by SHA, default token read-only.
- #290 editor comparison harness (2026-11-30): `scripts/bench/editors.py`,
  one script for Linux (X11: python3-xlib, XTEST) and Windows (ctypes:
  EnumWindows, SendInput, BitBlt). Workloads start, open-10mb, open-100mb
  (ready = last moment over 30 % of one CPU per 0.1 s before 1 s under
  5 %), type, type-10mb, pagedown-10mb (key → first screen change larger
  than the caret-blink noise floor, Typometer method). `--shots` saves the
  window after each key run, to check what the keys did. Workflow
  `.github/workflows/editors.yml`: weekly, manual, and on PRs touching
  the harness. Downloads checked: Notepad++ against its release SHA-256,
  VS Code against Microsoft's update-service SHA-256, Sublime Text from
  its signed apt repository (Linux) or a pinned SHA-256 of the portable
  build 4215 (Windows; no published checksum). VS Code and Sublime get
  fresh profiles with telemetry, updates and hot exit off.
  `scripts/bench/report.py` writes a section per platform from
  `kind: editors` results. Found on the way: the old compare-linux.py and
  compare-windows.ps1 wrote Text³'s settings without the header line, so
  Text³ showed its default-apps offer during those runs.
- #290 results (2026-11-30, Text³ cecd493, test VMs without GPU): Linux,
  8 editors: Text³ 1st in start (127 ms), 100 MB ready (0.52 s) and
  100 MB memory, 2nd in 10 MB ready; 6th in typing (10 ms against 5 ms)
  and Page Down, 5th in small-file memory (llvmpipe's libLLVM 57 MB).
  Windows, 4 editors: 2nd in start and open, 1st in 100 MB memory and
  10 MB typing, 3rd in small-file typing, 4th in Page Down. The harness
  takes the time at the grab (a full image diff had added ~12 ms to every
  latency). Old compare-linux.py and compare-windows.ps1 removed.
- #290 fixes from the editor comparison (2026-11-30):
  - Page Up/Down: `EditorView::page_offset` sets the new offset when the
    scroll area starts and `request_discard` reruns the pass. Before,
    `scroll_with_delta` landed two passes later, so the page showed in the
    next frame. Test `page_down_shows_the_new_page_in_the_same_frame`.
  - Spell engine: no 0.5 s warm-up. Hunspell (Linux) loads at once in
    the background; the macOS and Windows engines load in the second pass.
  - wgpu `SurfaceConfig::LOW_LATENCY` (frame latency 1); Windows wgpu
    (the OpenGL-failure path) `AutoNoVsync` (D36).
  - `wrap::RowMap::build`: one pass over `rope.lines()` instead of a
    lookup per line, and lines that are ASCII, tab-free and no wider than
    the window get their single row without wrapping char by char. 100 MB
    log in the Linux VM: 900 → 90 ms on the wrap thread. Test
    `build_matches_wrapping_every_line_char_by_char`.
  - Linux renders with glow by default, restarting into wgpu after an
    OpenGL failure as on Windows (D36). Linux VM: start window 227 →
    123 ms, idle RSS 191 → 151 MiB, open 10 MB ready 412 → 316 ms.
  - Bench driver: `pagedown` scenario (`workloads.py pagedown-10mb`); a
    discarded pass is not counted as a frame.
  - Linux VM (Xvfb, llvmpipe), 2000-line file: last CPU burst after
    start 1085 → 209 ms, main-thread CPU 390 → 70 ms.
- #288 reverted (2026-11-30): the repository's Actions policy allows only
  GitHub-owned actions, so naming SignPath's action, even in a job that
  would be skipped, made GitHub refuse to start the package workflow
  (startup_failure on main 70a6091; no nightly). The owner steps in
  docs/RELEASE.md now include allowing the action; the job (#288's diff)
  is added again after that. Not changed by Claude: the repository's
  allowed-actions setting (a permission setting, owner's call).
- #174 Windows signing (2026-11-30): prepared what the SignPath Foundation
  application needs (policy page with team roles and privacy statement;
  exact owner steps; the official action and its commit to pin). The
  application itself is made in the owner's name. The CI job waits for
  acceptance so it can be tested against the real project.
- #88 donations (2026-11-30): the owner's Sponsors page is public
  (`hasSponsorsListing` true). `.github/FUNDING.yml` (`github:
  [Zanttux]`, the example file removed), README "Support Text³", website
  footer "Sponsor", About link `about-sponsor` (26 locales) gated by
  `!STORE` (App Review 3.1.1/3.2.1), opened through the usual leave-the-app
  confirmation; the About test covers the link and its address. G1
  designer review: approve with changes, all done (wording, plain link
  style, store gate, website footer). Replaces PR #93 (made before the
  rename).
- MSIX (2026-11-30, #79): `scripts/make-msix.py` (store feature build,
  logos from `make-icons.py --msix`, manifest template
  `packaging/windows/msix/AppxManifest.xml` with placeholder identity until
  the owner's Partner Center values are set as repository variables,
  `makepri` + `makeappx`, optional `--test-sign` with a throwaway
  certificate). CI job "package (MSIX, x64/arm64)" uploads
  `text3-msix-*` artifacts, kept out of the nightly release. Packaged
  builds keep settings and recovery in the package's `LocalState`
  (`settings::package_root`, `text3_platform::package_family_name`), since
  Windows hides redirected `%APPDATA%` writes from Explorer. The folder
  access grant (`bookmarks::needs_grant`) is now macOS-only. `--register` in
  a Windows store build prints `cli-register-store-windows` (26 locales).
- #282 Alt+letter menus (2026-11-30): `menu::in_window` takes Alt+letter
  key events (Alt without Ctrl, not bound to a command) out of the frame
  before the editor sees them, drops the chord's text event and opens the
  menu through `Popup::open_id`; access keys from `access_keys` (first
  free letter of the localized title). Tests for access keys, consumed
  chords, bound chords, AltGr (Ctrl+Alt) text and Alt+arrows. Verified in
  the Windows 11 ARM VM (SendKeys %f opens File; file bytes unchanged
  after %q and Ctrl+S) and the Linux VM (xdotool alt+f). Not done: no
  underlined letters in the menu titles, Alt alone or F10 to focus the
  menu bar. Keyboard convention fix with no visual change, so no G1
  review.
- D35 (2026-11-30): `strip = "symbols"` in the release profile, new
  `profiling` profile with symbols. Cause: main's package job had failed
  since batch 4 (a076462): Linux binary 61.52 MB over the 60 MB budget
  after 17 more languages, so no nightly was published from a076462 to
  5e0859a. The batch PRs had not run the package workflow (its path filter
  skips code-only changes). Measured with `strip` on the aarch64 VM build:
  59.9 → 52.4 MB, gzip 15.6 → 14.4 MB.
- Package workflow now also runs on pull requests that change Cargo.toml,
  Cargo.lock, a crate manifest, the size budget or its script, so a size
  regression fails the PR instead of main.
- Roadmap "Requested by the owner": shell integration (#78, closed
  2026-11-26) had no Done marker; marked with its evidence (installer
  task, Info.plist document types, `.desktop` MIME types, default apps).
- Mermaid timeline, mindmap and quadrantChart (2026-11-30, STATUS
  "Smaller"): parsers in `text3-markdown::mermaid::{timeline, mindmap,
  quadrant}` (caps: 60 periods / 200 events / 20 sections; 150 nodes,
  depth 8; 100 points with x and y in 0–1). Point styles, `classDef`,
  `:::class` and `::icon()` are ignored; `timeline LR` and other options
  show the source. Mind map layout (`mindmap::layout`) is a deterministic
  two-sided tidy tree (tested for no overlaps). Drawing in preview.rs
  (`draw_timeline`, `draw_mindmap`, `draw_quadrant`); quadrant labels
  avoid each other (right, left, above, below). Accessible names via
  `chart_args` (5 new strings in 26 locales).
- G1 designer review: approve with changes, all done (section names cut
  to one row with "…", full text on hover for cut chips, cards, section
  names and mind map labels; quadrant label backgrounds match their
  quadrant; label fallback stays inside the plot; quadrant labels muted
  only where 4.5:1, else text colour, tested in every theme; event text
  centred; strokes scaled). Neutral surfaces, colour only as accents from
  the 3:1 syntax set, labels and position carry the meaning. Checked on
  screen (macOS, debug build, 100 %) in dark, light and high-contrast;
  not checked at 200 % or on Windows/Linux.
- Fixed: Solarized Light's text on its surface colour was 4.39:1 (under
  4.5) everywhere the surface carries text; text #586e75 → #556a71
  (4.65:1 on the surface, 5.28:1 on the canvas). The bundled-themes test now
  also checks text on the surface (only Solarized Light failed), and the
  diagram colour test asks 4.5:1 on both backgrounds again.
- Incremental word wrap (2026-11-30): `RowMap::update` (text3-core::wrap)
  re-wraps only the lines an edit touched, using the new
  `Document::edits_since` (the edit log behind `map_since`); folds next to
  the edit are taken in, folds changed elsewhere fall back to a full
  build. Rows are packed into 12 bytes (u32 line/start/end, last-row bit)
  and the line index into u32. A fresh wrap (first wrap, new width, folds
  toggled) of a document over 2 M characters runs on a background thread;
  meanwhile the rows already there (older width) or plain lines are shown.
  The 1 M-character limit is gone (cap: `wrap::MAX_CHARS`, 2^31 chars).
- Core timing (release, Apple M5, 50 MB of 108-char lines at 80 columns):
  full build 274–334 ms (925 925 rows); a keystroke's update 34 µs, an
  Enter 0.24 ms. Tests: 1 200 random edits incl. undo/redo and following
  folds equal a full build (15 000 in a one-off stress run); the view
  wraps 1.5 M and 2.5 M character documents (the latter in the
  background) and updates them in place.
- Workloads (`scripts/bench/workloads.py`, new type/scroll 1 MB and 10 MB
  in the full set), release builds of main 874fc53 and this branch built
  the same way, 2 rounds × 3 runs, medians. Wrap off: unchanged (ui p95
  and peak RSS within ±0.3 ms / ±0.5 MiB at 1, 10 and 50 MB). Wrap on
  (main left these files unwrapped, so this is the cost of wrapping them):
  ui p95 type 0.6→0.7 / 4.3→4.6 / 4.9→5.1 ms and scroll 3.0→3.6 /
  3.3→4.1 / 3.3→4.2 ms at 1 / 10 / 50 MB; peak RSS +0.2 / +14 / +20 MiB
  (type) and +2 / +4 / +12 MiB (scroll); 1 MB first text shown 37→57 ms
  (one 6 ms wrap at open plus run-to-run noise of about ±10 ms). Binary
  +38 KB.
- Not done: re-wrapping incrementally when only folds change (a fold
  toggle re-wraps the document, in the background above 2 M characters);
  no on-screen check of the background switch in a 50 MB file beyond the
  workloads.
- D34 (2026-11-30): the idle memory budget (100 MiB) is judged on the app's
  own memory (macOS private footprint 59 MiB, Linux anonymous, Windows
  working set) on a GPU desktop; RSS stays reported. The roadmap start-up
  line is Done: Linux and Windows runs and typing p95 exist
  (BENCHMARKS.md, PERFORMANCE.md); a true cold start remains unmeasured.
- #197 screenshots (2026-11-30): `scripts/screenshots/shoot.py` on a
  release bundle of main after batch 4: 8 scenes (new `contrast`, theme
  high-contrast); the log scene types "ERROR" into the filter (Cmd+F in a
  log tab); after resizing the window the script presses Left then Right so
  restored carets are in view (they were below the window in the old
  shots). README gains the high-contrast row; the website copies its four
  shots from docs/screenshots on publish. No old name in any shot.
- Windows renderer fallback (2026-11-30): the Windows runtime smoke test in
  the Windows 11 ARM VM (UTM, no GPU driver, OpenGL 1.1 only) showed the
  nightly exiting at once with `egui_glow requires opengl 2.0+`. When glow
  fails to start and `TEXT3_RENDERER` is not set, main.rs starts the same
  executable again with `TEXT3_RENDERER=wgpu` (Direct3D, software adapter
  if needed); winit allows one event loop per process, so it can't retry
  in place. The owner lock is released before the restart.
- Verified in the VM with a release build (aarch64-pc-windows-gnullvm): the
  restarted process opens the window, typing and Ctrl+S keep CRLF, Ctrl+Q
  quits with no process left. The x86-64 nightly under emulation was the
  failing case.
- Remembered renderer fallback (2026-11-30): the #268 fallback cost about
  24 ms per start (median 216 vs 192 ms with `TEXT3_RENDERER=wgpu`, 11 runs
  each, Windows 11 ARM VM). The fallback now writes `renderer` ("wgpu
  <version>") in the settings folder before restarting; `renderer()` uses
  wgpu when it matches the running version and no `TEXT3_RENDERER` is set.
  Verified in the VM: file written on the first start, then one process per
  start, median 186 ms over 11 starts. Windows clippy clean.
- More highlighted languages (roadmap "Could", 2026-11-30): 22 → 39.
  Tree-sitter for Batch, CMake, Diff, INI, Makefile, R and Zig (static
  libraries 8 KB–690 KB; folds for INI sections, diff hunks, Make rules,
  CMake blocks, R braces; symbols for Zig and CMake functions). The large
  grammars (SQL 13 MB, Objective-C 5.2, Scala 4.6, Swift 4.1, Haskell 3.8,
  Kotlin 3.4, Dart 1.5, Elixir 1.4 MB of compiled parser) would have taken
  the binary over the G2 5 % line, so `text3-language::lexer` colours them
  and Perl and Dockerfile with a table-driven lexer: keywords, strings
  (triple-quoted, doubled-quote and raw), nested comments, numbers,
  annotations, sigils, atoms, POD, bracket or `do … end` folds. No symbols
  or injected languages for those ten; the whole text is lexed again after
  an edit (about 70 MB/s on SQL, `lexer_throughput`). Perl's grammar crate
  pulls in a second tree-sitter (0.26) and Dockerfile's needs tree-sitter
  0.20, so both use the lexer too.
- Measured (release, Apple M5): binary 47,658,752 → 49,357,744 bytes
  (+1.68 MB, +3.6 %); warm start empty window median 130 → 128 ms, idle
  RSS 110.8 MiB both; cold-ish start within noise (two A/B rounds: +25 ms
  and −37 ms median). The highlighting path of the existing 22 languages
  is unchanged (one `lexer()` match before it). cargo deny: licences and
  bans ok (MIT, Apache-2.0).
- The status-bar language list was already a scrolling list (320 px), so
  the longer list needed no layout change (no G1 review).
- Linux runtime smoke test (STATUS "Next", 2026-11-30): `scripts/smoke/linux.sh`
  in the Ubuntu 24.04 ARM VM under Xvfb + openbox, release build of batch 3:
  window opens, typing "äö€ test" on a Finnish layout (setxkbmap fi) is
  saved as UTF-8, a CRLF file keeps CRLF, Ctrl+S saves ("Saved a.txt"),
  Ctrl+Q quits. Found and fixed: right-to-left button rows took the whole
  available height (default-apps window and `dialogbuttons::row`); now one
  row tall. Not covered: IME composition, in-window menu navigation by mouse
  (the first-start default-apps offer was in front), Wayland.
- #179 Windows comparison (2026-11-30): `scripts/bench/compare-windows.ps1`
  (EnumWindows polled every 1 ms; working set and private bytes of the
  window's process). Run in the Windows 11 ARM VM (no GPU driver, so Text³
  goes through the #268 fallback), 10 rounds; table in BENCHMARKS.md, data
  in bench/results/2026-11-30-compare-windows-vm.json. Follow-up: Text³
  private bytes 276 MiB under WARP (working set 63 MiB) not investigated.
  Comparisons now exist for macOS, Linux and Windows; #179 stays open for
  the CI history part already running (performance chart on the website).
- Spell check slice 2, Windows (2026-11-30): `text3-platform` wraps the
  Windows Spell Checking API (ISpellCheckerFactory/ISpellChecker through
  the `windows` 0.62 crate already in the tree; every unsafe block has a
  SAFETY note). Made and used on the UI thread like NSSpellChecker; COM
  initialised there if winit has not. Languages come from
  `SupportedLanguages` ("en-US", "fi-FI"), matched to the interface
  language as before; Add to Dictionary calls `ISpellChecker::Add`.
  Without a spelling language the toggle says to add one in Windows
  Settings (`spell-needs-windows-language`, 26 locales). Verified in the
  Windows 11 ARM VM (aarch64-pc-windows-gnullvm): clippy -D warnings,
  text3-platform and text3-app tests including the new
  `windows_engine_when_installed`, and a release build that underlines
  "recieve", "teh" and "tomorow" in a .txt file (wgpu renderer forced,
  since the glow fallback, #268, was not on this branch). Not verified:
  x86-64 Windows, suggestions in the right-click menu by hand, languages
  other than English.
- #179 Linux comparison (2026-11-30): `scripts/bench/compare-linux.py`
  (X11, python3-xlib; spawn → first window naming the file, idle RSS of
  the editor's sessions incl. detaching ones like Kate, dpkg sizes). Run in
  the Ubuntu ARM VM under Xvfb, 10 rounds; table in BENCHMARKS.md, data in
  bench/results/2026-11-30-compare-linux-vm.json. Text³ idle RSS 189 MiB
  under llvmpipe: about 52 MB anonymous, the rest mostly shared Mesa
  (libLLVM) and Vulkan driver pages (smaps breakdown in BENCHMARKS.md). Windows
  comparison not run yet.
- Minimap (roadmap Could): `view.rs` `minimap_blocks` (rows from the rope
  through `Rows`, so folds and wrapping hold; ≤80 columns; tabs to the
  next stop; colours from `CharSpan`s, text colour beyond them; test) and
  `EditorView::minimap` (strip left of the floating scroll bar, text
  clipped at its edge, wrap and content width minus/plus 81 px, mesh
  cached by revision, first row, strip height, theme and spans; 3 px row
  pitch with 2 px blocks, chosen from screenshots; 60 % opacity, 100 % and
  a 2 px viewport border in high contrast; non-focusable click/drag
  scrolls centred; hidden from AccessKit, test). `Settings::minimap`,
  `MenuAction::Minimap` after Word Wrap. G2, release build, Apple M5,
  3 runs, median ui_ms_p95 off → on: type-50mb 4.5 → 4.4 ms, scroll-50mb
  1.8 → 2.4 ms (frame_ms_p95 17.0 both, the display rate);
  `scripts/bench/workloads.py --setting key=value` added for this. G1
  designer review: approve with changes, all done. Not checked on screen:
  light, high contrast, 200 %.
- Mermaid `journey` (roadmap, more diagram types): `mermaid::journey`
  parser (title, sections, tasks with 1–5 scores and actors; caps 100
  tasks / 20 sections; tests) and `draw_journey` (gridlines, accent line
  and dots with canvas rings, cards with wrapped names, band colours from
  `pie_colours`, text never on colour); summary messages with and
  without title. Screenshot-checked (dark). G1 designer review: approve
  with changes, all done (no legend; ER before gantt is next).
- Mermaid `gantt` (roadmap, more diagram types): `mermaid::gantt` parser
  (dateFormat YYYY-MM-DD only, sections, crit/active/done/milestone,
  ids and `after`, d/w durations or end dates, civil date maths without a
  dependency, 200 tasks / 10 years; inclusiveEndDates, hours, unknown
  ids → source; tests) and `draw_gantt` (tick step chosen from measured
  label widths: days, weeks, months, years; section bands and rules,
  names cut at 35 % with the full name on hover, opaque bar colours
  tested at 3:1 in every theme, hatching for done, dashed error border
  for crit, no today line); summary messages. Screenshot-checked (dark).
  G1 designer review: approve with changes, all done.
- Mermaid `erDiagram` (roadmap, more diagram types): `mermaid::er`
  parser (entities, aliases, attribute blocks with PK/FK/UK, the eight
  cardinality ends, `--`/`..`, direction; caps as class diagrams; tests),
  built as a `ClassDiagram` so the class layout places it; `draw_er`
  (3-column attribute table, `er_end` crow's feet with the maximum at the
  box and the minimum outside, canvas-filled circles, labels on the
  canvas colour); summary message. Screenshot-checked (dark). G1 designer
  review: approve with changes; not done: a straight final segment of at
  least 20 px before the box (the shared layout routes edges).
- Spell check slice 1 (roadmap Should): `text3_app::spell` (word rules,
  Markdown skip ranges, personal dictionary `<config>/dictionary.txt`,
  language matching, engines: NSSpellChecker through text3-platform shims,
  Hunspell dictionaries via `spellbook` 0.4 (MPL-2.0, Linux only) loaded
  on a background thread; tests incl. a Linux engine test that skips
  without a dictionary), `shell/spelling.rs` (engine only after start-up
  and only for a checked visible tab, visible lines ± 20 checked with a
  4 ms budget per frame and a word cache, caret word hidden while typing,
  suggestions computed only while a menu is open, Next/Previous with a
  300 ms scan limit), wavy underline in `view.rs` (thicker in high
  contrast), Settings › Editor › Spelling language. Next/Previous Spelling
  Error were in an Edit › Spelling submenu because Edit was at its
  20-item cap (G1 asked for flat Edit items); since #471 they are in
  Edit › Go To. G1 designer review: approve with changes; done: engines, F7 /
  Cmd+; shortcuts, strings, threading, underline, G2 (no engine until
  shown); Windows COM engine and the warm-start measurement with a
  Markdown file open are not done.
- View › Zoom submenu (batch 3): the View menu reached 21 entries with
  Minimap and Check Spelling (cap 20, #188); Zoom's three items became
  one submenu (`ZOOM_ITEMS`, `menu-zoom` in 26 locales).
- Folder sidebar (roadmap Should): `text3_app::foldertree` (one folder
  listed per expansion on a background thread, hidden and SKIP_DIRS left
  out, natural sort, 5,000 entries per folder with "… and N more", reveal,
  refresh keeping expansion and selection; tests) and `sidebar.rs` (shared
  ToolBar header with Open Folder…, Refresh, close; empty and no-access
  states; one focus stop with Up/Down/Left/Right/Home/End/Enter/Escape,
  type-ahead resetting after 1 s, Shift+F10 menu; AccessKit Tree/TreeItem
  with level, expanded, selected; Loading row after 300 ms, announced).
  `Region::Sidebar` first in the F6 order; settings `project_folder` and
  `sidebar_open`; the project folder is Find in Folder's root restored at
  start, so Go to Anything uses it too; nothing is listed while the sidebar
  is hidden. File › Local History and Clear Local History moved into a
  one-level submenu to keep File at 20 entries. G1 designer review: approve
  with changes, all done (Cmd/Ctrl+Shift+B, single click opens files and
  toggles folders, arrows never open, one term "Open Folder…", empty-state
  and no-access wording, existing Copy File Path / Show in labels, F6 order,
  plural "… and N more", AccessKit test, unified project folder, reworded
  goto-anything-no-folder). Not done: startup/idle RSS measurement with
  the sidebar hidden (no code runs then: only two settings fields are
  read); store-build access relies on the existing remembered bookmarks.
- Distraction-free mode (roadmap Could): `MenuAction::DistractionFree`
  (Check::Toggle, F11 / Ctrl+Cmd+Shift+F, Notepad++ id 44032),
  `focus_mode` (remembers whether the window was already full screen),
  hidden tab strip, status bar, in-window menu, outline, folder search
  and split; `ViewOptions::gutter`; centred 86-column area; status chip
  (3 s, announced); `focus_mode_escape` gives Escape to dialogs,
  palette, windows, find bar, text fields, cursors and selection first
  (test). Screenshot-checked on macOS. G1 designer review: approve with
  changes, all done except window size restore beyond full screen
  (egui restores it).
- Mermaid `pie` (roadmap, more diagram types): `mermaid::pie` parser
  (title, showData, quoted rows, 50-slice cap, non-positive rows left out
  with a note; tests), `draw_pie` in preview.rs (fan meshes, colours from
  syntax colours at ≥3:1 tested on every bundled theme, legend beside or
  below, digit grouping from `number-thousand`), accessible summary
  messages. Screenshot-checked (dark). G1 designer review: approve with
  changes, all done.
- Line bookmarks (roadmap Could): `Document::map_since` (bounded log of
  recent edits, also through undo/redo; test) — the foundation for
  positions that follow edits (incremental wrap later); `linemarks.rs`
  (line start + next line start mapped through it; a collapsed pair = a
  deleted line; merges; tests); `Tab::marks`, session `bookmarks=`
  (tests); Edit › Bookmarks submenu, Mod+F2 / F2 / Shift+F2, Notepad++
  importer ids 43005–43008; gutter dot without changing the gutter
  width; disabled in grid/tree and preview-only. G1 designer review:
  approve with changes, all done.
- Light high contrast (#246): `LIGHT_HIGH_CONTRAST`, `Palette::high_contrast`
  (shadows off, 1.5/2 px strokes in both themes, opaque selection via
  `Palette::selection`), dark HC gets its own syntax set (comment #9AA6AF,
  7.96:1); `ThemeChoice::HighContrastLight` ("high-contrast-light"; the old
  value stays dark); Match system chooses by appearance or, on Windows,
  by `GetSysColor(COLOR_WINDOW)` luminance. Tests: 7:1 for both HC
  palettes incl. selection, settings round trip. G1 designer review:
  approve with changes, all done except always-underlined links (nit).
  Not checked on screen.
- Batch merge (process, 2026-11-29): the main ruleset requires branches
  to be up to date, so each merge restarted CI on every other open pull
  request (about 25 minutes each). Reviewed, green slices are now merged
  together in one batch pull request (one commit per slice in its branch,
  one CI run); the single pull requests are closed with a link to it.
- Markdown formatting commands (roadmap Could): `text3_core::markdown_edit`
  (toggle_wrap with `**`/`__`, `*`/`_` and bold+italic, link without
  placeholder text, heading cycle, line prefixes; tests),
  `Command::Markdown(MdCmd)` (recorded in macros), Edit › Markdown
  submenu (9 items), shortcuts Mod+B/I/E/K, enabled in Markdown source
  only and never while a text field has focus; heading level announced in
  the status bar. G1 designer review: approve with changes, all done.
- Column Editor (roadmap Should): `text3_tools::sequence` (values,
  expand, literal `'`, minimum width, hex case, range errors; tests),
  `selection::insert_each` + `Editor::insert_at_cursors` (one undo
  step), `MenuAction::InsertAtCursors` in Multiple Cursors (no shortcut),
  palette input with a live note (AccessKit description; test). G1
  designer review: approve with changes, all done except palette keyword
  search ("column"), which the palette does not have.
- Font list filter (#198): `font_picker` (filter field with focus, list
  order kept, highlight with Up/Down/Return, Escape consumed, "No matching
  fonts", AccessKit name and match count; tests). Download sizes measured
  and recorded in docs/FONTS.md; all six bundled fonts kept (1.6 MB below
  the 18 MB budget). G1 designer review: approve with changes, all done.
- Interface font (#185): `fonts::ui_face`/`cjk_face` (fixed paths,
  memory-mapped via `text3_platform::map_file`), installed with the
  editor font in one place; eframe's fallback off, egui_system_font_provider
  installed with the UI language; CJK y-offset 0.2 (screenshot-checked on
  macOS). Measured (BENCHMARKS.md): en unchanged, ja first frame 135 → 122 ms.
  Test: glyph coverage per locale. G1 designer review: approve with
  changes, all done (mmap, synchronous, no document scan, locale provider,
  one font install). Not checked: Windows/Linux rendering and offsets.
- Performance history (#179): `scripts/bench/history.py` merges CI
  `workloads-<os>` artifacts of main into bench/results/history.json
  (medians per commit and system, survives artifact expiry); report.py
  draws five trend charts; the hand-written PERFORMANCE.md notes moved into
  the results file so regeneration keeps them; website "Fast and light"
  section with the comparison chart. Still open in #179: comparisons with
  other editors on Windows and Linux (throwaway CI runners).
- Settings (#190): `setting_detail` rows (muted, wrapped, AccessKit
  description; test); Appearance one Theme radio list in a scrolling pane,
  Open Themes Folder (creates the folder; NSWorkspace, explorer.exe or
  xdg-open; failures in the status bar); `text3_platform::high_contrast`
  (SPI_GETHIGHCONTRAST, accessibilityDisplayShouldIncreaseContrast,
  GTK_THEME) read at start, on focus regain and system theme change, which
  also reload user themes while Appearance is open. G1 designer review:
  approve with changes, all done; a light high-contrast palette is #246.
  Not checked on screen: Windows high contrast, de/fi wrapping at 200 %.
- Release SBOM and notes: `scripts/sbom.py` (CycloneDX 1.5 from cargo
  metadata per target, no new tools) called by scripts/package.py with a
  .sha256; `scripts/release-notes.py` feeds the publish job's notes from
  CHANGELOG.md (tag section required, nightly falls back). The Linux
  desktop entry and icons were already in the .deb (STATUS item was stale).
- Release preparation: packages, SBOM, release notes from CHANGELOG,
  Linux .deb with desktop entry and icons exist; Windows signing waits for
  SignPath (#174).
- UI wording lint (#196): en-US check in text3-i18n tests (straight
  quotes outside placeables, shortcut and path text, space before %) and
  a Title Case test over every menu label; en-US fixed. Parentheses in
  "LF (Unix/macOS)" kept (descriptive, approved in #188). Other locales'
  quotes are left to their own typography.
- Change fragments (process, 2026-11-29): parallel pull requests all
  edited the top of CHANGELOG.md and docs/STATUS.md and conflicted after
  every merge (branch protection then needs a rebase and a new CI run).
  Each pull request now adds `changelog.d/<slug>.md` (CHANGELOG entry and
  STATUS "Done" entry, format in changelog.d/README.md);
  `scripts/collate-changes.py` moves them into both files in a separate
  pull request; CI checks the format.
- Floating windows (#192): `floating.rs` (`window`, size tokens, Esc
  after pop-ups, focus tracking) used by six windows; Close Tab redirects
  to the focused window (`floating_now/last`, the native menu dispatches
  before windows draw); one at a time (`one_floating_window`); shadows as
  theme constants; Compare picker → `palette::Mode::CompareWith`;
  encoding chooser with `dialogbuttons::row`, arrows, Return only on a
  clean preview. Tests: Esc per window, Close Tab, one at a time, quick
  pick. G1 designer review: approve with changes, all done (window fill
  stays surface). Not checked on screen: shadow at 200 %, fi/de/CJK.
- One ToolBar (#193): `barwidgets::toolbar`, `field_width`,
  `close_button` used by find, folder search, outline, log, compare and
  CSV bars; 8×3 margins so a row is 30 px like a tab (test; G1 said 6 px,
  which gives 36 and breaks UX rule 9's one row height); folder search
  and outline Esc → editor (`PanelEvent::Leave`, test); log regex as
  ".*" toggle; View › Follow Log and Ignore Whitespace in Comparison
  checkmarks. G1 designer review: approve with changes, all done except
  the tab strip × still its own code (nit).
- Theme colours (#191): LIGHT canvas #FFFFFF / surface #F4F4F4 / border
  #D4D4D4 / accent #5E7040; DARK #1A1A1A / #242424 / #3D3D3D / #A3B77A;
  new `Palette::control` (#8C8C8C / #727272) for inactive widget strokes;
  contrast test over all three Text³ palettes; BRAND.md, THEMES.md and
  tokens.json updated. G1 designer review: approve with changes, all done
  (control edges, docs and tokens, visible "+" hover). Not checked on
  screen: 200 % screenshots (with #197).
- Editor chrome polish (#195): caret-line numbers in text colour, "▾"
  only while hovering the gutter or on a caret line (view.rs); tab close
  24×24 with margins 12/2/3/3 (tab height measured 30 px before and after,
  test); CSV grid header band and row-number column on surface with
  border lines, number width from digits, toolbar full width with a
  bottom line, delimiter ComboBox with localized names and AccessKit
  name/value (test). G1 designer review: approve with changes, all done
  (head lines only, whole-gutter hover, no "first row is header" option
  added). Not checked on screen: 200 % scale, high contrast.
- Viewer tabs (#187): log viewer and comparison are workspace tabs with
  `Tab::viewer` (empty placeholder editor, never saved, kept, recovered or
  pinned; never placed in a split pane) and shell maps `logs`/`compares`
  by tab id. Titles via `tab_title`; padlock painted for logs; accessible
  names "x, log viewer, read-only" / "a compared with b"; `viewer_allows`
  gates menus, palette and dispatch; status bar shows log encoding and
  lines or the change count, toolbars only controls. G1 designer review:
  approve with changes, all done (comma-joined accessible names, Find
  focuses the log filter, Copy Path/Reveal for logs, no Escape close,
  comparison closes only after its source actually closed, reopening
  switches without moving). Not checked on screen: the padlock at 200 %.
- Status bar (#194): Ln/Col is a button for Go to Line (first status
  stop, AccessKit button named by the position); indentation is a
  per-tab menu (`menu::INDENT_ITEMS`, shared with Tools › Indentation;
  override in `indent_override`, layered over `.editorconfig` and
  Settings, not persisted, like the language choice); Convert Indentation
  (`text3_tools::convert_indentation`) acts on the selection or whole
  document as other tools do; CSV/TSV label while the language is Auto.
  G1 designer review: approve with changes, all done (sentence-case
  tooltip without shortcut, "Tab Width: N", Use Default Indentation
  first, main-menu entry for every item, menu_button popup role, CSV
  label only under Auto). Not checked on screen: German/Finnish widths.
- Menus: checkmarks, radio groups, one-level submenus (#188, `menu.rs`
  `Item`/`ItemState`, shell `item_state`). G1 designer review: approve
  with changes; done: line endings are a radio group (current ending
  checked, none when mixed, the checked one is a no-op), Record Macro
  switches its label instead of a checkmark, Toggle Comment stays flat,
  Tools order by use, submenus without ellipsis (egui/macOS arrow), check
  column reserved per menu level with a transparent mark (no width jump),
  AccessKit check/radio roles with state and has-popup on submenus,
  Markdown radios off and disabled outside Markdown, native items touched
  only when their state changes (cached; macOS flips a mark itself on
  click, so that entry is refreshed). Deviation: Clear History stays as a
  flat File item next to Local History… (the history panel has no clear
  button, so removing it would hide it in the palette). Keyboard (Right
  opens, Left/Escape back) and diagonal pointer movement come from egui
  0.37; the diagonal move is tested. Idle CPU, macOS release, 15 s after
  start: main 0.00-0.01 s, branch 0.00-0.01 s (2 runs each). Menu levels
  capped by test: top level 20 (File), submenus 10. New strings: 15, 26
  locales (machine translations D24). Not checked on screen: German and
  Finnish widths (the check column is reserved, so no jump), Windows and
  Linux menus.
- Dialog buttons (#186, D33, `dialogbuttons.rs`). G1 designer review:
  approve with changes, all required ones done: backdrop click ignored
  (no `should_close`), Escape consumed, explicit default per dialog,
  Open link defaults to Cancel and shows the full address selectable,
  Return on macOS always the default and elsewhere only when no button
  has focus (no double press, tested), Replace in files names the file
  count and warns without local history (2 strings, 26 locales, machine
  translations D24), contrast >= 4.5:1 tested for light, dark and high
  contrast, dialog node named by its title. Skipped (optional): Cmd+D
  for Don't Save. Tests: order, contrast, single press, focus on the
  default, Escape, Return never confirms destructive dialogs, outside
  click. Not looked at on screen yet (no screenshot run: it needs the
  desktop); Windows/Linux order only in unit tests.
- Workloads also run on GitHub's Windows 11 Arm runner (#221, PR #237;
  native aarch64, 4 CPUs, Windows budgets). First run, medians: open
  100 MB 221 ms (peak 177 MiB), log 200 MB indexed 470 ms / filter
  853 ms / regex 977 ms, find 50 MB 342 ms; all within budget.
- Find bar and folder search accessible names (#189, `barwidgets.rs`).
  G1 designer review: approve with changes, all done: toggles are
  buttons with a toggled state (AccessKit has no ToggleButton role),
  glyphs stay ("W" kept), shortcuts come from `format_shortcut` and are
  also AccessKit shortcuts (strings name-only in 26 locales), fields
  named, folder replace field has its own name (`folder-replace-name`,
  machine translations D24), result count is a polite status announced
  after 0.45 s of no change or at once after Enter/arrows, never
  "Searching…" or the running folder count. Tests: AccessKit tree of the
  find bar, debounce. Not tried with VoiceOver/NVDA/Orca yet.
- Page keys in the views without a caret (#216): log viewer, CSV grid,
  data tree, Markdown preview (`pagekeys.rs`; document edges use the
  editor's platform split). G1 designer review: approve with changes,
  all six required changes done: the log line area is a Tab/F6 stop
  ("Log lines", 26 locales, machine translations D24) and the filter
  field keeps its own edge keys; grid edge keys follow the grid
  convention; the tree is included; paging the preview survives the
  caret sync (regression test); one key predicate; AccessKit test for the
  new stop. Tests: headless log and preview paging, grid and tree key
  logic. macOS only; Windows/Linux Ctrl mapping via the shared predicate.
- Previous name removed from everything users read (#232, D32): README,
  website, privacy note, changelog and docs no longer name it;
  docs/REBRAND.md became docs/COMPATIBILITY.md (only the identifiers
  kept for upgrades, pointing at the code). App: the first-start
  migration message says "an earlier version" (26 locales, machine
  translations, D24); crash recovery now writes `*.text3-recovery`
  files and the migration marker is `migrated-to-text3` (older files
  are still read and replaced). Packages no longer install the old
  command alias. Kept (no UI shows them): macOS bundle id, old file
  headers, folder names, registry keys, environment aliases. Owner
  choices (2026-11-29): the old GitHub releases v0.1.0–v0.2.1 were
  deleted (their tags stay, so they can be rebuilt); issue/PR texts and
  commit messages stay as they are, and new ones never use the old name.
- Opening a file needs about its own size in memory (#220): the editor
  builds its rope while the file is read (`text3_io::load_into`, strict
  streaming UTF-8 decoder; UTF-16 files still decode whole). macOS, 5
  runs: open 100 MB peak 420 → 221 MiB (start-up ~100 MiB), open call
  152 → 137 ms; find in 100 MB 627 → 227 MiB; typing in 50 MB 371 → 271
  MiB. Same text, encoding, errors and fingerprint as before, checked by
  equivalence and property tests at piece sizes 1 B–1 MiB. Memory
  budgets in bench/budgets.json tightened to ~3× the new medians.
  Linux/Windows rows in docs/PERFORMANCE.md predate this; CI checks
  their budgets.
- Privacy-policy link in About (#226, App Review 5.1.1(i)): a second
  link "Privacy policy" below the source-code link opens PRIVACY.md on
  GitHub after the usual confirmation, on every build; localized in all
  26 languages (machine translations, D24). G1 designer review approved
  with changes (separate centered row, sentence case, no Help menu item,
  spacing literals in About moved to the 4/8/12 tokens); headless
  AccessKit test activates both links.
- Mac App Store folder access (#229): folders chosen for Find in Folder
  are kept as read-write security-scoped bookmarks and restored at start
  (no new start-up work: the existing bookmark restore covers them);
  a refused folder brings a localized prompt (open panel at the folder,
  or "Choose Folder…" in Goto Anything; G1 designer review done, 4
  strings in all 26 locales). Verified in a real sandbox with test
  binaries only; the open-panel grant and restart in the signed build
  still need a person.
- Mac App Store listing (#225, docs/APP_STORE.md): texts in all 26
  interface languages (every one maps to an App Store localization;
  English source, Finnish draft, 24 machine translations), validated in
  CI by `scripts/store/check_metadata.py`; 2880×1800 screenshots per
  language from `shoot.py --mas` (all 26 taken on this Mac; only en-US
  and fi committed, 5 MB each, the rest regenerated before upload —
  decision logged here to keep the repository light); privacy, age
  rating, category and URL answers documented. Remaining: entering it
  in App Store Connect (manual, no API for privacy/age); the in-app
  privacy-policy link is done (#226).
- Page Up/Down and document start/end (#209, #215): Page keys move every
  caret by the visible display rows minus one (wrap and folds counted as
  rows), keep the goal column and scroll the view by the same amount;
  Ctrl+Home/End (Cmd+Up/Down and Cmd+Home/End on macOS) go to the
  document ends. While a macro records, Page keys run the line-based
  `Command::Page` with the lines the caret crossed, so replay matches.
  Page and arrow keys share one goal (pixel x with wrap, the editor's
  column without). The Notepad++ preset keeps Cmd+Shift+Up/Down (macOS)
  for moving lines. No menu item or keymap id; Notepad++
  SCI_PAGE*/SCI_DOCUMENT* stay unmapped. Verified by headless view tests
  on macOS only; Windows/Linux Ctrl conventions are covered by
  `cfg`-gated tests that run in CI.
- Large-file workloads (#206): `TEXT3_BENCH` in-app driver
  (`text3_app::benchprobe`, `shell/bench.rs`) and
  `scripts/bench/workloads.py`; open 10/100/300 MB, 1 GB log index and
  filter, find in 100 MB, typing and scrolling in 50 MB, peak RSS each.
  Full results for macOS in bench/results and docs/PERFORMANCE.md; CI
  job `workloads` checks bench/budgets.json on all three platforms.
  Found and fixed: line-ending detection scanned the whole document per
  keystroke (29 → 4 ms per keystroke at 50 MB). Seen, not fixed: log filtering
  costs the same for plain text and regex (per-line decoding dominates).
- Mac App Store preparation (#79, docs/APP_STORE.md): `store` feature,
  entitlements, `scripts/package-mas.sh`; Apple App ID
  `io.github.zanttux.text3`, distribution certificates, provisioning
  profile and the App Store Connect record "Text³" created in Chrome with
  the owner signed in. Sandbox launch verified. Done since: Show in
  Finder through NSWorkspace; security-scoped bookmarks for recent
  files, session restore and hot exit (`text3_app::bookmarks`,
  `text3_platform::{bookmark, open_bookmark}`; verified with a sandboxed
  build: the file reopens after restart with the bookmark and is dropped
  without it). CI job `package (Mac App Store)`: `v*` tags
  build, sign and upload the store package to App Store Connect, manual
  runs validate it only (untested until the first tag or dry run; assumes
  the store .p12 files share `MACOS_CERT_PASSWORD`). Price decided: 4.99 €
  (D31). Done since: folder bookmarks for Find in Folder and Goto
  Anything (#229), the listing in 26 languages (#225). Left for the
  owner: the first `v*` tag (store upload) and review submission.
- Default apps (#164, D29): `text3_app::defaults` (five groups with
  extensions, MIME types and macOS content types; web pages unticked),
  `text3_platform::{default_editor, set_default_editor}` (Launch Services,
  audited FFI), first-start offer and Settings › General button
  (`shell/default_apps.rs`, `default_apps_asked` setting), CLI
  `--default-apps[=groups]`, Windows ProgID `Text3.Document` +
  capabilities + `RegisteredApplications` in `--register` (never
  `UserChoice`) and Settings deep link, installer post-install option,
  21 strings in 26 locales. Tested: unit tests, headless UI tests, a
  read-only Launch Services lookup on macOS. Not tested: actually
  changing defaults on macOS/Linux/Windows (would change this machine's
  settings; needs a person or VM), the Windows Settings deep link.
- Editor fonts (#176, docs/FONTS.md): six OFL fonts in `assets/fonts`
  copied next to the program by scripts/package.py and
  macos-bundle.sh (not compiled in; +1.8 MB download, no start-up or
  memory cost); `fonts::FontList` with `RECOMMENDED` first. Tested: unit
  tests (all six load by name as regular faces, licences present, bundle
  layouts, ordering), bundle seal verified on macOS. Not tested by hand:
  the font menu in a packaged build on Windows and Linux.
- Goto Anything (ROADMAP gap, Should): Edit › Go To › Go to Anything… (since #471), Cmd/Ctrl+P
  (default and Notepad++ presets; Notepad++'s Ctrl+P is Print, which
  Text³ does not have). Palette mode `Mode::Anything` reusing the
  palette's field, list, fuzzy matcher and AccessKit roles (new
  `Palette::show_ranked` takes the caller's ranking and a note line;
  Cmd/Ctrl+Enter is reported in `command_enter`). Logic in
  `text3_app::goto` (query parsing, candidates from tabs/recent/folder
  deduplicated by canonical path, ranking: file-name match counts
  double plus a prefix bonus, open +6, recent +3, shorter path wins
  ties, 500 rows), listing on a background thread through the new
  shared `filesearch::walk` (Find in Folder uses it too; hidden entries,
  build folders and symlinks skipped; 50,000 files; cancelled on close).
  Project folder decision: the Find in Folder folder when set, else the
  active file's folder (no project concept added); no `.gitignore`
  (would need a new dependency or parser). Symbols from
  `Highlighter::symbols` (new `text3_language::symbols`, per-language
  node kinds, depth for indentation, 10,000 max, files ≤ 8 MB);
  Markdown headings from the existing outline. `#text` lists up to 500
  matching lines (literal, case-insensitive) and selects the chosen
  match. 10 strings in all 26 locales. Unit tests (parsing, ranking,
  merging, listing limits/ignores/symlinks/cancel, symbols per language)
  and headless egui tests (open at line, tab reuse, `:`, `@`, `#`,
  Cmd+Enter into the other pane, Escape stops the listing, Find in
  Folder root, AccessKit names). GUI hand-check not possible in this
  session.
- Character and word count (ROADMAP gap, Should): status-bar item
  "Characters: N · Words: N" (selection: "N of M"), summed over all
  selections; click for a popover with characters with/without spaces,
  words, lines, bytes in the file's encoding (BOM included for the whole
  file; "—" plus a note when the text cannot be encoded). Rules in
  `text3_core::stats` (graphemes without line breaks; UAX #29 words, CJK
  ideographs and hiragana one word each; CRLF one break). Background
  worker in `text3_app::counts` with separate document/selection slots,
  cancellation between lines, cache by revision and ranges; text over
  8 MB counted only once the popover opens for that tab. Locale digit
  grouping from new message `number-thousand`; 15 strings in all 26
  locales. Setting `show_counts` (Settings › Editor). First status-bar
  focus stop (`focus::status_bar_stops`). Covered by unit tests and
  headless egui tests (labels, AccessKit label, popover, setting); GUI
  hand-check not possible in that session (screen capture blocked).
- Start-up and memory measured (2026-11-27, macOS, Apple M5, release;
  scripts/measure-startup.py, BENCHMARKS.md): `TEXT3_MEASURE_STARTUP=<file>`
  makes the app write its start-up marks (settings, files, window, app,
  first layout, first frame presented, first frame with the opened
  file's text), `TEXT3_MEASURE_EXIT=1` exits after that frame; no effect
  when unset. The script uses a scratch profile, 20 runs per case and
  alternates launches with a `--baseline` build. Warm empty window
  134.9 / 150.2 ms (median / p95, budget 250 met), 100 MB file 0.56 s
  (budget 2 s met). Fixed: the editor-font scan read every system font
  file in full (RSS ~530 MB at start with a font set, now 110 MiB; fontdb
  `memmap` feature, no new crate), the first frame waited 20–35 ms for
  the system font list because of the "+" tooltip's ⌥ glyph check
  (tooltip now formatted only when shown), the macOS menu bar is built
  after the first frame, the Dock icon is left to Text³.app. Still
  missed: idle RSS 108 MiB (budget 100; Text³'s heap ~3 MB, the rest is
  AppKit/Metal/swapchain; private footprint 59 MiB) and cold-ish p95
  1.05 s (macOS first-launch check of a new binary; true cold start not
  measurable without root). Windows and Linux not measured.
- New-tab button (#151): "+" after the last tab runs File › New Tab;
  pinned at the strip's right end when tabs overflow, new/active tab
  scrolled into view; tooltip "New Tab (shortcut)" from the existing
  `file-new` string (no new strings); AccessKit button, last tab-strip
  focus stop; double-click on the empty strip also opens a tab. Covered
  by headless egui tests (click, overflow, double-click) and a focus
  stop test; GUI hand-check on macOS was not possible in that session
  (no Screen Recording/Accessibility permission for the agent).
- Notepad++ security comparison (#157): its 47 public advisories and
  security commits grouped by class in docs/RISKS.md. Fixed: `reg.exe` and
  `explorer.exe` started by bare name on Windows (program-folder hijack),
  and network-path (UNC) links/images in the Markdown preview (NTLM leak).
  Open: tree-sitter C grammars unfuzzed, unsigned releases, unpinned Inno
  Setup on CI.
- Mouse selection (#112-#114): drags start at the press point; double-click
  selects the word, whitespace or punctuation run under the pointer,
  triple-click the line; right-click menu with Cut/Copy/Paste/Select All.
- Environment: macOS 27.2.1 arm64 (Apple M5), Rust 1.100.0 via rustup,
  git 2.54, gh 2.101 authenticated.
- Repository: github.com/Zanttux/text3 (public, MPL-2.0). Commits use the
  owner's GitHub noreply address.
- Workspace at 0.0.1: `text3-core`, `text3-io`, `text3-i18n`.
  First vertical slice (open UTF-8 file → edit → undo → atomic save →
  reopen → bytes verified) passes as an automated test.
- Checks on this machine (2026-11-26): `cargo fmt --check` clean;
  `cargo clippy --workspace --all-targets --locked -D warnings` clean;
  `cargo test --workspace --locked` 233 passed, 0 failed; `cargo deny
  --locked check` clean.
- Multi-cursor selections and grapheme-aware editing commands.
- First egui editor window (`cargo run -p text3-app -- file`). Verified
  by hand on macOS with synthetic keystrokes: typing, Backspace, arrows,
  Enter (inserts the file's CRLF), Cmd+S writes the expected bytes; close
  with unsaved changes prompts; Save / Don't Save / Cancel each behave
  correctly; dialog buttons are reachable through the macOS accessibility
  tree; Finnish UI renders.
- Fresh-context review of the IO and core crates: no silent data loss
  found; five gaps fixed (ADR 0002). Hard-linked files are saved in place
  behind a backup on Unix (2026-11-26); Windows still splits hard links.
- CI passes on ubuntu-latest, windows-latest and macos-latest
  (run 45646960690).
- GUI spike (GPUI vs egui) recorded in docs/adr/0001-gui-toolkit.md.
- Runtime dependency licenses (2026-11-25): 405 crates, none copyleft-only;
  two are dual-licensed with a GPL/LGPL option and are used under their
  permissive option. Since 2026-11-26 CI runs cargo-deny (licenses
  allow-list, RustSec advisories, sources; deny.toml) and generates the
  third-party notices (479 crates, all with license text).

## Requirement evidence
| ID | State | Evidence |
|---|---|---|
| E01 | Partial | Round-trip and conflict tests in `crates/text3-io/tests/file_lifecycle.rs` |
| E03 | Partial | Undo/redo, grouped transactions, property test, indent/outdent of selected lines (Tab/Shift+Tab), toggle line comment, multi-cursor editing created by Alt+click, Add Cursor Above/Below (keyboard) and Alt+drag rectangular selection; Esc collapses. Select Next Occurrence (Cmd/Ctrl+D) and Skip to Next Occurrence (Cmd/Ctrl+Shift+D). Keyboard rectangles use Ctrl+Alt+Shift+Arrow (Control+Option+Shift on macOS), preserving Shift+Alt line duplication; virtual space past line ends remains unimplemented. |
| E12 | Partial | Grapheme-cluster navigation and deletion; editor exposes the caret line, caret and selection to AccessKit (checked via the macOS accessibility API: AXValue and AXSelectedText follow the caret); high-contrast appearance; every command reachable by keyboard (menus, palette). Newer views (2026-11-27, checked via the macOS accessibility API, see ACCEPTANCE): CSV grid as AXTable with named cells and the focused cell following the selection; JSON/XML/YAML trees as AXOutline rows with name, value, level and expanded state; named split panes; Mermaid diagrams as images with a summary and the source; named prompts, shortcut buttons and search field; live status and import messages; Shift+F10/Menu opens grid and tree menus; focus returns after menus, inline editors and palette commands. Focus order (2026-11-27, AX API and keyboard only, see ACCEPTANCE): F6/Shift+F6 cycle tab strip → find bar → outline → each pane → folder search → status bar; Tab/Shift+Tab follow the same order at region edges (the editor keeps Tab for indentation; F6, Escape or Ctrl+Tab leave it); Escape from the tab strip or status bar returns to the document; tabs and Settings sections are tab lists with selected state, arrow keys move between Settings sections; status-bar encoding, line ending and indentation are buttons. Not yet: tested with VoiceOver speech by a person, NVDA/Orca, IME composition by a person; focus order checked on macOS only; preview paragraphs with links and the find/folder search fields have no accessible names; row/column indices, level and expanded state reach macOS only through the names (AccessKit's macOS adapter does not map them) |
| E04 | Partial | Find/replace in the current tab: literal, regex, case, whole word, highlight, count, replace all as one undo. Replace All shows a preview (count, changed lines before/after, first 200) and applies only on confirmation, refusing if the document changed meanwhile. Search across files: see E15. Searches in documents over 1 M chars run in the background and are cancelled by newer ones (147 MB file stays responsive). |
| E08 | Partial | Source/split/preview, GFM blocks and inlines, front matter, caret-following preview, raw HTML inert, source bytes unchanged (hash checked). Links: web with confirmation, local files, anchors, unsafe schemes blocked. Local images inside the document folder (limits enforced; remote never fetched). Go to Heading (filterable heading list). Fenced code blocks coloured by language (39 languages and common aliases, blocks up to 64 KB, parsed once per block). Outline side panel (View › Outline: heading tree, current section highlighted, click to jump). Images outside the document folder are shown only after the user allows that folder (per session, button next to the image). Mermaid: flowchart/graph subset drawn natively in the preview (layered layout, theme colours, scaled to fit; no JS, network or link opening; D26), including subgraphs nested up to 3 deep (titled frames that never overlap non-members, tested on generated charts), links to subgraph frames, `<-->`/`--o`/`--x` ends and hexagon, cylinder, parallelogram, trapezoid and double-circle nodes; `sequenceDiagram` with participants/actors, eight message arrows, self-messages, notes, autonumber, activations and loop/alt/opt/par/critical/break/rect frames. `stateDiagram`/`stateDiagram-v2` (states, descriptions, `[*]` start/end per scope, composite states nested 3 deep as frames, choice/fork/join, notes left/right incl. multi-line, `--` concurrent regions as dashed frames, `direction`) and `classDiagram` (attribute/method compartments, static/abstract, generics `~T~` → `<T>`, annotations, all eight relationship kinds with ends on either side, cardinalities, labels, namespace frames, notes) laid out with the flowchart layered layout. Other diagram types and unsupported syntax show the source with a note. Not yet: gantt, pie, ER, journey and other Mermaid diagram types; notes are placed by the layout (a layer before/after their state), not strictly beside it |
| E10 | Partial | Two-tab side-by-side line diff (time-bounded), apply hunk in either direction as one undo, stale-revision check. Compare with the saved file, the clipboard or any file chosen in a file dialog (read-only right side; encoding detected as on open). Intraline highlight of changed characters (pairs with at least 40 % in common, lines up to 2 000 chars). Ignore whitespace option (lines differing only in spaces, tabs or line endings count as equal; applying a hunk still copies exact bytes). From the command line: `text3 --diff LEFT RIGHT` opens both and compares them (both sides editable) |
| E15 | Partial | Search across a folder (background, cancellable, bounded), results open at the match. Keyboard macros: record/stop, play at the cursor, each run one undo step (grouped undo in core); mouse placement not recorded. Play Macro Multiple Times (1–10 000 runs, one undo step). Replace in Files from the folder search results: confirmation first; open files are changed in their tab (undoable, not saved); other files are reloaded, their old bytes copied to local history, saved with the external-change check, encoding/BOM/line endings kept; disabled when results hit a limit. Saved, named macros: Tools → Save Macro… names the last recording (same name replaces), Play Saved Macro… and Delete Saved Macro… pick by name from a filtered list (also in the command palette); playing is one undo step. Stored in `macros` beside the settings (versioned line format, `TEXT3_CONFIG_DIR`/portable mode honoured, atomic write); malformed macros are skipped, caps of 100 macros, 10 000 steps and 1 MiB. |
| E13 | Partial | Log viewer: background indexing and filtering (cancellable), follow/tail, truncation detection, auto-open at 256 MB, level colours, Go to Line. Encoding detected from the first 64 KiB: UTF-16 LE/BE (BOM or zero-byte pattern; line starts indexed per 2-byte unit), UTF-8, or an ASCII-compatible legacy encoding (shown in the header; display and filter decode with it). Tested on macOS with a 302 MB file, a windows-1251 log and a UTF-16 LE log |
| E14 | Done | Local history: copy per save (50 versions / 30 days / 10 MB cap, owner-only files), list, open, restore as one undo step, disable, purge. Tested on macOS |
| L10n | Partial | 26 UI languages (en-US canonical; fi-FI draft; 24 machine translations by Claude awaiting native review). Every message formats in every locale (test). RTL languages not shipped |
| E05 | Partial | UTF-8, UTF-8 BOM, UTF-16 LE/BE BOM, 17 legacy encodings by explicit choice (exact round trip enforced), explicit encoding and LF/CRLF conversion. UTF-16 LE/BE without BOM detected (zero-byte pattern, exact decode) and opened directly; legacy encodings suggested by chardetng in the picker (user confirms, exact round trip still required). Files over 16 MB: guessed from the first 64 KiB, the open still verifies the whole file. ASCII-only UTF-16 without a BOM (which is also valid UTF-8 with NULs) is recognised on open |
| E09 | Partial | JSON validate/format/minify preserving lexemes; editable JSON tree (inline value edit, key rename, add after/inside, delete; each one minimal undoable edit from exact char spans that keeps formatting, CRLF, escapes and number lexemes, result re-validated; off for read-only files); editable XML tree (inline attribute value, element text (CDATA kept when possible) and element/attribute rename (XML Name rules, start and end tag in one undo step), add attribute/child/sibling, delete element or attribute; each change touches only that node's characters, keeps quotes, entity and character references, comments, declaration, CRLF and indentation, copies sibling layout, and is refused unless the result parses (as strictly as the source did); entities never expanded; off for read-only files); editable YAML tree (inline scalar value edit, key rename, add after/inside (`key: null` / `- null` at the same indentation and line ending), delete block entries/items with their lines; spans from saphyr-parser markers plus a quote scanner, each change touches only that node's characters and is refused unless re-parsing gives exactly the expected tree; quote style kept, strings stay strings (YAML 1.1 booleans/null/numbers quoted), comments/CRLF/indentation kept; flow collections, anchored/tagged scalars, aliases, block scalars, complex keys and later documents read-only with the reason shown; property-tested on random block documents; off for read-only files; no alias expansion, node cap, iterative builders; tested against billion-laughs inputs); CSV/TSV grid with delimiter detection and inline cell editing (each edit replaces only that field's source characters as one undo step; insert/delete row; quoting kept or added only when needed; off for read-only files and unterminated quotes). Validate XML/YAML (well-formedness, caret to the error). Format XML (re-indents element-only content; mixed content, CDATA, comments and tags kept byte for byte). Not yet: YAML formatting, editing YAML flow collections, block scalars, anchors/tags and later documents in the tree, schema validation, moving JSON/XML tree nodes or replacing a whole object/array in place, editing XML comments and processing instructions, namespace-prefix checks, CSV column insert/delete |
| E02 | Partial | Tabs, close/reopen, keyboard switching, dirty markers, per-tab recovery, drag reorder, pin (kept in front, saved in session), tab context menu. Split editor: up to four panes (Split Right / Split Down; the first split sets the direction, a split the other way nests one level inside the focused column or row), Close Pane, Focus Next/Previous Pane; focus follows interaction, the same file may be shown in several panes (shared caret). Draggable dividers (min 120 pt where it fits, double-click resets that level to even, sizes renormalised on add/close); the split layout (direction, nesting, file per pane, focus, sizes) is saved in the session and restored, dropping panes whose file did not reopen. Move Tab Left/Right (Ctrl+Shift+Page Up/Down, Window menu; pinned and unpinned tabs stay in their groups). Each pane shows its tab's Markdown preview/structured view as the single area does. Not yet: deeper nesting |
| E07 | Partial | Highlighting for 39 languages: 29 with Tree-sitter, 10 large-grammar languages (SQL, Kotlin, Swift, Dart, Scala, Haskell, Elixir, Perl, Objective-C, Dockerfile) with a small table-driven lexer (keywords, strings, comments, numbers; bracket or do/end folds; no symbols) (PHP with the HTML around it, Lua, PowerShell and Markdown source with headings, inline code and fenced code in its language added; SQL and Swift grammars would add about 13 MB and 4 MB, hence the lexer), background worker with cancellation and incremental updates (the tree is re-parsed where an edit touched it; embedded languages — HTML scripts and styles, Markdown inline text and fences, the HTML around PHP, JavaScript tagged templates — are kept as layer trees, injections are looked for again only where the enclosing tree changed and a layer is re-parsed only when an edit reaches it; only the changed lines are re-highlighted, merged over the layers like `tree_sitter_highlight`; a fresh analysis settles the result after a 300 ms pause and the incremental state is kept when they agree; 500 KB Markdown 15 ms, HTML 3 ms, PHP 6 ms per keystroke), line numbers, syntax-aware folding from the Tree-sitter tree (indentation folding as fallback), keyboard navigation, light/dark/system/high-contrast themes, zoom. Not yet: incremental folds (collected from the whole tree, about 4 ms for 500 KB Markdown), combined injections (the HTML of a PHP file) re-parsed as one layer on each edit, symbols and injected languages for the lexed languages |
| E11 | Done for v1 scope | Menus with standard shortcuts (logical keys on macOS), command palette with fuzzy search, configurable shortcuts with conflict handling, Notepad++ preset, import of a Notepad++ shortcuts.xml (31 menu commands and 9 Scintilla commands mapped; macros, run and plugin commands skipped). Import parsing tested with sample files; Windows file dialog not hand-checked |
| E06 | Partial | Hot exit (2026-11-27, Settings › General "Remember unsaved changes on exit", default on): quit writes every unsaved tab to the recovery folder synchronously (per-tab atomic write, fsynced; since #603 every tab is sent to its writer first and all are waited for against one 10 s deadline), records untitled tabs, carets, pins and split in the session, and restores them unsaved at the next start; a file changed on disk since opens the external-change dialog (snapshots now record the base length/FNV-1a hash/mtime), a missing file keeps its tab and Save recreates it; tabs over the snapshot cap (4 GiB − 1 MiB) or with an unwritable recovery folder fall back to the prompt. `on_exit` covers Dock quit and macOS logout/shutdown without prompts. Windows log-off, restart and shutdown never reached `on_exit` (winit 0.30 leaves `WM_ENDSESSION` to the default procedure); since #603 the main window's procedure runs the same exit work (hot exit, session, flush, local-history wait) inside `WM_ENDSESSION`, every wait within 4 s in all, local history's 2 s floor included (a normal quit: hot exit within 10 s, local history within 10 s from the start of the exit and at least 2 s after the rest, #596), with the shutdown screen showing "Keeping unsaved changes for the next start" meanwhile; skipped (checkpoints apply) if the session ends while a native file dialog is open. When an installer closes Text³ through the Restart Manager (`ENDSESSION_CLOSEAPP`, the process is not ended): with hot exit on, the same work, then the window closes without asking (a tab hot exit could not keep is asked about first) and the owner file is removed only on the real exit; with hot exit off, the usual quit prompts. Since #604 an in-app quit waits for these writes with the window drawing (status line after 300 ms, tabs read-only, a second Quit skips only a pending local-history copy), and quits from outside hide the window before waiting (Windows, macOS; X11 and Wayland since #616: `on_exit` unmaps it, through XCB on X11 and with a null buffer on Wayland). Hot exit restores its tabs even with session restore off (then clean files are not reopened). Two instances: each holds an owner file in the recovery folder (refreshed every 5 s on a thread, removed on exit; stale after 30 s) and snapshots record their owner, so a starting instance leaves a running one's snapshots alone; a restored snapshot is copied under a new id and the original removed only if unchanged since it was read (simultaneous starts after a crash may both restore it: a duplicate tab, never a loss). The last instance to quit writes the session; other instances' kept tabs still return, after it. A quit attempt that ends without quitting (cancelled Save As, conflict) carries no state into the next one; tabs are skipped only if kept at their current revision, and `on_exit` writes any unkept edits as a backstop. Known limits: Scroll position is not stored; the caret is scrolled into view. Since #616, SIGTERM and SIGHUP (a session or service stop, the terminal going away; Linux and macOS), and since #628 SIGINT (Ctrl+C in that terminal), are an outside quit: the window is hidden (on X11 by the signal's frame; on X11 and Wayland `on_exit` unmaps it before waiting), then on_exit keeps unsaved text, records the session and waits for local history; a second SIGTERM or Ctrl+C ends Text³ at once (SIGHUP is absorbed: closing a terminal sends two, and standard output and error are pointed at /dev/null after it); signals ignored at start (`nohup`) stay ignored. With hot exit off, unsaved tabs are still kept as recovery snapshots without asking (the session does not list them). A signal while a native file dialog is open is handled once the dialog closes (the dialog runs its own loop). SIGKILL keeps only the periodic checkpoints (every 2 s). Verified on the Ubuntu VM under Xvfb: the window was unmapped 16 ms after `kill -TERM`, the process exited 0 about 50 ms later, and the next start restored the unsaved text. CI checks the Wayland unmap on headless weston and mutter (#656); a real GNOME or KDE session has not run it yet (checklist in TESTING.md). Hand check on macOS 2026-11-27: synthetic input and screen capture blocked in this session, so Cmd+Q was not driven; seeded hot-exit snapshots + session were kept on launch and the externally changed file was untouched; behaviour otherwise covered by headless tests. Unsaved-changes prompts; crash recovery per tab (kill -9 → relaunch restores text); session restore of open files and active tab. Disk-full and permission-denied saves verified on macOS (file unchanged, text kept, plain error; see ACCEPTANCE). Session restore can be turned off in Settings. Automated disk-full drill (`crates/text3-app/tests/disk_full.rs`, gated by `TEXT3_FULL_DIR`) passes locally on macOS (2 MB HFS+ image, 2026-11-26) and runs in CI on a 4 MiB tmpfs (Linux), 2 MiB HFS+ image (macOS) and 8 MiB NTFS VHD via diskpart (Windows); it passed on all three in CI on PR #141. It found and fixed: a failed in-place save of a hard-linked file left the file truncated (now restored in place, backup removed) and a half-written `macros.N.bak` |
| Others | Not started | |

Keyboard layouts (checked 2026-11-26, Finnish layout, macOS): native
menu shortcuts on punctuation keys are localised by macOS and work as
shown in the menu (Toggle Line Comment Cmd+´, Indent Cmd+Ä, Outdent
Cmd+Ö); Cmd+Shift+7 does not reach the window at all. Not verified: the
same shortcuts with in-window menus on Windows/Linux non-US layouts (they
match egui's logical key; may need per-layout defaults or rebinding in
Settings).

Known M1 limits: native menus only on macOS (Windows/Linux use in-window
menus); running the bare binary on macOS shows "text3" in the menu bar,
use `scripts/macos-bundle.sh` for the proper app name;
word wrap re-flows a whole document only when the width or folds change
(on a background thread above 2 M characters; edits update the rows in
place); visible lines are laid
out each frame (egui caches identical layouts; unwrapped lines over 4 096
characters are laid out only around the visible columns); dialog button
order follows macOS on all platforms; IME composition and VoiceOver
reading of document text not yet verified by a person.

Windows and Linux: automated tests and builds only (CI); the GUI has not
been run on them.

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
