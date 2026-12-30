# ADR 0009: Tree-sitter parse tables and the binary's size

- Date: 2026-12-25
- Status: Accepted (2026-12-25, D60; PM decision under D58). Move
  Zig, R and PowerShell to the table lexer now (about 2.2 MB). Keep Ruby,
  PHP (its HTML injection) and C# on Tree-sitter for now. Spike option (b),
  compressed tables, as a separate issue. Option (c) is dropped as a size
  measure. No production behaviour changes in the pull request that adds
  this file.
- Issue: #333 (from #310, D39).
- Update (2026-12-30): option (b) is built. The spike (#976) said go;
  C#, C++, TypeScript, TSX, Ruby and PHP (#982, #984) and Shell, Rust,
  Markdown and C (#976) are packed. Results: docs/performance/binary-size.md.

## Context
Tree-sitter parse tables are the largest single part of the release
binary and no compiler setting shrinks them (D39). Lightness is the main
goal (G2), so the question is how many of those bytes can go without
losing what users see: highlighting, folding, the `@` symbol list and
injected languages. The three options from the issue are measured or
costed below. Nothing was guessed: every number is from a run on the
Apple M5, macOS arm64, 2026-12-25, main `15bf8671`, release profile
(fat LTO, D39), `cargo build --release --locked -p text3-app`; binary
`target/release/text3`, 42,527,040 B (42.53 MB). Apart from that, "MB"
means 10^6 bytes. Re-run with `scripts/measure-grammar-size.py`.

## 1. Per-grammar cost
Method: each grammar crate's build script compiles its C parser into a
`parser.o`; the table is that object's Mach-O segment size
(`size -m`, scanners and the Tree-sitter runtime counted in their crate).
`cargo bloat` cannot attribute these bytes (the tables are data without
symbols after stripping). Cross-checks by building without the grammars
(the language falls back to no highlighting, nothing else changed):

| Removed from the build | Objects say | Binary shrank |
|---|---|---|
| C# | 7.25 MB | 7.30 MB (42,527,040 → 35,228,560 B) |
| C#, C++, TypeScript and TSX, Ruby, PHP | 17.72 MB | 16.84 MB (→ 25,683,696 B); 95 % of the sum, because C++ and TypeScript's queries share text with C and JavaScript and some glue stays |

So the object sizes are a good estimate (±5 %) of what leaves the binary.
Together all grammars are 26.43 MB, 62 % of the binary (the issue's 24.2 MB
was measured earlier, before grammars were added).

| Crate (languages) | MB | % of binary | Compressed (gzip -9) MB |
|---|---|---|---|
| tree-sitter-c-sharp (C#) | 7.25 | 17.1 | 0.40 |
| tree-sitter-cpp (C++) | 3.44 | 8.1 | 0.28 |
| tree-sitter-typescript (TypeScript, TSX) | 2.86 | 6.7 | 0.28 |
| tree-sitter-ruby (Ruby) | 2.11 | 5.0 | 0.16 |
| tree-sitter-php (PHP) | 2.06 | 4.9 | 0.21 |
| tree-sitter-bash (Shell) | 1.37 | 3.2 | 0.18 |
| tree-sitter-rust (Rust) | 1.12 | 2.6 | 0.12 |
| tree-sitter-powershell (PowerShell) | 1.02 | 2.4 | 0.11 |
| tree-sitter-md (Markdown, block and inline) | 0.78 | 1.8 | 0.13 |
| tree-sitter-zig (Zig) | 0.69 | 1.6 | 0.06 |
| tree-sitter-c (C) | 0.63 | 1.5 | 0.08 |
| tree-sitter-r (R) | 0.49 | 1.1 | |
| Python 0.45, Java 0.41, JavaScript 0.41, Go 0.22, runtime 0.20, YAML 0.19, Batch 0.18, Make 0.15, CSS 0.13, XML 0.08, CMake 0.07, Lua 0.05, TOML, Diff, HTML, JSON, INI together 0.08 | 2.9 | | |
| Total | 26.43 | 62.1 | 2.50 (whole objects, 26.56 → 2.50) |

The ten languages that already use the table lexer (Dart, Dockerfile,
Elixir, Haskell, Kotlin, Objective-C, Perl, Scala, SQL, Swift) cost
nothing here: those grammars are the reason the lexer exists.

## 2. Options

### (a) Move the least-used grammars to the table lexer
What a language loses on the lexer (`Lang::lexer`, crates/text3-language):
the syntax tree, so no `@` symbols (empty list), no injected languages,
and highlighting from word lists, strings and comments instead of a
grammar's queries (keywords, literals, comments and strings are right;
types, function names and parameters are not distinguished). Folding
stays: the lexer returns brace/indent folds. Incremental re-highlighting
stays (the lexer is cheaper per edit than Tree-sitter). Each new language
needs a `lexer::Spec` (a few dozen lines of word lists, as for the ten
existing ones) and its fixtures; the Tree-sitter stress and equivalence
tests drop that language.

Candidates by likely use in a general-purpose text editor (our judgement:
there is no telemetry and none is wanted, so this is not measured usage),
least used first, with measured size:

| Candidate | MB | Cumulative MB | What is lost |
|---|---|---|---|
| Zig | 0.69 | 0.69 | symbols, type colouring |
| R | 0.49 | 1.18 | symbols |
| PowerShell | 1.02 | 2.20 | symbols; string interpolation colours |
| Ruby | 2.11 | 4.31 | symbols, heredoc/regex detail |
| PHP | 2.06 | 6.37 | symbols and the HTML/JS/CSS injection in `.php` files |
| C# | 7.25 | 13.62 | symbols, type colouring (largest single lever) |

Expected saving is these sizes within ±5 % (see the cross-check above).
No start-up change (the tables are never touched until a file of that
language opens). Cost: weaker highlighting for these languages and one
`Spec` each. Effort: about half a day per language including fixtures.
Not recommended: C++, TypeScript/TSX, Bash, Rust, Markdown, C, Python,
Java, JavaScript, Go, the web and data formats (heavily used, and
Markdown, HTML and PHP drive injections).

### (b) Compress the tables in the binary, inflate on first use
A decompressor is already in Cargo.lock: `miniz_oxide` (0.9.1, a direct
dependency of text3-io since ADR 0006, also used for the locales, D39) and
`flate2`. No new crate, no G5 question beyond a second use. Measured:

| | Raw | Deflate (miniz_oxide level 9) / gzip -9 | Inflate time |
|---|---|---|---|
| C# parser object | 7,272,376 B | 409,753 B / 399,440 B (xz -9e: 197,228 B) | 6.2 ms median of 7 (miniz_oxide 0.9.1, opt-level "z", fat LTO, same flags as the shipped binary's dependencies) |
| All 31 grammar objects | 26.56 MB | 2.50 MB (gzip -9) | not measured |

So all tables could shrink by about 24 MB (binary 42.5 → about 18-19 MB)
and the first highlight of the largest grammar waits about 6 ms; smaller
grammars proportionally less (about 0.2 ms for a 0.2 MB table). This is
an upper bound: the numbers compress whole objects, and the pointer
arrays with relocations in `__DATA` cannot be compressed, only the big
`uint16` arrays (`ts_parse_table`, `ts_small_parse_table`, the action
tables) which are the bulk. A scratch prototype of the inflate step was
measured; the full change (not built) is the hard part:

- The grammar crates (crates.io) compile their generated `parser.c` with
  tables as `static const` arrays that the `TSLanguage` struct points to.
  To inflate them, the C has to be changed so the struct's table pointers
  are filled from a heap buffer. That means either vendoring 31
  generated parsers (large, a licence and update burden, `cc` build in our
  tree) or post-processing each crate's object file in a build script (fragile).
- The inflated tables live in anonymous memory: +7 MB resident for C# once
  one C# file is opened (today the pages are file-backed and only touched
  pages count). Memory rows in the comparison (docs/PERFORMANCE.md) are
  measured with Text³ opening plain text, so they would not move, but a
  user with C#, C++, TypeScript and PHP open gets about +15 MB.
- Download size does not shrink: dmg (LZMA), deb (xz), setup (lzma2) and the
  portable archive already compress the tables; the binary on disk and
  in the page cache is what shrinks (installed size, the issue's 46 MB).
- A decompression bug is a crash on opening a file (G3 data stays safe,
  the buffer is read-only after inflate).

Effort: large (about a week; build tooling is the risk, not the Rust).

### (c) Grammars as separate files
- Native dylibs are code loaded from disk: G6 (untrusted input is never
  executed) is met only if the files are signed with the app. macOS
  hardened runtime and notarization require every dylib to be signed and
  inside the bundle; library validation blocks a user-supplied one. The
  Mac App Store sandbox (0.2.5 in review) and MSIX allow only
  package-contained code. Windows needs each file Authenticode-signed
  (SignPath declined, so a self-managed key). A user-updatable grammar
  is an arbitrary-native-code channel. Not acceptable as an open
  folder.
- WASM grammars (Tree-sitter's own format) are data, not code, but need a
  WASM runtime in the binary. That is the question of the #941 spike; it
  is not prototyped here, and the runtime's own size and first-call
  compile time must come from that spike. If the runtime is smaller than the
  tables it replaces, this becomes the way to add the many grammars we do
  not bundle at all (the long tail), rather than a way to shrink the
  existing set.

## Recommendation (proposed)
1. Now (low risk, no new dependency, no start-up change): option (a)
   for Zig, R and PowerShell: 2.20 MB (5.2 % of the binary). Add Ruby and
   PHP only if the PM accepts losing PHP's HTML injection: 6.37 MB
   (15 %). Move C# only by explicit decision: 7.25 MB (17 %) is the
   largest lever but C# is mainstream.
2. Do not pursue (c) as a size measure; revisit with the #941 result.
3. Keep (b) as the way to the big win (about 24 MB, to under 20 MB total)
   but only after a spike that shows the build can feed inflated tables
   to the existing grammar crates without vendoring them. The 6 ms for
   the largest grammar is acceptable; the resident memory and the build
   tooling are what must be weighed. If (b) is built, (a) beyond the
   first three languages is unnecessary.

## Not measured
- Start-up and first-highlight with option (a) or (b) built in: no
  prototype was built beyond the inflate timing, and it was 23:00 local time,
  outside the Mac GUI window (07:00-16:00), so no `measure-startup.py`
  run was made. Option (a) leaves the start-up path untouched by
  construction (language tables are only reached from a file of that
  language).
- Windows and Linux binaries: sizes differ (object formats, 52 MB Linux
  per docs/PERFORMANCE.md); the per-grammar shares should be similar.
- Real language usage: there is no telemetry; the order in (a) is a
  judgement, and the PM or owner may reorder it.

## Reversal
The pull request is documentation and a measurement script
(`scripts/measure-grammar-size.py`); remove them to revert.
