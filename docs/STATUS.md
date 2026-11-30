# Status

Updated 2026-11-29. Version 0.2.2 (pre-alpha, M2 done; tagged v0.2.2, first release named Text³). Unsigned `nightly`
pre-release published automatically from main (D23).
M0 complete except trademark search. M1 and M2 done; next
are cross-platform verification and release readiness.

## Summary for the owner
- 0.1.0 published as an unsigned pre-release (installers and portable
  builds for Windows, macOS and Linux); nightly builds follow every
  change; website at https://zanttux.github.io/text3/.
- 102 pull requests merged; every one passed CI on Linux, Windows and
  macOS plus the dependency check. 513 automated tests pass. Reviews by
  fresh Claude agents and by Codex found and fixed several bugs (#74,
  #118).
- Text³ is a usable everyday editor on macOS: tabs and split view (with
  Markdown preview and data views in either pane), multiple cursors,
  rectangular selection, macros, word wrap, syntax-aware folding,
  find/replace with preview, Replace in Files, Markdown preview with an
  outline, data views (JSON/XML/YAML/CSV), comparison, local history,
  crash recovery, a log viewer for huge files, themes, Finder/Explorer/
  Linux "Open With", 39 highlighted languages, 26 UI languages (24
  machine-translated, accepted for now per D24).
- Robustness checked by stress tests: 147 MB file, 2.7 MB single line,
  full disk, missing permissions, random binary data, deeply nested JSON.
- Not verified yet by a person: Windows and Linux at runtime (owner
  testing Windows now: #95 flicker, re-run installer for #115), screen
  readers and IME input.
- Waiting on the owner: Windows test results (#95), the GitHub Sponsors
  page going public (#93), code-signing certificates and store accounts
  (#79).

## Done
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
  contrast), Settings › Editor › Spelling language. Edit › Spelling is a
  submenu because Edit is at its 20-item cap (G1 asked for flat Edit
  items). G1 designer review: approve with changes; done: engines, F7 /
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
- Goto Anything (ROADMAP gap, Should): Edit › Go to Anything…, Cmd/Ctrl+P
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
| E06 | Partial | Hot exit (2026-11-27, Settings › General "Remember unsaved changes on exit", default on): quit writes every unsaved tab to the recovery folder synchronously (per-tab atomic write, fsynced, 10 s limit per tab), records untitled tabs, carets, pins and split in the session, and restores them unsaved at the next start; a file changed on disk since opens the external-change dialog (snapshots now record the base length/FNV-1a hash/mtime), a missing file keeps its tab and Save recreates it; tabs over the snapshot cap (4 GiB − 1 MiB) or with an unwritable recovery folder fall back to the prompt. `on_exit` covers logout/shutdown/Dock quit without prompts. Hot exit restores its tabs even with session restore off (then clean files are not reopened). Two instances: each holds an owner file in the recovery folder (refreshed every 5 s on a thread, removed on exit; stale after 30 s) and snapshots record their owner, so a starting instance leaves a running one's snapshots alone; a restored snapshot is copied under a new id and the original removed only if unchanged since it was read (simultaneous starts after a crash may both restore it: a duplicate tab, never a loss). The last instance to quit writes the session; other instances' kept tabs still return, after it. A quit attempt that ends without quitting (cancelled Save As, conflict) carries no state into the next one; tabs are skipped only if kept at their current revision, and `on_exit` writes any unkept edits as a backstop. Known limits: Scroll position is not stored; the caret is scrolled into view. SIGTERM is not handled (periodic checkpoints apply). Hand check on macOS 2026-11-27: synthetic input and screen capture blocked in this session, so Cmd+Q was not driven; seeded hot-exit snapshots + session were kept on launch and the externally changed file was untouched; behaviour otherwise covered by headless tests. Unsaved-changes prompts; crash recovery per tab (kill -9 → relaunch restores text); session restore of open files and active tab. Disk-full and permission-denied saves verified on macOS (file unchanged, text kept, plain error; see ACCEPTANCE). Session restore can be turned off in Settings. Automated disk-full drill (`crates/text3-app/tests/disk_full.rs`, gated by `TEXT3_FULL_DIR`) passes locally on macOS (2 MB HFS+ image, 2026-11-26) and runs in CI on a 4 MiB tmpfs (Linux), 2 MiB HFS+ image (macOS) and 8 MiB NTFS VHD via diskpart (Windows); it passed on all three in CI on PR #141. It found and fixed: a failed in-place save of a hard-linked file left the file truncated (now restored in place, backup removed) and a half-written `macros.N.bak` |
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
- Final visual sign-off of the traced artwork and icons (D27); the
  repository is already renamed to Zanttux/text3.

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
