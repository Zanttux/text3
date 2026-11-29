### Languages
- Syntax highlighting for 17 more languages (39 in all): Batch, CMake,
  Dart, Diff, Dockerfile, Elixir, Haskell, INI, Kotlin, Makefile,
  Objective-C, Perl, R, Scala, SQL, Swift and Zig. They are detected from
  file names (Makefile, Dockerfile, CMakeLists.txt, .editorconfig),
  extensions, shebangs and Markdown code fences, and can be chosen from
  the language menu in the status bar. Toggle Comment knows their comment
  markers.

## Status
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
