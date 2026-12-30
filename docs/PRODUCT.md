# Product requirements
## Mission
Text³ is a product, not a separate research program. One editor for everyday text, code, configuration, Markdown and logs. File-first, not project-first. Plain text opens immediately; richer views are optional and reversible. No IDE, notebook database or collaboration platform in v1.

## Users
Windows power users, developers switching platforms, sysadmins, technical writers and casual scratchpad users. Core jobs: open/edit/save, recover scratch notes, search many files, inspect structured text, read Markdown, compare files.

## Requirements and acceptance
| ID | Priority | Requirement / acceptance |
|---|---|---|
| E01 | P0 | New/open/save/save as; round-trip unchanged supported files byte-for-byte |
| E02 | P0 | Tabs, reorder, pin, close/reopen, split editor; dirty indicators |
| E03 | P0 | Undo/redo, multi-cursor, rectangular selection, clipboard, indent, line operations |
| E04 | P0 | Literal/regex search, replace, whole word, case, preview replace-all, cancel |
| E05 | P0 | UTF-8/BOM, UTF-16 LE/BE, common legacy encodings; explicit conversion; preserve LF/CRLF and mixed endings |
| E06 | P0 | Session restore including unnamed buffers; crash recovery and disk-full handling |
| E07 | P0 | Syntax highlighting, line numbers, folding, themes, zoom, keyboard navigation |
| E08 | P0 | Markdown source/split/preview, GFM, Mermaid offline, outline |
| E09 | P0 | JSON validate/format/minify, tree view; XML/YAML safe inspection; CSV grid |
| E10 | P0 | Side-by-side diff, apply selected changes as undoable edits |
| E11 | P0 | Command palette, configurable shortcuts, familiar Notepad++ preset |
| E12 | P0 | Accessible menus, focus, high contrast, IME, Unicode graphemes |
| E13 | P1 | Large log viewer, tail, filters, cancellation |
| E14 | P1 | Local history with retention and explicit purge |
| E15 | P1 | Macro recording, replay, search across directories |
| E16 | P2 | Optional local/BYOK AI, WASM extensions, hex viewer, rich Markdown editing |

P0 means stable v1 scope, not first prototype. P1 follows stable unless human reprioritizes. All features remain free. Default UI has tabs, editor, menu, status bar; no permanent AI/sidebar clutter. Settings include restore behavior, privacy, font, tab width, encoding, theme, keymap. No destructive operation without preview/confirmation where appropriate.

## Competitor feature map (2026-12)
Status column refreshed 2026-12-25 for what has shipped since (completion, Git change marks, user-defined languages); the speed figures and sources date from the check on 2026-12-03.

Checked 2026-12-03 (#357; replaces the top-3 map of 2026-11-27, #152). Text³ status is **Yes**, **Partly** or **No**, checked against CHANGELOG.md (0.2.4 and merged changes), docs/ROADMAP.md and `locales/en-US/main.ftl`. Speed and memory figures are from docs/PERFORMANCE.md (the owner's Windows PC since 2026-12-04, earlier #306) and, for the Windows 11 ARM64 VM, bench/results/2026-11-30-editors-windows-vm.json, with the machine named; nothing here is a measured claim unless a number and machine are given. Review-site pages (G2, Capterra) and some news sites block automated reading and were seen only through search summaries; that is marked "via search summary". Web pages were read as data.

**Choice of the five.** Popularity evidence for a text editor on Windows, macOS and Linux:

| Editor | Stack Overflow survey, "IDE" question, all respondents | Package installs | Preinstalled |
|---|---|---|---|
| Visual Studio Code | 2026: 70.9 % (#1) [S2]; 2025: 75.9 % [S1] | Homebrew 515,808 (365 days, #6 of 32,175 casks) [S4]; Chocolatey `vscode` 10.42 M + `vscode.install` 10.52 M [S5]; Flathub 4.52 M [S6] | No |
| Notepad++ | 2026: 27.8 % (#2) [S2]; 2025: 27.4 % [S1] | Chocolatey `notepadplusplus` 22.04 M + `notepadplusplus.install` 48.37 M [S5] | No |
| Windows Notepad | not in the survey | — | Windows (about 1.4 billion monthly active devices [S3]) |
| TextEdit | not in the survey | — | every Mac; no usage figure found |
| Sublime Text | 2026: 9.8 % (#14) [S2]; 2025: 10.5 % [S1] | Homebrew 60,634 [S4]; Chocolatey `sublimetext3` 0.66 M + `sublimetext4` 0.14 M [S5]; Flathub 405,091 [S6] | No |

All five appear in the README scoreboard and docs/PERFORMANCE.md. VS Code was left out of the 2026-11 map as an IDE-style editor; it is in now because it is by far the most used editor on every measure above, so it is what most people would compare Text³ with. Its IDE features (debugger, terminal) stay outside Text³'s mission and are marked "by design". Notepad and TextEdit rank on install base, not on any preference poll, so "most liked" rests on reviews and documentation for them. Close to the cut: **Zed** is now ahead of Sublime Text in the 2026 survey (11.4 %) and on Homebrew (131,157) [S2][S4], but it is a code editor built around AI and collaboration, closer to VS Code's role; Sublime Text stays as the notepad-style GUI editor most like Text³. **GNOME Text Editor** (Flathub 597,389 [S6], plus the copies preinstalled as GNOME's default editor) and Kate, Geany and gedit are Linux-only and are compared in docs/PERFORMANCE.md. Vim, Neovim and Nano are terminal editors; Visual Studio, IntelliJ and Cursor are IDEs.

### Notepad++
| # | Liked feature (evidence) | Text³ |
|---|---|---|
| 1 | Lightweight, fast, free and open source [S7][S8] | Partly — free and open source. Owner's Windows 11 x64 PC with a graphics card (2026-12-28, 0.2.7): start 293 ms, 2nd of 5, against 356 ms; working set at start 91.5 MiB against 60.1 MiB; 100 MB ready 309 ms against 623 ms; typing into 10 MB 15 ms against 182 ms. Windows 11 ARM64 VM without a GPU driver (2026-11-30, bench/results/2026-11-30-editors-windows-vm.json): window 294 ms against 258 ms, 100 MB file ready 924 ms against 442 ms, typing 55 ms against 45 ms; working set with the 100 MB file 208 MiB against 264 MiB |
| 2 | Highlighting and folding for about 90 languages, plus user-defined languages (405 in the community collection) [S7][S12] | Partly — 39 languages with folding, plus user-defined languages from `.language` files (#467) |
| 3 | Regex find/replace, Find in Files, bookmarks [S7] | Yes — regex, whole word, case, preview before Replace All, Find in Folder, Replace in Files, line bookmarks with Notepad++'s keys |
| 4 | Unsaved tabs survive a restart without prompting [S9] | Yes — hot exit, on by default, untitled tabs included |
| 5 | Plugin ecosystem (Plugins Admin; NppExec and JSON Viewer about 22 k and 21 k Softpedia downloads) [S10] | No (#464; ADR 0007 accepted, D58) |
| 6 | The popular plugins' jobs: Compare, JSON Viewer, XML Tools [S10][S11] | Yes, built in (comparison, JSON/XML/YAML validate and trees) |
| 7 | Column mode, multi-caret, Column Editor [S11] | Yes — column selection, multiple cursors, Insert Text or Numbers |
| 8 | Auto-completion (words, functions, call tips), auto-closing brackets [S12] | Partly — word and keyword completion since 0.2.5 (#465); no call tips |

Also liked and present: macro recording (Text³ has it: Tools › Macros), encoding detection and conversion [S7][S8].

### Sublime Text
| # | Liked feature (evidence) | Text³ |
|---|---|---|
| 1 | Instant start-up, low resource use [S13][S14] | Partly — owner's Windows 11 x64 PC (2026-12-28, 0.2.7): start 293 ms against 207 ms (Text³ 2nd of 5); typing into 10 MB 15.4 ms against 15.0 ms. Ubuntu 24.04 ARM64 VM without a GPU (2026-11-30): window 127 ms against 245 ms; typing 10 ms against 7.1 ms (Text³ paints in software there) |
| 2 | Large files [S13][S14] | Yes — same VM: 100 MB ready 520 ms against 2,566 ms, 286 MiB against 360 MiB; log viewer for files of any size |
| 3 | Multiple selections, Ctrl+D [S15] | Yes |
| 4 | Goto Anything (Ctrl+P: fuzzy file, @symbol, :line) and command palette [S15] | Yes — Cmd/Ctrl+T where Cmd/Ctrl+P prints (macOS, Windows; Ctrl+P on Linux until it prints) with `:line`, `file:line`, `@symbol`, `#text`; `.gitignore` is followed; no preview on highlight |
| 5 | Packages (Package Control 25.6 M installs; Emmet, LSP) [S16] | No (#464; ADR 0007 accepted, D58) |
| 6 | Hot exit [S15] | Yes |
| 7 | Folder sidebar (SideBarEnhancements 3.0 M installs) [S16] | Yes — View › Show › Folder Sidebar |
| 8 | Completions; Git change marks in the gutter (Incremental Diff) [S17] | Yes — word completion (#465), Git change marks with Next/Previous Change (#466, #896), and Stage Change and Discard Change at the caret (#929) |

### Windows Notepad
| # | Liked feature (evidence) | Text³ |
|---|---|---|
| 1 | Always there, opens instantly, plain text [S18][S19] | Partly — not preinstalled. Owner's Windows 11 x64 PC (2026-12-28, 0.2.7): start 293 ms against 392 ms, 100 MB ready 309 ms against 20.0 s; typing 15.4 ms against 49.2 ms. Windows 11 ARM64 VM (2026-11-30, bench/results/2026-11-30-editors-windows-vm.json): window 294 ms against 374 ms, 100 MB ready 924 ms against 18.8 s; typing 55 ms against 33 ms |
| 2 | Tabs [S20] | Yes |
| 3 | Unsaved text kept across restarts [S20][S21] | Yes — hot exit |
| 4 | Dark theme following the system [S21] | Yes — plus light and dark high contrast |
| 5 | Spell check and autocorrect [S20] | Partly — spell check for prose with the macOS and Windows spell checkers and Hunspell dictionaries on Linux; no autocorrect |
| 6 | Character count in the status bar [S22] | Yes — characters and words for the document and the selection |
| 7 | Light Markdown formatting and tables; 2026 Insider builds add strikethrough and nested lists [S20][S28] | Partly — Edit › Markdown commands in source view and a preview; no formatted (rich) editing, no table commands |
| 8 | AI rewrite and summarise (divisive; criticised as bloat) [S18][S19][S28] | No, by design (optional local/BYOK only, E16) |

### Visual Studio Code
| # | Liked feature (evidence) | Text³ |
|---|---|---|
| 1 | Extensions (G2: about 95 reviews praise them; top Marketplace extensions 50–250 M installs) [S23][S24] | No (#464; ADR 0007 accepted, D58) |
| 2 | Language support and IntelliSense (Pylance 214 M installs; Capterra: language compatibility the most-praised point) [S23][S24] | Partly — 39 languages, user-defined languages, `@symbol` jumps, word completion (#465); no language servers |
| 3 | Built-in Git (G2: about 80 reviews; GitLens 54 M installs) [S23][S24] | Partly — change marks in the gutter, Next/Previous Change and Compare with Committed Version (#466, #896), plus Stage Change and Discard Change at the caret (#929); no commit or history |
| 4 | Free; "lightweight" (G2: about 65 reviews), while slowness with extensions and big folders is the main complaint [S24] | Yes — Apple M5 MacBook (2026-11-30): window 287 ms against 836 ms, 100 MB ready 566 ms against 4,300 ms, 243 MiB against 1,742 MiB; typing 22 ms against 19 ms. Windows VM: window 294 ms against 1,484 ms |
| 5 | Explorer, split editors, command palette, multiple cursors, minimap [S25] | Yes — all present; the folder sidebar creates, renames, moves and moves to the system Trash (#928); no drag and drop, copy or multi-select yet |
| 6 | Integrated terminal and debugger (Python Debugger 153 M installs) [S23][S25] | No, by design (not an IDE) |
| 7 | Remote development (Remote - SSH 39 M installs) [S23] | No — files on mounted network folders only |
| 8 | AI assistant (GitHub Copilot 75 M, Copilot Chat 80 M installs) [S23] | No, by design (E16) |

### TextEdit
| # | Liked feature (evidence) | Text³ |
|---|---|---|
| 1 | Always there, opens fast, small [S26] | Partly — Apple M5 MacBook (2026-11-30): window 287 ms against 300 ms, 100 MB ready 566 ms against 571 ms, typing 22 ms against 17 ms; memory 243 MiB against 168 MiB with the 100 MB file, 105 MiB against 69 MiB with a 4 KB file (2026-11-28) |
| 2 | Plain text and rich text in one app [S26][S29] | No, by design (plain text editor) |
| 3 | Opens and converts Word, OpenDocument, RTF and HTML [S26][S27] | No, by design |
| 4 | Find and replace with patterns (tabs, returns, wildcards) [S27] | Yes — regular expressions |
| 5 | Spelling and grammar as you type, autocorrect, word completion [S26][S30] | Partly — spell check (macOS spell checker) and word completion (#465); no grammar or autocorrect |
| 6 | Autosave and Versions [S29] | Yes — hot exit keeps unsaved text, Local History keeps saved versions, and Save files automatically (off by default, #1138) writes the file on leaving it and after a pause |
| 7 | HTML editing and preview [S26] | Partly — HTML highlighting; preview for Markdown only |
| 8 | Printing with headers and footers [S26] | Yes — macOS, Windows and Linux (GTK 3): File › Print… (Cmd/Ctrl+P) with header, footer, line numbers and syntax colours in the system print dialog (#535, #536, #538), and File › Export as PDF… with the same options (#537, #538) |

### Gaps
Ranked by how many of the five have the feature, how strong the evidence is that users value it, and fit with Text³'s mission:

1. **Extensions** — the top-cited strength of Notepad++, Sublime Text and VS Code. ADR 0007 with its threat model is accepted (D58); next are the slices #941–#945 (#464).
2. **Completion while typing** — done for words and keywords (#465); brackets and call tips are not.
3. **Git change marks and Compare with Committed Version** — done (#466, #896, D55).
4. **User-defined syntax highlighting** — done (#467); Notepad++'s 90 languages against Text³'s 39 built in stays a gap.
5. **Print** — Notepad, Notepad++, TextEdit; widely documented, rarely praised, so last: #468. Done: macOS (#535), Windows (#536), Export as PDF (#537) and Linux (#538) (docs/adr/0005-printing.md); the owner verified macOS and Windows on 2026-12-25.

Not ranked: remote editing over SSH (VS Code; a network feature, against offline by default unless the owner asks), autocorrect and grammar, Goto Anything preview, Windows start-up on a real PC (#373). Out of scope by design: rich text and Word documents, terminal, debugger, built-in AI. Since the 2026-11 map Text³ gained hot exit, Goto Anything, character and word count, spell check (macOS and Windows spell checkers, Hunspell dictionaries on Linux), folder sidebar, Column Editor, bookmarks, minimap and Markdown formatting commands (docs/ROADMAP.md). Out of the box it has what none of the five has built in: editable JSON, XML and YAML trees and Mermaid diagrams in the Markdown preview; of the five, only VS Code also has a built-in comparison. Unchanged files save byte for byte; for speed and memory, see the per-machine numbers above.

Sources (accessed 2026-12-03 unless noted): [S1] https://survey.stackoverflow.co/2025/technology/ (2025-07) · [S2] https://survey.stackoverflow.co/2026/technology/data (2026-10; 13,193 respondents to the IDE question) · [S3] https://www.windowslatest.com/2025/07/01/microsoft-confirms-windows-11-did-not-lose-400-million-monthly-active-pcs (2025-07-01, accessed 2026-11-27) · [S4] https://formulae.brew.sh/analytics/cask-install/365d/ (2025-12-03 to 2026-12-03) · [S5] https://community.chocolatey.org/packages/notepadplusplus (and `notepadplusplus.install`, `vscode`, `vscode.install`, `sublimetext3`, `sublimetext4`): the `DownloadCount` field (all versions of the package) from https://community.chocolatey.org/api/v2/Packages() · [S6] https://flathub.org/api/v2/stats/com.visualstudio.code (and com.sublimetext.three, org.gnome.TextEditor; all-time installs) · [S7] https://www.g2.com/products/notepad/reviews (via search summary, 2026-11-27) · [S8] https://opensource.com/article/16/12/notepad-text-editor (2016) · [S9] https://community.notepad-plus-plus.org/post/32142 · [S10] https://www.softpedia.com/downloadTag/Notepad%2B%2B+plugin (2026-05), https://github.com/notepad-plus-plus/nppPluginList · [S11] https://www.capterra.com/p/185965/Notepad/reviews/ (via search summary, 2026-11-27) · [S12] https://npp-user-manual.org/docs/auto-completion/, https://npp-user-manual.org/docs/user-defined-language-system/, https://github.com/notepad-plus-plus/userDefinedLanguages (405 definitions) · [S13] https://forum.sublimetext.com/t/anyone-else-still-sticking-with-sublime-in-2026/78491 (2026-05) · [S14] https://dev.to/mindninjax/why-do-you-still-use-sublime-1o7l · [S15] https://www.sublimetext.com/, https://www.lynda.com/Sublime-Text-tutorials/Using-Goto-Anything-command/513594/566119-4.html, https://forum.sublimetext.com/t/hot-exit-as-default/1534 · [S16] https://packagecontrol.io/browse/popular (2026-11-27) · [S17] https://www.sublimetext.com/docs/completions.html, https://www.sublimetext.com/docs/incremental_diff.html · [S18] https://www.theregister.com/2025/05/23/microsoft_ai_notepad (2025-05-23) · [S19] https://www.windowscentral.com/software-apps/microsoft-adds-tables-and-more-ai-to-notepad-what-happened-to-the-app-we-loved (2025-11) · [S20] https://www.thurrott.com/books/windows-11-field-guide/334641/notepad-25h2 (2026-04-07) · [S21] https://www.ghacks.net/?p=201520 · [S22] https://www.bleepingcomputer.com/news/microsoft/windows-11-notepad-gets-a-built-in-character-counter-finally/ (2023-12) · [S23] https://marketplace.visualstudio.com/vscode (install counts read through the Marketplace query API) · [S24] https://www.g2.com/products/visual-studio-code/reviews, https://www.capterra.com/p/186634/Visual-Studio-Code/reviews/ (both via search summary) · [S25] https://code.visualstudio.com/docs/getstarted/userinterface · [S26] https://support.apple.com/guide/textedit/welcome/mac (macOS 27) · [S27] https://www.macworld.com/article/3030198/software/hurray-for-textedit-a-secret-powerhouse-of-rich-text.html (2016-02-07) · [S28] https://blogs.windows.com/windows-insider/2026/01/21/notepad-and-paint-updates-begin-rolling-out-to-windows-insiders/ (2026-01-21, via search summary) · [S29] https://en.wikipedia.org/wiki/TextEdit (Autosave and Versions since Mac OS X 10.7) · [S30] https://support.apple.com/guide/textedit/txted1063/mac (spelling and autocorrect settings)

## Competitor research 2026-12-25
Web search over more editors (VS Code, Sublime Text, Notepad++, Zed, Helix, Vim and Neovim, Kate, Windows Notepad); evidence for TextMate, BBEdit, CotEditor, Micro and Lapce was thin and is not used. Pages were read as data. Owner request 2026-12-25; findings became issues (D57).

**Most loved.** Speed and low memory (Sublime Text, Notepad++, Zed, Vim) [R1]; extensions (VS Code, Sublime Text, Notepad++) [R2]; language server and IntelliSense (VS Code, Kate, Helix) [R3]; working without configuration (Helix, Zed) [R4]; built-in Git (VS Code, Kate); modal editing (Vim, Neovim, Helix) [R5]; macro recording, the most requested VS Code feature with about 280 votes [R6] (Text³ has it).

**Top complaints.** Electron memory and start-up (VS Code); no VS Code extension compatibility (Zed) [R7]; downloads without consent (Zed's most-voted issue) [R8]; Copilot and AI bloat in Windows Notepad [R9]; dated look (Notepad++); licence and upgrade friction (Sublime Text 4) [R10]; no plugins (Helix); gaps in multi-window use (Zed).

**Gaps for Text³, ranked.**
1. Extensions: #464 (ADR 0007 accepted, D58).
2. Optional language servers, only through extensions (later, M8).
3. Folder sidebar file operations: done (#928, #953).
4. Git hunk stage and discard: done (#929, #950); Stage Change and Discard Change work at the caret (docs/wiki/Change-marks.md).
5. Optional Vim key mode, off by default: #930.
Also from the Smart Tools list: Base64, URL, UUID and timestamp actions (#926) and reusable pipelines (#927). Offline use, no account and no AI in the default UI already answer the top complaints.

Sources (accessed 2026-12-25): [R1] https://blog.logrocket.com/native-alternatives-vscode · [R2] https://zed.dev/compare/vscode · [R3] https://apps.kde.org/kate · [R4] https://makerstack.co/reviews/helix-review/ · [R5] https://dev.to/nikfp/i-moved-to-neovim-and-love-it-but-is-it-right-for-you-1ial · [R6] https://github.com/microsoft/vscode/issues?q=is%3Aissue+is%3Aopen+label%3Afeature-request+sort%3Areactions-%2B1-desc · [R7] https://dev.to/charudatta10/i-wanted-to-switch-to-zed-but-the-extension-ecosystem-pulled-me-back-to-vs-code-man · [R8] https://github.com/zed-industries/zed/issues?q=is%3Aissue+is%3Aopen+sort%3Areactions-%2B1-desc · [R9] https://www.windowscentral.com/microsoft/windows-11/microsoft-finally-begins-removing-copilot-from-notepad-on-windows-11-but-the-ai-still-persists · [R10] https://forum.sublimetext.com/t/after-recent-update-i-see-license-upgrade-required/57924?page=3

## Feature survey 2026-12-30
Owner request: compare the app with its competitors when the backlog runs low. The two maps above asked what people praise; this one asked which everyday commands of other editors Text³ lacks. Checked against the code, the strings and the guide, and the other editors' own manuals. All of these are small, need no network and fit the mission; the big gaps stay as they were (extensions with code #944, language servers later).

| Gap | Who has it | Issue |
|---|---|---|
| Invisible characters shown | Notepad++ [F1] | #1130 |
| Open at a line, wait until closed, standard input | Sublime Text [F2], VS Code [F3] | #1131 |
| Brackets and quotes closed, or put around a selection | Notepad++ [F4], VS Code [F5] | #1132 |
| Join lines; natural and case-blind sort | Notepad++ [F6], Kate [F7] | #1133 |
| Title, camel, snake, kebab and constant case | Notepad++ (some) [F6] | #1134 |
| Other places of the selected word marked | Notepad++ [F4] | #1135 |
| Column guide | Notepad++ [F4] | #1136 |
| `.gitignore` in Find in Folder and Go to Anything | named as a gap above | #1137 |
| Automatic save (optional) | VS Code [F5] | #1138 |
| Settings exported and imported | CotEditor 6.2 [F8] | #1139 |

Seen and not taken up: editing over SSH (CotEditor 7.2 [F9]; a network feature, the owner decides), images and formatted tables in Notepad [F10] (rich text, by design), a running external command or shell filter (never run by the editor), hex view (E16, later).

What it means for Text³: Notepad is criticised for growing beyond plain text [F10], and Notepad++'s update server was hijacked in 2025 [F11]. Text³'s answers exist and stay: no AI or account, updates off until turned on, release files with a build attestation; the macOS builds are signed and notarized, the Windows build is not yet.

Sources (accessed 2026-12-30): [F1] https://npp-user-manual.org/docs/views/ · [F2] https://www.sublimetext.com/docs/command_line.html · [F3] https://code.visualstudio.com/docs/configure/command-line · [F4] https://npp-user-manual.org/docs/preferences/ · [F5] https://code.visualstudio.com/docs/editing/codebasics · [F6] https://npp-user-manual.org/docs/editing/ · [F7] https://docs.kde.org/stable5/en/kate/katepart/advanced-editing-tools-edit.html · [F8] https://coteditor.com/releasenotes/6.2.0.en · [F9] https://borncity.com/news/coteditor-7-2-0-dateien-auf-servern-jetzt-direkt-ueber-ssh-bearbeiten/ (a news site; not checked against CotEditor's own notes) · [F10] https://www.techspot.com/news/111428-microsoft-adding-images-notepad-users-wondering-why.html · [F11] https://www.helpnetsecurity.com/2026/02/02/2025-notepad-supply-chain-compromise/
