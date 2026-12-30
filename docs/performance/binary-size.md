## Binary size (2026-12-01, 2026-12-03, 2026-12-06)

Where the bytes of the release binary go, and what the release profile does about them (#310, D39). macOS arm64 binary of main `45a251b` (46.06 MB), measured with `cargo bloat --crates` on the `profiling` build (the release build with its symbols) and the Mach-O section sizes (`size -m`); grammar sizes from each grammar crate's compiled library.

| Part | Size | What it is |
|---|---|---|
| Tree-sitter parse tables | 24.2 MB | Data of the 28 grammar crates (29 languages): C# 7.1, C++ 3.4, TypeScript and TSX 2.9, Ruby 2.1, PHP 2.1, Bash 1.4, Rust 1.1, PowerShell 1.0, Markdown 0.8, Zig 0.7, C 0.6, R 0.5, Python 0.5, Java 0.4, JavaScript 0.4 MB, the rest below 0.3 MB each. No compiler setting changes them. PowerShell, Zig and R are no longer Tree-sitter grammars (#975, last section); the list above is as measured on `45a251b`. |
| Machine code | 15.6 MB | Rust and C, by crate (MiB): std 2.6, Text³'s own crates 1.9, C code (grammar lexers and scanners, Tree-sitter runtime) 1.8, egui and epaint 1.1, font shaping (harfrust, skrifa, read-fonts) 1.0, image codecs (WebP, JPEG, TIFF for clipboard images on macOS, PNG) 1.0, naga 0.9, wgpu 0.8, rustls and ring 0.5, regex 0.4, comrak 0.2, winit 0.2, the rest in about 190 smaller crates. |
| Unwind tables | 1.8 MB | `__eh_frame`, `__gcc_except_tab`, `__unwind_info`: needed for panics to unwind (see below). |
| egui's built-in fonts | 1.4 MB | Ubuntu Light, Hack, Noto Emoji, emoji icon font. |
| Locales | 1.0 MB | 26 Fluent files, compiled in; deflated since 2026-12-03 (0.32 MB, see below). |
| Other | 2.1 MB | Constants, strings, relocations, symbol stubs; icons 0.06 MB. |

Per-grammar sizes re-measured 2026-12-25 on main `15bf8671` (macOS arm64 binary 42.53 MB): the grammars' C objects are 26.43 MB (62 %), C# 7.25, C++ 3.44, TypeScript and TSX 2.86, Ruby 2.11, PHP 2.06, Bash 1.37; removing C# shrinks the binary by 7.30 MB, removing the five largest by 16.84 MB. Options (fewer grammars on the table lexer, tables deflated in the binary: 26.56 → 2.50 MB, 6.2 ms to inflate C#'s, grammar files) with costs and risks are in docs/adr/0009-grammar-binary-size.md (proposed, #333); re-run with `scripts/measure-grammar-size.py`.

Release profiles tried, macOS arm64 binary (same commit, clean build on an Apple M5). CPU times from a headless benchmark of the hot paths on the same machine (index and filter a 200 MB log, find in 50 MB, Tree-sitter highlighting of a 450 KB Rust file, Windows-1252 decoding, egui's first frame), medians of 3 alternating runs of 7, against main:

| Profile | Binary | Clean build | Hot paths |
|---|---|---|---|
| main: thin LTO, opt-level 3 | 46.06 MB | 64 s | — |
| fat LTO | 43.60 MB (−5.4 %) | 111 s | ±2 % |
| opt-level "s" | 43.97 MB (−4.5 %) | 49 s | not run |
| fat LTO, "s" | 39.83 MB (−13.5 %) | 87 s | highlighting +12 %, decoding 11×, first frame +27 % |
| fat LTO, "z" | 36.60 MB (−20.6 %) | 100 s | log filter about 1.8× (Linux VM) |
| fat LTO, "z", hot crates at 3 | 37.91 MB (−17.7 %) | 106 s | log index +18 %, decoding 3× |
| fat LTO, application at 3, dependencies "z" except hot paths | 40.53 MB (−12.0 %) | 103 s | within ±2 %; locales and icon +0.1 ms each |
| **the same, with the per-edit parsers at 3 (shipped)** | **40.87 MB (−11.3 %)** | **—** | **as above** |

With fat LTO the whole program is optimized once more at the opt-level of the crate being linked (text3-app). At "s" or "z" that pass no longer vectorizes loops and inlines little, so opt-level 3 for single dependencies does not bring their speed back; with the application at 3 it does, and dependencies at "z" keep their small size. The same profile without the start-up group (text shaping, glyph rasterization, Fluent, PNG at "z") was 0.6 MB smaller but doubled egui's first frame (2.2 → 4.2 ms). The parsers that run again on every edit on the interface thread (text3-tools and text3-markdown with comrak, similar, quick-xml and saphyr-parser: structured view, Markdown preview and outline, Compare) stay at 3 too, for 0.34 MB, since typing speed comes before size. Start-up of the shipped profile in the Linux VM (aarch64, Xvfb, `scripts/measure-startup.py`, 3 alternating rounds of 10 runs, medians per round): empty window 88/88/87 ms against main's 92/87/87 ms, 1 MB file 99/101/98 against 100/97/98 ms, 100 MB file 241/236/233 against 239/247/273 ms; peak memory 2 MiB lower.

Per platform, release binary and downloads from the Package workflow (main `45a251b` → this profile):

| Platform | Binary | Downloads |
|---|---|---|
| macOS arm64 | 46.05 → 40.87 MB (−11.2 %) | zip 12.86 → 11.22 MB, dmg 14.57 → 12.71 MB (−13 %) |
| Windows x86-64 | 51.76 → 46.02 MB (−11.1 %) | portable zip 14.22 → 12.03 MB (−15 %), installer 11.84 → 10.54 MB (−11 %) |
| Linux x86-64 | 56.39 → 48.69 MB (−13.7 %) | tar.gz 16.43 → 13.70 MB (−17 %), deb 12.69 → 10.96 MB (−14 %) |

wgpu is built with only the backend each platform draws with (Metal, Direct3D 12, Vulkan): eframe's `wgpu` feature compiled in all four and their shader translators. On macOS the others were already left out by the target, so the binary is unchanged there. Run-time check of the fallback (2026-12-01): in the Linux VM (Xvfb) the default draws with glow and `TEXT3_RENDERER=wgpu` with "wgpu Vulkan llvmpipe" (Mesa lavapipe); in the Windows 11 ARM VM, which had no OpenGL driver then (GLOn12 since 2026-12-02, docs/TESTING.md), both the default (after the OpenGL failure) and `TEXT3_RENDERER=wgpu` draw with "wgpu Dx12 Microsoft Basic Render Driver" (WARP).

### Second slice (2026-12-03): locales and downloads

Main `11264d8`; macOS numbers from the release build on the Apple M5, the dmg and zip from `scripts/package.py --no-build` on the same binary (unsigned, default Finder layout); Linux aarch64 from the Ubuntu VM. `cargo bloat --crates` of the `profiling` build: `.text` 11.4 MiB of a 44.8 MiB file; `[Unknown]` (C: grammar lexers, Tree-sitter runtime) 2.1, std 1.4, Text³'s crates 2.0, egui 0.8, naga 0.5, image 0.4, wgpu-core 0.4, harfrust 0.4, skrifa 0.3 MiB. The largest single functions are the grammar lexers (`ts_lex`: C# 371 KiB, then 162, 162, 134, 120 KiB). Mach-O sections: `__const` 26.5 MB (parse tables, fonts, locales), `__text` 11.9 MB, unwind tables 1.27 MB.

| What | main | this slice | Change |
|---|---|---|---|
| macOS arm64 binary | 41.17 MB | 40.43 MB | −1.8 % (−12.2 % from 46.06 MB before #323) |
| Linux aarch64 binary | 45.61 MB | 44.88 MB | −1.6 % |
| macOS dmg | 12.82 MB | 8.40 MB | −34 % (−42 % from 14.57 MB before #323) |
| macOS portable zip | 11.34 MB | 11.28 MB | −0.5 % |

Per platform, from the Package workflow (main `7bc020b` → this slice on top of it, PR #488), and against the sizes before #323 (main `45a251b`, first table above):

| Platform | Binary | Downloads |
|---|---|---|
| macOS arm64 | 41.37 → 40.61 MB (−1.8 %; −11.8 % from 46.05) | dmg 12.95 → 8.48 MB (−34.5 %; −41.8 % from 14.57), zip 11.45 → 11.39 MB (−0.5 %; −11.4 % from 12.86) |
| Windows x86-64 | 46.79 → 46.02 MB (−1.6 %; −11.1 % from 51.76) | portable zip 12.31 → 12.24 MB (−0.6 %; −13.9 % from 14.22), setup 10.73 → 10.80 MB (+0.7 %; −8.8 % from 11.84) |
| Linux x86-64 | 49.26 → 48.51 MB (−1.5 %; −14.0 % from 56.39) | portable tar.gz 13.94 → tar.xz 10.09 MB (−27.6 %; −38.6 % from 16.43), deb 11.15 → 10.13 MB (−9.1 %; −20.2 % from 12.69) |

Main has grown with features since #323, so the second figures understate what the two slices cut. The Windows setup was already LZMA2; with `lzma2/ultra64` (a dictionary larger than the program) it is 0.06 MB smaller than with `lzma2/max`, but the deflated locales make it 0.07 MB larger than main (see the next point).

- Locales: `crates/text3-i18n/build.rs` deflates every `locales/*/main.ftl` (miniz_oxide, already in the build for PNG); only the chosen locale and en-US are inflated, when the localizer is built. 1.07 → 0.32 MB in the binary (323,823 bytes). Building a localizer takes about 0.1 ms longer (en-US 0.06–0.12 → 0.16 ms, fi, ja, el about 0.12 → 0.21–0.25 ms; medians of 200 runs on the M5). Downloads compressed with deflate (zips, gzip) hardly change, as the text was compressed there already; LZMA compresses the plain text better than deflate does, so the LZMA downloads (dmg, setup, deb, tar.xz) are about 0.12 MB larger than with plain locales (the macOS binary alone with xz -9: 7.10 MB on main, 7.22 MB with deflated locales). The 0.74 MB less on disk was kept over that.
- macOS dmg: LZMA (`ULMO`, macOS 10.15 and later; Text³ needs 11) instead of zlib (`UDZO`). The parse tables compress far better with LZMA (the binary alone: zlib 11.4 MB, LZMA 7.6 MB). Mounting the image and copying Text³ to a folder takes about 1 s instead of 0.3 s on the M5, once per install.
- Linux: the deb is built with `dpkg-deb -Zxz -z9` (Ubuntu's dpkg-deb defaults to zstd), and the portable archive is `.tar.xz` (preset 9) instead of `.tar.gz`; GNU tar unpacks it with `tar xf`. The binary alone: gzip -9 10.3 MB, zstd -3 10.0 MB, xz -9 7.1 MB.
- Zips (macOS and Windows portable) at deflate level 9 instead of 6: about 0.6 % smaller.
- Windows: the setup was already LZMA2 (Inno Setup's `lzma2/max`) and is now `lzma2/ultra64`; the portable zip stays a zip, which Windows opens without other tools.
- Speed (G2), Linux VM (aarch64, Xvfb): `scripts/measure-startup.py`, 10 alternating rounds against main (rounds of 10 runs, then 20), median of the round medians, launch to first frame: empty window cold 50.1 → 51.4 ms, warm 56.7 → 57.3 ms, 4 KB file 62.3 → 61.6 ms, 16 KiB Markdown 65.2 → 67.4 ms, 1 MB 66.2 → 67.3 ms, 100 MB 242.5 → 238.7 ms; the in-process part that builds the localizer (`files_ms`) +0.1 ms; peak memory unchanged (120.3 → 120.2 MiB empty). The spread between rounds of the same build is larger (empty window warm, main: 52.2–67.4 ms). `scripts/bench/workloads.py --quick`, 2 alternating rounds of 3 runs: log index, filter, find, open, scroll, Page Down and typing medians within the spread of the rounds (typing app time p95 4.0/3.4 → 3.5/3.7 ms, find 21.5/21.5 → 22.0/23.5 ms, log filter 208/226 → 217/224 ms).
- Tried and not kept: the 28 grammars' C code (lexers and scanners) at opt-level "z" instead of 3: 41.17 → 41.01 MB (−0.16 MB), too little for the risk to highlighting speed.

Not done:
- `panic = "abort"` (removes the unwind tables, about 2 MB): a panic in a background thread (syntax highlighting, find, word counts, file search) now ends only that thread; with abort it would close the editor with its unsaved edits.
- The parse tables are half the binary and only fewer languages, or grammars loaded from files beside the binary, would shrink them; neither is a build setting. Their zero-heavy tables compress well, so downloads are about a quarter of the binary.
- Duplicate crate versions (`cargo tree -d`: objc2 0.5/0.6, bitflags 1/2, hashbrown 0.15/0.16/0.17, windows-sys 0.52/0.59/0.61 and others) all come from egui, winit, glutin and AccessKit's own requirements; quick-xml 0.41 is a build-time macro only.
- egui's built-in fonts (1.4 MB): the interface uses them as fallbacks, so leaving them out changes how text looks. Storing them deflated would save about 0.6 MB of binary but nothing in the downloads, and inflating 1.4 MB on the first frame costs a few milliseconds of start-up; as files beside the program they would be read on the first frame anyway.
- The 20 % of #310 for the binary: after both slices the macOS binary is 12 % smaller than before #323. What is left is mostly the parse tables (24 MB of 40), which no build setting changes; only grammars outside the binary (loaded at run time, which needs native libraries per grammar or a WebAssembly runtime) or fewer languages would shrink them. The downloads are smaller by format as in the table above: dmg −42 %, Linux portable −39 %, deb −20 %, Windows portable zip −14 %, macOS zip −11 %, Windows setup −9 % against the sizes before #323.
- Build time: a clean release build takes about 40 s longer on the M5 (on the hosted runners, whose times vary: Windows 4.8 → 9.2 min, macOS 3.7 → 5.4 min, Linux 5.3 → 6.7 min per package job).

### Third look (2026-12-06): what is left, and the notices file

Main `0f833f8`. Sizes from that commit's Package workflow (run 47621294042); section sizes with `objdump -h` (ELF, PE) and `size -m` (Mach-O); the macOS breakdown from the `profiling` build on the Apple M5 (`cargo bloat`, and the `__TEXT,__const` symbols of `nm -n -m` measured by address).

| Platform | Binary | Code | Read-only data | Unwind | Installed (portable folder) |
|---|---|---|---|---|---|
| macOS arm64 | 41.17 MB | `__text` 12.5 MB | `__const` 25.9 MB | 1.35 MB | 47.1 MB |
| Windows x86-64 | 46.93 MB | `.text` 17.4 MB | `.rdata` 28.7 MB | `.pdata` 0.5 MB | 52.9 MB |
| Linux x86-64 | 49.19 MB | `.text` 18.1 MB | `.rodata` 26.5 MB, relocated data and relocations 1.9 MB | 2.6 MB | 55.1 MB |

Downloads on that commit: dmg 8.74, macOS zip 11.74, Windows zip 12.68, setup 11.20, Linux tar.xz 10.38, deb 10.41 MB.

- Read-only data, macOS: Tree-sitter tables 23.1 MB of the 25.9 (dense parse tables 15.9, compressed ones 5.0, actions 1.1, lexer modes and state maps 0.7; C#'s dense table alone 6.1 MB), egui's fonts 1.4 MB, the rest 1.4 MB (Unicode and encoding tables, ring's P-256 table 0.15 MB). The 22.8 MB of parse tables are 67 % zero bytes: deflate (level 9) makes them 1.75 MB and inflates them all in about 12 ms, C#'s 6.1 MB table (0.25 MB deflated) in about 2 ms (Python's zlib on the M5).
- Code, macOS (`cargo bloat --crates`, 11.9 MiB): C (grammar lexers and the Tree-sitter runtime) 2.1, std 1.6, Text³ 2.4, egui and epaint 1.0, naga 0.5, image codecs 0.4, wgpu-core 0.4, text shaping and font reading 0.9, rustls and ring 0.3 MiB. The largest functions are the grammar lexers (`ts_lex`: C# 371 KiB). Windows and Linux carry more code: both renderers (OpenGL and wgpu with Direct3D 12 or Vulkan) and their platform layers (Windows printing; Wayland, X11 and Hunspell on Linux).
- Duplicate versions (`cargo tree -d`) all come from dependencies' own requirements: miniz_oxide 0.8 and 0.9 are both needed by png (directly and through flate2), fearless_simd 0.4 and 1.3 by vello and comrak, rustc-hash 1 by naga, windows-sys 0.52/0.59/0.61 and hashbrown 0.15–0.17 by winit, glutin, ring, rustix and gpu-allocator.
- Identical code folding is already on: rustc runs LLVM's function merging, Windows links with `/OPT:REF,ICF` and Apple's linker deduplicates; rustc emits no address-significance tables, so lld's `--icf=safe` would fold nothing on Linux, and `--icf=all` could break code that compares function addresses.
- The third-party notices file shipped beside the program was 3.91 MB: the same license texts again for each of the 491 components (729 texts, 293 different). `scripts/third-party-notices.py` now writes each different text once, at the end, with the components it applies to, and each component entry links to its texts: 0.92 MB (−2.99 MB, −76 %), every text unchanged. Installed size on every platform 3 MB smaller (portable folders: macOS 47.1 → 44.1 MB, Windows 52.9 → 49.9 MB, Linux 55.1 → 52.1 MB); downloads hardly change, as the repeated texts compressed well (zip −0.05 MB, xz +0.003 MB). The binary is unchanged, so start-up is too.

What would reach #310's 20 % for the binary (proposals, not done; each trades something):

| Change | Binary | Cost |
|---|---|---|
| Tree-sitter parse tables stored deflated, inflated the first time a language is highlighted | about −21 MB (macOS 41.2 → about 20 MB, −51 %; similar on Windows and Linux) | First highlight of a language +2 ms (C#) or less; the inflated tables live in the heap (C# about 7 MB) instead of file pages the system can drop; xz and LZMA downloads about 0.7 MB larger (deflated tables compress worse than raw ones). Needs each grammar's `parser.c` compiled with its tables taken out (a build step that dumps them from the original and links a patched copy), which is several days of work and FFI code. |
| egui's fonts stored deflated | −0.6 MB | Inflating 1.4 MB on the first frame, a few ms of start-up (G2). |
| `panic = "abort"` | about −1.3 MB (unwind tables) | A panic in a background thread would close the editor (rejected in D39). |
| Update check over the system's TLS instead of rustls and ring | about −0.4 MB (estimate) | New crates (G5), different certificate handling per platform. |

### Git change marks (2026-12-24, #466, ADR 0006)

macOS arm64 release binary (Apple M5, stripped), main `2dbb8297` against the first slice of #466 and against `gix` 0.91 (`default-features = false`, `sha1`) with a one-call probe, the option not taken:

| Build | Binary | New crates |
|---|---|---|
| main | 42,312,048 B | — |
| #466 first slice, own read-only reader (`text3_io::git`), worker, diff, gutter, commands, 15 strings × 26 locales | 42,427,840 B (+115,792 B, +0.27 %) | 0 |
| main + `gix` probe only | 42,894,608 B (+582,560 B, +1.38 %) | 63 |

### Fourth look (2026-12-25, #975): Zig, R and PowerShell on the table lexer

The three grammar crates (`tree-sitter-zig`, `tree-sitter-r`, `tree-sitter-powershell`) were removed; the languages are coloured by the built-in lexer, as SQL, Kotlin and Swift are (D60). Release `text3` on macOS arm64 (Apple M5), built with `cargo build --release --locked -p text3-app` from origin/main (`15bf8671`) and from the #975 branch, size with `ls -l`: 42,527,040 → 40,314,176 bytes, 2,212,864 bytes (2.21 MB, 2.11 MiB, 5.2 %) smaller. One build of each; Windows and Linux were not measured. The Tree-sitter grammars now number 25 crates. The price: these three languages no longer list symbols (`@name`).

### Packed C# parse tables (2026-12-26, #982, ADR 0009 option b, step 1)

The C# grammar is the largest (7.1 MB of tables). `crates/text3-language/build.rs` (own code, G10) finds the grammar crate's `parser.c` through `cargo metadata --offline` of a one-package probe project that pins the locked grammar version (whole-workspace metadata needs every platform's crates downloaded and failed offline in CI; no registry globbing; `T3_GRAMMAR_SRC` overrides), compiles a harness for the host (`HOST`, not the cross target; `cl` or `cc` flags by compiler family) that includes the unmodified `parser.c` and dumps the six pointer-free tables, deflates them with miniz_oxide (already in the build), and compiles a transformed copy of `parser.c` (tables moved into one zero-initialised static; language and scanner symbols renamed) plus the grammar's `scanner.c` for the target. `packed::c_sharp()` inflates the tables on the first C# document; plain text and every other language never touch them.

macOS arm64 release build (Apple M5), main `0a7c67c` against this change, clean builds of both:

| What | main | packed | Change |
|---|---|---|---|
| Binary | 42,527,040 B | 35,773,696 B | −6.75 MB (−15.9 %) |
| First `language()` call (inflate 7.07 MB) | — | 2.46 ms warm (2.46, 2.46), 5.6 ms the first run after a build | |
| First parse of a 1 KB file after it | 0.12 to 0.46 ms | 0.12 to 0.46 ms | same |
| Start-up, plain text | unchanged | unchanged | nothing runs before the first C# file |

Resident memory: up to about 7 MB once a C# file has been opened (all tables are written) (the inflated tables are anonymous memory; stock pages are file-backed and only touched pages count). They are not released while the process lives: tree-sitter parsers and trees keep a raw pointer to the language, so freeing the tables needs proof that none is alive, which is not cheap to guarantee; the 7 MB is kept as a static and documented in `packed.rs`.

Correctness: `packed_matches_stock_tree_and_highlights` compares the syntax tree and the full highlight event stream (FNV digests) of the stock and the packed grammar; the existing C# highlight, outline, fold and incremental tests pass unchanged (124 passed). Windows and Linux builds are proved by the CI matrix of the pull request. The other big grammars follow in the next section.

### Packed parse tables: C++, TypeScript, TSX, Ruby, PHP (2026-12-26, #984, step 2)

The same mechanism for the next five grammars (C++ 3.4 MB of tables, TypeScript and TSX 2.9 MB together, Ruby 2.1, PHP 2.1). `build.rs` now holds one list entry per grammar (crate, sub-directory of the crate, C symbol; Ruby also lists its one non-static scanner global, renamed so the stock crate and the packed copy link into one test binary); the probe project, the harness, the transformation and the packed Rust function are generated from that list, nothing is copied per grammar. The element type of each table is read from its declaration in `parser.c` (the generators differ: `TSLexMode` against `TSLexerMode`). The grammars are packed on one thread each. Every grammar inflates on its own first use: opening a `.ts` file inflates TypeScript only, not TSX or C#. All the checks of #983's review stay (CRLF-safe lock parse that fails hard, a version that is locked twice fails too, `/utf-8` for MSVC, `Option` instead of a panic, host `CC` and `CFLAGS` rerun, endianness and ABI guard). `T3_GRAMMAR_SRC` is now a directory with one directory per grammar crate.

macOS arm64 release build (Apple M5), clean builds of both, nothing else running; base is the C# step (`bin-982`):

| What | before (C# packed) | all six packed | Change |
|---|---|---|---|
| Binary | 35,773,696 B | 27,418,832 B | −8.35 MB (−23.4 %); −15.1 MB (−35.5 %) from main before #982 (42,527,040 B) |
| `cargo build --release -p text3-app` from clean | 125.9 s (384 s CPU) | 127.7 s (395 s CPU) | +1.8 s wall, +10 s CPU (five more host harnesses at -O0 and five more small C builds, in parallel) |

First use, release build, medians of 3 runs of `cargo test -p text3-language --release -- --ignored first_use` (inflate in `language()`, then the first parse of a 1 KB fixture; the first run after a build is up to 40 % slower, the table is cold):

| Grammar | Tables | `language()` | First parse |
|---|---|---|---|
| C# | 7.07 MB | 2.76 ms | 0.14 ms |
| C++ | 3.4 MB | 1.55 ms | 0.12 ms |
| TypeScript | 2.9 MB | 0.74 ms | 0.08 ms |
| TSX | 2.9 MB | 0.73 ms | 0.07 ms |
| Ruby | 2.1 MB | 0.92 ms | 0.09 ms |
| PHP | 2.1 MB | 0.49 ms | 0.11 ms |

Start-up and plain text are unchanged (nothing runs before the first file of a language). Resident memory after the first file of a language: up to the size of its tables (all are written), 2 to 3.5 MB each, kept for the life of the process (see `packed.rs`); the stock tables were file-backed pages the system could drop, so an editor that opens only a few languages holds a few MB of anonymous memory in exchange for 15 MB less on disk and in memory-mapped pages.

Correctness: one test per grammar (`*_matches_stock`) compares the syntax tree and the full highlight event stream (FNV digests) of the stock and the packed grammar on a fixture that uses the grammar's external scanner: C++ raw strings, TypeScript and TSX template strings (TSX also JSX text), Ruby heredocs (squiggly, dash, quoted) and percent literals, PHP heredoc and nowdoc with the HTML text around `<?php ... ?>`, the nodes the HTML injection is attached to. The existing highlight, outline, fold and incremental tests pass unchanged. Windows and Linux are proved by the CI matrix of the pull request.

### Packed parse tables: Shell, Rust, Markdown, C (2026-12-30, #976, step 3)

The next largest grammars go through the same build glue, one list entry and one comparison test each; `build.rs` now also takes a grammar without an external scanner (C). The reason is start-up on Windows: on the owner's PC, creating the process took about as long as the size of the file suggests, roughly 5 ms per MiB (#663).

macOS arm64 release build (Apple M5), one build of each, base `49545f90`; the machine was not quiet (load about 7), which does not change sizes:

| What | before | packed | Change |
|---|---|---|---|
| Binary | 26,049,712 B | 23,209,824 B | −2.84 MB (−10.9 %) |
| Binary, gzip -9 | 11,264,199 B | 11,220,686 B | −0.04 MB: downloads stay the same |

First use on the same loaded machine (a quiet one can only be faster), medians of 3 runs of `cargo test -p text3-language --release -- --ignored first_use`:

| Grammar | Tables | In the binary | `language()` | First parse |
|---|---|---|---|---|
| Shell | 1.15 MB | 0.14 MB | 0.77 ms | 0.09 ms |
| Rust | 1.05 MB | 0.10 MB | 0.54 ms | 0.09 ms |
| Markdown, blocks | 0.22 MB | 0.02 MB | 0.15 ms | 0.09 ms |
| Markdown, inline | 0.20 MB | 0.03 MB | 0.15 ms | 0.23 ms |
| C | 0.52 MB | 0.05 MB | 0.32 ms | 0.10 ms |

The price is memory: after the first file of a language its tables stay as anonymous memory until the app closes, where the stock tables were file-backed pages the system could drop. Plain text is unchanged. Not measured: start-up and memory of the app itself, on any system; Windows and Linux sizes.
