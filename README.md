<p align="center">
  <img src="assets/brand/readme-banner.svg" alt="Text³: native, open-source text editor for everyday text, code and Markdown" width="880">
</p>

<p align="center">
  <a href="https://github.com/Zanttux/text3/releases/latest"><img src="https://img.shields.io/badge/Download-Windows-865410?style=for-the-badge&amp;labelColor=25251F" alt="Download Text³ for Windows"></a>
  <a href="https://github.com/Zanttux/text3/releases/latest"><img src="https://img.shields.io/badge/Download-macOS%20Apple%20silicon-865410?style=for-the-badge&amp;labelColor=25251F" alt="Download Text³ for macOS Apple silicon"></a>
  <a href="https://github.com/Zanttux/text3/releases/latest"><img src="https://img.shields.io/badge/Download-Linux-865410?style=for-the-badge&amp;labelColor=25251F" alt="Download Text³ for Linux"></a>
</p>
<p align="center">
  <a href="https://github.com/Zanttux/text3/actions/workflows/ci.yml"><img src="https://github.com/Zanttux/text3/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI on main"></a>
  <a href="https://github.com/Zanttux/text3/releases"><img src="https://img.shields.io/github/v/release/Zanttux/text3?include_prereleases&amp;sort=semver&amp;color=333333&amp;labelColor=333333" alt="Latest release, including pre-releases"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MPL--2.0-333333?labelColor=333333" alt="Licence: Mozilla Public License 2.0"></a>
  <a href="https://github.com/Zanttux/text3/stargazers"><img src="https://img.shields.io/github/stars/Zanttux/text3?style=flat&amp;color=333333&amp;labelColor=333333" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="https://text3.app/">Website</a> ·
  <a href="https://github.com/Zanttux/text3/wiki">User guide</a> ·
  <a href="#fast-and-light">Speed</a> ·
  <a href="#features">Features</a> ·
  <a href="#download">Download</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="docs/screenshots/demo.gif" alt="Text³ in use: opening a folder, going to a file by name, editing every occurrence at once, Markdown with a live preview, a CSV file as a grid and a filtered log" width="880">
</p>

# Text³

Text³ (“Text Cubed”) is a native, open-source text editor for everyday
text, code and Markdown, written in Rust for Windows, macOS and Linux. It
works offline, with no account, ads or telemetry, and every feature is free.

> **Status: pre-alpha.** Download the latest release,
> [0.2.7](https://github.com/Zanttux/text3/releases/tag/v0.2.7), or the
> [nightly build](https://github.com/Zanttux/text3/releases/tag/nightly)
> made automatically from every change. Tested by hand on macOS and
> Windows 11; Linux is built and tested in CI but not yet tried
> interactively. Builds: Windows x64 and Arm64, macOS Apple silicon and
> Intel, Linux x64 and Arm64. The Intel Mac, Windows Arm64 and Linux Arm64
> builds are made natively in CI and have not yet been tried by a person.

## Fast and light

Measured, not claimed: four of our eight tests, the same on every system,
with every editor that was measured, also where Text³ is not first. Its
lowest place in all eight is third, and fifth of 6 in a separate Linux
comparison on a real screen, drawn on the graphics chip (below). The Linux figures are of a build newer
than the 0.2.7 release (the nightly build has the same changes). Ranks,
machines and methods: [docs/PERFORMANCE.md](docs/PERFORMANCE.md#all-ranks).

<picture>
  <source media="(max-width: 600px)" srcset="docs/performance/readme-windows-phone.svg">
  <img src="docs/performance/readme-windows.svg" alt="Windows. Start-up: Text³ 293 ms, 2nd of 5. Open a 100 MB file: Text³ 309 ms, 1st of 5. Memory, small file: Text³ 92 MiB, 3rd of 5. Typing latency: Text³ 15.4 ms, 3rd of 5." width="880">
</picture>

<picture>
  <source media="(max-width: 600px)" srcset="docs/performance/readme-macos-phone.svg">
  <img src="docs/performance/readme-macos.svg" alt="macOS. Start-up: Text³ 296 ms, 1st of 4. Open a 100 MB file: Text³ 350 ms, 1st of 4. Memory, small file: Text³ 107 MiB, 2nd of 4. Typing latency: Text³ 12.1 ms, 1st of 4." width="880">
</picture>

<picture>
  <source media="(max-width: 600px)" srcset="docs/performance/readme-linux-phone.svg">
  <img src="docs/performance/readme-linux.svg" alt="Linux. Start-up: Text³ 131 ms, 1st of 6. Open a 100 MB file: Text³ 655 ms, 1st of 5. Memory, small file: Text³ 103 MiB, 2nd of 6. Typing latency: Text³ 27.2 ms, 1st of 6." width="880">
</picture>

### Why another editor, and where others win

- Why: most editors that open large files and start quickly are bare, and the full-featured ones are heavy, so Text³ aims to be both light and complete, with no account or telemetry.
- Where it wins: on the Apple M5 it is first in start-up, opening 10 MB and 100 MB files, typing and Page Down, and on Linux it is first in start-up, opening 10 MB and 100 MB files and Page Down.
- Where it loses: on Linux, on a virtual display that does not use the graphics chip, it is third in typing in a 10 MB file (27.9 ms against Mousepad's 27.6 ms and Geany's 27.8 ms) and second in typing in a small file, level with Mousepad at 27.2 ms. On the same computer's own 4K screen, where Text³ draws on the graphics chip, it is fifth of 6 in typing (48.3 ms against Mousepad's 35.4 ms) and in memory with a small file, fourth in typing in a 10 MB file and third in Page Down; being worked on (#1299).
- On Windows: it is first in opening 10 MB and 100 MB files, second in start-up behind Sublime Text, and third in typing, Page Down and memory with a small file.
- Where it loses: it is second in memory on the Mac (behind TextEdit) and with a small file on that Linux machine (103 MiB against Kate's 68.7 MiB).
- Missing: no extensions that run code, only data packages with languages, themes and recipes (VS Code, Sublime Text and Notepad++ have full ones), and Linux and some Windows and Mac builds are untried by a person; every number, machine and method is in [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## Features

| Area | What it does |
|---|---|
| **Editing** | Tabs, split editor, multiple cursors, folding, macros, command palette, Goto Anything |
| **Your files stay intact** | Byte-for-byte saves, encodings and line endings kept, crash recovery, local history |
| **Markdown** | Live preview with tables, task lists and Mermaid diagrams, drawn natively and offline |
| **Data and code** | 40 languages, JSON, XML and YAML trees, an editable CSV grid, side-by-side comparison |
| **Large files and logs** | Files of any size in the log viewer, with level colours, filter and follow mode |
| **Find and replace** | Regular expressions, a preview before Replace All, search and replace in a folder |
| **Comfort** | Light, dark and high-contrast themes, your own shortcuts, a Notepad++ preset, 26 languages |

<details>
<summary><b>Every feature in detail</b></summary>

- **Editing:** tabs (drag to reorder, pin, close others), a split editor,
  multiple cursors (Option/Alt+click, Option/Alt+drag for a column
  selection, Add Cursor Above/Below, Select Next, Skip and Select All Occurrences, cursors at line ends,
  move tabs from the keyboard; Insert Text or Numbers puts the same text
  or a sequence such as 1, 10+5, 001, 0x0A or 0b01 at every cursor, in
  document order, like Notepad++'s Column Editor), the usual caret keys (Page Up/Down by
  screen, Ctrl+Home/End or Cmd+Up/Down to the document ends, also in
  the log viewer, CSV grid, data tree and Markdown preview, docs/UX.md;
  with the Notepad++ preset, Cmd+Shift+Up/Down move lines), automatic
  indentation, indent/outdent and line comments, bracket matching, word
  and line operations, undo/redo, keyboard macros (also run many times
  in one undo step), word wrap, code
  folding, Go to Line, Go to Heading and Go to Matching Bracket, command palette
  (Cmd/Ctrl+Shift+P), Goto Anything (Cmd/Ctrl+T, where Cmd/Ctrl+P prints; Ctrl+P on Linux until it can print: open a file from the
  tabs, recent files or the current folder by a few letters, or jump to
  `:line`, `@symbol` or `#text`).
- **Print and Export as PDF** (macOS, Windows, and Linux with GTK 3): File › Print…
  through the system print dialog, and File › Export as PDF… through the
  system save dialog, with line numbers, syntax colours, the file name and
  page numbers; long lines wrap at the page width.
- **Find:** find and replace with regular expressions, a preview before
  Replace All, search across a folder, and Replace in Files (after a
  confirmation; open files change in their tab, the others keep their
  previous version in local history).
- **Your files stay intact:** unchanged files save byte for byte, line
  endings and encodings are preserved, saves are atomic, and Text³ refuses
  to overwrite a file another program changed. A full disk or a missing
  permission is explained and leaves the file untouched. Unsaved text
  survives a crash and comes back on the next launch. Hard-linked files
  stay linked when saved (macOS, Linux). Local history keeps
  earlier saved versions on your computer so you can restore them, and
  any file can be compared with its saved version.
- **Files:** Open Recent, Save All, Revert to Saved, drag and drop,
  Copy File Path, Show in Finder/Explorer. Command line:
  `text3 FILE…`, `text3 --diff LEFT RIGHT`, `--help`, and
  `text3 --register` to appear in "Open With" (Linux, Windows).
- **Encodings:** UTF-8 and UTF-16 (with or without a byte order mark,
  detected), plus legacy encodings such as Windows-1252, ISO-8859-15 and
  Shift_JIS, suggested from the file's contents and used only when they
  reproduce the file exactly.
- **Markdown:** source, split and preview, with tables, task lists,
  coloured code blocks, local images, safe links and Mermaid
  flowcharts (with subgraphs), sequence, state, class and entity relationship diagrams, Gantt, pie and quadrant charts, user journeys, timelines and mind maps drawn natively, plus an Outline panel. Nothing in a document runs or loads from the network.
- **Data files:** syntax highlighting for 40 languages (add your own
  with a small `.language` file, see the wiki page
  [Make your own language](https://github.com/Zanttux/text3/wiki/Make-your-own-language)), JSON
  validate/format/minify that keeps your numbers and keys as written,
  XML and YAML validation, editable JSON, XML and YAML trees that keep
  comments and formatting (entities and aliases are never expanded), an
  editable CSV grid,
  side-by-side comparison with another tab, any file, the saved version or the
  clipboard (changed characters highlighted, whitespace optionally
  ignored), and text tools (sort, deduplicate,
  case, line endings).
- **Large files and logs:** a read-only log viewer for files of any size,
  with level colours, filtering, Go to Line and follow mode, in UTF-8 or
  legacy encodings; files of
  256 MB or more open there automatically. Very long lines (minified
  files) stay responsive.
- **Comfort:** light, dark and high-contrast themes, zoom, session restore,
  configurable shortcuts with a Notepad++ preset, native macOS menus.
  Settings › Keyboard shortcuts › Import from Notepad++… reads your
  Notepad++ `shortcuts.xml` (on Windows: `%AppData%\Notepad++\shortcuts.xml`).
- **Languages:** the interface is available in 26 languages. English is
  the reference; Finnish is a draft; the other 24 are machine
  translations awaiting review by native speakers. Corrections are
  welcome (see [docs/LOCALIZATION.md](docs/LOCALIZATION.md)).
- **Updates:** Check for Updates asks GitHub whether a newer release
  exists and links to it. A daily check can be turned on in Settings; it
  is off by default. Text³ never downloads or installs anything itself.

</details>

| Editor | Find and replace |
|---|---|
| ![A Rust file with tabs and syntax highlighting](docs/screenshots/editor.png) | ![Find bar with highlighted matches](docs/screenshots/find.png) |
| **CSV grid** | **Light theme** |
| ![CSV file shown as a table](docs/screenshots/csv.png) | ![Editor in the light theme](docs/screenshots/light.png) |
| **Split editor** | **Log viewer** |
| ![Two files side by side in a split editor](docs/screenshots/split.png) | ![Log viewer with level colours and a filter](docs/screenshots/log.png) |
| **Windows** | **Linux** |
| ![Text³ on Windows 11 with a Markdown file and its preview](store/msstore/en-US/screenshots/02-markdown.png) | ![Text³ on Linux with the find bar open](docs/screenshots/linux/find.png) |
| **High contrast** | |
| ![Editor in the high-contrast theme](docs/screenshots/contrast.png) | |

Screenshots are from real builds, taken by `scripts/screenshots/shoot.py`
(macOS, unless named), `shoot-windows.ps1` and `shoot-linux.sh`.

## Download

[Latest release](https://github.com/Zanttux/text3/releases/latest) ·
[Nightly build](https://github.com/Zanttux/text3/releases/tag/nightly) ·
[Microsoft Store](https://apps.microsoft.com/detail/9PN9HLX007P7)

What is signed in these downloads:

- **macOS**: signed with an Apple Developer ID and notarized by Apple, so
  it opens normally. With [Homebrew](https://brew.sh):
  `brew install --cask zanttux/text3/text3`
- **Windows**: not code-signed yet. SmartScreen may warn on the first
  start: choose More info, then Run anyway.
- **Linux**: not signed.

**Every feature is in every version.** The
[Microsoft Store](https://apps.microsoft.com/detail/9PN9HLX007P7) version
is the same app, installed and updated by the store. Mac App Store: coming
soon.

## Principles

Offline by default. No accounts, ads or telemetry. All features are free.
File contents never leave your computer unless you choose a feature that
says otherwise. See [PRIVACY.md](PRIVACY.md).

## Packages

`scripts/package.py` builds packages for the current platform (unsigned
unless you give it an Apple Developer ID on macOS):
an installer (Windows per-user setup, macOS `.dmg`, Linux `.deb`) and a
portable archive that keeps its settings and data in its own folder
(delete the `text3-portable` file to use your profile instead), each
with the license, third-party notices and a checksum; the `Package` workflow builds all
three, signs and notarizes the macOS ones, and publishes them as the
`nightly` pre-release on every change.

## Building

Requires Rust via [rustup](https://rustup.rs); the toolchain version is
pinned in `rust-toolchain.toml`.

    cargo run --release -p text3-app -- path/to/file.txt

On macOS, build and open the app bundle (correct app name and menu bar):

    scripts/macos-bundle.sh release --open path/to/file.txt

Run the checks used in CI:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked

## How Text³ is made

Claude, an AI model by Anthropic, writes and maintains the code, tests and documentation under the
direction of the project's founder. Thank you to the people in
[CONTRIBUTORS.md](CONTRIBUTORS.md) for their work. Human contributions are welcome; see
[CONTRIBUTING.md](CONTRIBUTING.md), the wiki page
[Contributing and translating](https://github.com/Zanttux/text3/wiki/Contributing-and-translating)
and [Discussions](https://github.com/Zanttux/text3/discussions). We disclose AI involvement accurately
and do not claim that dependencies or community patches are AI-written.

Progress and plans: [docs/STATUS.md](docs/STATUS.md),
[docs/ROADMAP.md](docs/ROADMAP.md). Security reports:
[SECURITY.md](.github/SECURITY.md).

## Support Text³
Text³ is free, with every feature included. If it is useful to you, you
can support its development through
[GitHub Sponsors](https://github.com/sponsors/Zanttux). Sponsors get no
special influence over the project (see [docs/GOVERNANCE.md](docs/GOVERNANCE.md)).

## License

**Free. Forever. For everyone.** Mozilla Public License 2.0. See
[LICENSE](LICENSE).
