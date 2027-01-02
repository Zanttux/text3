# Architecture
## Stack
Rust stable, Cargo workspace. GUI: egui/eframe recommended, GPUI alternative (docs/adr/0001-gui-toolkit.md). Ropey or equivalent rope buffer; Tree-sitter incremental parsing; Comrak Markdown AST; encoding_rs plus explicit UTF-16 handling; regex and optional bounded advanced engine; similar diff; notify watcher; serde/TOML settings; SQLite or atomic journal for recovery. Avoid redundant text shaping stack if GUI supplies it. No dependency is approved merely by listing it.

## Workspace
Implemented: `text3-core`, `text3-io`, `text3-i18n`, `text3-tools`
(pure transformations, no dependencies beyond thiserror), `text3-macacl`
(macOS access control list calls for `text3-io`'s saves; empty elsewhere;
audited `unsafe` as ADR 0003), `text3-markdown`
(comrak, BSD-2-Clause), `text3-language`
(Tree-sitter grammars, MIT-licensed), `text3-app`
(GUI-independent `Editor` state in the library; egui shell, editor view
and theme in the `text3` binary), `text3-sandbox` (runs a WASM text
command; tinywasm; linked only with the app's `extension-code` feature, which
is off by default, ADR 0007) (see
docs/adr/0002-workspace-and-first-slice.md). The rest are planned and are
added when a slice needs them.
- text3-core: document IDs, rope, byte/character/grapheme mappings, transactions, undo, selections; no GUI/network.
- text3-io: encoding, newline preservation, file identity, atomic save, watcher, recovery.
- text3-macacl: the system calls for macOS access control lists; no other logic.
- text3-i18n: Fluent resources, locale negotiation, fallback.
- text3-language: syntax grammars, incremental parsing, cancellation.
- text3-tools: pure transformations, diff, CSV/JSON/XML/YAML adapters.
- text3-markdown: AST, preview model, source mapping, safe links.
- text3-sandbox: extension commands in WebAssembly with limits; no GUI, files or network.
- text3-app: commands, state, settings, task orchestration.
- text3-ui: rendering, accessibility, platform adapters.
- text3-cli: open paths, diff, new instance; later tail.

## Spell check
Engines from the system, nothing bundled (`text3_app::spell`):
macOS NSSpellChecker through audited shims in text3-platform (main thread
only: the shell checks visible lines in batches with a 4 ms budget per
frame); Linux Hunspell `.aff`/`.dic` files in /usr/share/hunspell or
/usr/share/myspell, read by the pure-Rust `spellbook` crate (MPL-2.0) on a
background thread; Windows ISpellChecker (COM) is planned. A Flatpak
sees the system's dictionaries under /run/host/usr/share, and only with the
`host-os` permission. The engine is loaded only once a checked tab is shown,
after start-up; answers are cached per word.

## Invariants
Document revision increases on edits. Every mutation is a transaction with inverse or undo snapshot. Background tasks receive immutable snapshots and revision IDs; stale results discarded. UI thread never performs unbounded disk I/O or parsing. Use bounded queues and cancellation. Explicit byte/char/grapheme coordinate types; no unchecked indexing. Source text remains authoritative for every Smart View.

## File lifecycle
Read raw bytes, detect BOM and encoding, prompt on ambiguity or invalid sequences; never silently lossy decode and save. Retain original newline representation. Track file identity, metadata and content fingerprint; check external changes before save. Write temporary file in same directory, flush, atomically replace using platform-appropriate APIs, preserve permissions where feasible; handle symlinks and replacement failures explicitly. Document durability limits per OS. On conflict offer reload, diff, save copy, or explicit overwrite. Never mark clean before successful save.

## Recovery
Persist journal/snapshots atomically with versioned schema and checksums; recover unnamed and dirty buffers, distinguish disk and recovered versions. Debounce with bounded maximum interval (proposed 2s); expose last recovery status. Handle corrupt journal, full disk and permission failure. Local recovery may contain sensitive data: user-controlled location, purge and disable options; never claim encryption unless implemented.

## GUI spike gate
Implement same small editor in GPUI and one fallback: typing, selection, clipboard, IME, Unicode, screen reader, 100k lines, tabs, dark/light, packaging. Record startup/RSS/input latency, build size, accessibility gaps, OS results, dependency licenses. Select only after human review. Native rendering does not imply native widgets. Do not reuse Zed editor code without license analysis.

## Code map
Where to look first; paths are under `crates/`, `A/` = `text3-app/src/`. Briefs
should link a row here instead of searching. A PR that moves or renames code
listed here updates this table (check a name with `grep -n "fn name" file`).

| Area | Files | Entry points |
| --- | --- | --- |
| Editor state, commands | `A/editor.rs` | `Editor`, `Command`, `Editor::apply_replacement`, `insert_at_cursors` |
| Edits, undo | `text3-core/src/transaction.rs`, `selection.rs`, `lines.rs` | `Transaction`, `Change`, `Selection`, `delete_line`, `move_line`, `toggle_comment` |
| Revision, line endings | `text3-core/src/document.rs` | `Revision`, `LineEnding::detect`, `LineEndingScan` |
| Wrap, rows, folding | `text3-core/src/wrap.rs`, `folding.rs` | `RowMap::build`, `RowMap::update`, `wrap_line`, `FoldMap` |
| Find / replace | `text3-core/src/search.rs`, `A/find.rs`, `A/filesearch.rs` | `Query`, `Matcher`, `Matcher::replace_all`, `find_all_cancellable` |
| Vim key mode (#930, slice 1, not wired) | `text3-core/src/vim.rs` | `Vim::feed`, `Key`, `Action`, `Mode` |
| Counts, status numbers | `text3-core/src/stats.rs`, `A/counts.rs` | `stats::document`, `stats::update`, `Count` |
| Load, save, encodings | `text3-io/src/file.rs`, `encoding.rs` | `load`, `load_as`, `save`, `save_replacing`, `write_atomic`, `decode`, `encode`, `TextEncoding` |
| macOS access control lists (unsafe, audited) | `text3-macacl/src/lib.rs`, `text3-io/src/attrs.rs` | `Acl`, `create_private`, `Kept::give` |
| Save flow in the app | `A/editor.rs` | `Editor::open`, `open_as`, `save`, `save_as`, `save_overwrite`, `SaveOutcome` |
| Recovery, history | `text3-io/src/recovery.rs`, `history.rs`, `A/recovery.rs` | `RecoveryStore`, `Snapshot`, `HistoryStore::record_save` |
| Change marks, stage, discard | `text3-io/src/git.rs` (read-only), `gitindex.rs` (stage; the only place `git` is started), `text3-tools/src/changes.rs`, `A/gitmarks.rs`, `A/shell/changes.rs` | `Repo::file_at`, `changes`, `staged_text`, `discard_edit`, `gitindex::{read, write}`, `gitmarks::stage` |
| Huge / log files | `text3-io/src/logfile.rs`, `A/logview.rs` | `LineIndex`, `starts_in`, `detect` |
| Tabs, session, start-up | `A/workspace.rs`, `A/session.rs`, `A/main.rs` | `Workspace::startup`, `open_preloaded`, `Preload`, `main` |
| Syntax highlighting | `text3-language/src/lib.rs`, `incremental.rs`, `layers.rs`, `lexer.rs`, `A/syntax.rs` | `Lang::from_path`, `Syntax`, `Layer`, `SyntaxWorker::submit` |
| Large-file chunks | `text3-language/src/chunked.rs` | `Chunked`, `chunked_fresh`, `chunked_update`, `chunked_settle` |
| Folds, outline | `text3-language/src/folds.rs`, `symbols.rs` | `collect`, `markdown_fold_end` |
| User languages | `text3-language/src/user.rs`, `A/languages.rs`, `A/shell/user_languages.rs` | `UserLanguage`, `parse`, `detect` |
| Markdown model | `text3-markdown/src/lib.rs`, `reparse.rs` | `parse`, `outline`, `classify_link`, `reparse`, `Splice::apply` |
| Mermaid diagrams | `text3-markdown/src/mermaid.rs`, `mermaid/*.rs` | one file per diagram type |
| Markdown preview, edits | `A/preview.rs`, `A/mdparse.rs`, `text3-core/src/markdown_edit.rs` | `digest`, `Digest` |
| Markdown print/PDF | `A/shell/mdprint.rs` | `MdPrint` |
| Print / PDF export | `text3-core/src/print.rs`, `A/print.rs`, `A/shell/print.rs`, `text3-platform/src/print.rs`, `print/{macos,win,gtk}.rs` | `paginate`, `Layout`, `PrintSource`, `export_chosen`; ADR 0005 |
| Fonts, CJK | `A/fonts.rs`, `docs/FONTS.md` | `arrange`, `load_family`, `cjk_face`, `cjk_metrics`, `cjk_file` |
| Spell check | `A/spell.rs`, `A/shell/spelling.rs`, `A/wordlist.rs` | `spell::word`, `Engine`, `Personal`, `match_language` |
| Support window, store purchase (#1262) | `A/purchase.rs`, `A/shell/support_note.rs`, `text3-platform/src/store.rs`, `store/transaction.rs`, `store/macos.rs` (StoreKit), `store/addons.rs`, `store/windows.rs` (Windows.Services.Store) | `Purchase`, `open_support`, `connect_store`, `store::Store` |
| Status bar | `A/shell/status_bar.rs`, `A/barwidgets.rs` | `status_bar`, `status_chip`, `status_panel`, `count_summary` |
| Settings | `A/settings.rs`, `A/shell/settings_ui.rs`, `A/defaults.rs` | `Settings::load`, `save`, `encode`, `decode` |
| Menus, keys, palette | `A/menu.rs`, `A/keymap.rs`, `A/palette.rs`, `A/toolbar.rs`, `A/toolbarview.rs` | `MenuAction`, `chord_to_egui`, `apply_import` |
| Editor view, painting | `A/view.rs`, `A/theme.rs`, `A/themes.rs` | `view.rs` functions; `minimap_blocks` |
| Shell (window, frame loop) | `A/shell.rs` | `impl eframe::App for Shell` (`update`) |
| Shell: menu actions, enabled state | `A/shell/dispatch.rs`, `toolbar.rs`, `goto_palette.rs` | `Shell::dispatch`, `enabled`, `item_state` |
| Shell: tabs, panes, split | `A/shell/tab_bar.rs`, `panes.rs`, `compare.rs` | `tab_bar`, `split_area`, `compare_area` |
| Shell: window place, floating windows, closing tabs | `A/shell/window_place.rs`, `floating_windows.rs`, `tab_close.rs` | `fit_to_screen`, `track_window`, `one_floating_window`, `request_close_tab`, `proceed`, `reveal_path` |
| Shell: views of a tab | `A/shell/structured_view.rs`, `preview_pane.rs`, `syntax_jobs.rs` | `structured_area`, `preview_area`, `request_syntax` |
| Shell: files, quit, history | `A/shell/file_ops.rs`, `session.rs`, `history_ui.rs`, `updates.rs`, `macros.rs` | `save`, `open`, `request_quit`, `record_history` |
| Shell: dialogs, sidebar, look | `A/shell/dialogs.rs`, `sidebar.rs`, `chrome.rs`, `fonts.rs`, `fonts_glue.rs`, `pickers.rs` | `dialogs`, `sidebar_panel`, `apply_theme`, `UiFonts` |
| CSV / JSON / XML / YAML | `text3-tools/src/*.rs`, `A/structured.rs` | `GridState`, `GridAction`, `csv` |
| Smart Actions (Base64, URL, timestamp, UUID) | `text3-tools/src/convert.rs`, `A/shell.rs` `run_convert` | `convert_each` |
| Diff | `text3-tools/src/diff.rs`, `A/diffview.rs` | |
| Localization | `text3-i18n/src/lib.rs`, `locales/*/main.ftl` | `Localizer::new`, `get`, `format`, `build_bundle` |
| Match system on Linux (#1239) | `text3-platform/src/appearance.rs`, `appearance_bus.rs`, `A/appearance.rs`, `A/shell/appearance.rs` | `follow`, `Bus`, `load`, `start_system_appearance` |
| Platform shims (unsafe, audited) | `text3-platform/src/lib.rs`, `title_bar.rs`, `keyfast.rs`, `unmap.rs`, `drawables.rs`, `recent_documents.rs`, `signals.rs` | `warm_opengl`, `warm_keyboard_layout`, `repaint_caption`; ADR 0003 |
| macOS / Windows / Linux | `text3-platform/src/print/macos.rs`, `text3-platform/src/title_bar.rs`, `scripts/macos-bundle.sh`, `scripts/make-msix.py`, `scripts/package.py` | `cfg(target_os)` blocks inside each file |
| Benchmarks, comparison | `scripts/bench/{editors,workloads,compare,report,history,compose}.py`, `scripts/measure-startup.py`, `A/shell/frame_bench.rs`, `A/shell/preview_bench.rs`, `.github/workflows/editors.yml`, `docs/BENCHMARKS.md` | `editors.X11`, `editors.Win32`, `editors.Mac` |
| Checks, release | `scripts/check.sh`, `scripts/collate-changes.py`, `changelog.d/`, `docs/QUALITY_GATES.md`, `docs/RELEASE.md` | |
