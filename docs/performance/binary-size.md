## Binary size (2026-12-01)

Where the bytes of the release binary go, and what the release profile does about them (#310, D39). macOS arm64 binary of main `45a251b` (46.06 MB), measured with `cargo bloat --crates` on the `profiling` build (the release build with its symbols) and the Mach-O section sizes (`size -m`); grammar sizes from each grammar crate's compiled library.

| Part | Size | What it is |
|---|---|---|
| Tree-sitter parse tables | 24.2 MB | Data of the 28 grammar crates (29 languages): C# 7.1, C++ 3.4, TypeScript and TSX 2.9, Ruby 2.1, PHP 2.1, Bash 1.4, Rust 1.1, PowerShell 1.0, Markdown 0.8, Zig 0.7, C 0.6, R 0.5, Python 0.5, Java 0.4, JavaScript 0.4 MB, the rest below 0.3 MB each. No compiler setting changes them. |
| Machine code | 15.6 MB | Rust and C, by crate (MiB): std 2.6, Text³'s own crates 1.9, C code (grammar lexers and scanners, Tree-sitter runtime) 1.8, egui and epaint 1.1, font shaping (harfrust, skrifa, read-fonts) 1.0, image codecs (WebP, JPEG, TIFF for clipboard images on macOS, PNG) 1.0, naga 0.9, wgpu 0.8, rustls and ring 0.5, regex 0.4, comrak 0.2, winit 0.2, the rest in about 190 smaller crates. |
| Unwind tables | 1.8 MB | `__eh_frame`, `__gcc_except_tab`, `__unwind_info`: needed for panics to unwind (see below). |
| egui's built-in fonts | 1.4 MB | Ubuntu Light, Hack, Noto Emoji, emoji icon font. |
| Locales | 1.0 MB | 26 Fluent files, compiled in. |
| Other | 2.1 MB | Constants, strings, relocations, symbol stubs; icons 0.06 MB. |

Release profiles tried, macOS arm64 binary (same commit, clean build on an Apple M5). CPU times from a headless benchmark of the hot paths on the same machine (index and filter a 200 MB log, find in 50 MB, Tree-sitter highlighting of a 450 KB Rust file, Windows-1252 decoding, egui's first frame), medians of 3 alternating runs of 7, against main:

| Profile | Binary | Clean build | Hot paths |
|---|---|---|---|
| main: thin LTO, opt-level 3 | 46.06 MB | 64 s | — |
| fat LTO | 43.60 MB (−5.4 %) | 111 s | ±2 % |
| opt-level "s" | 43.97 MB (−4.5 %) | 49 s | not run |
| fat LTO, "s" | 39.83 MB (−13.5 %) | 87 s | highlighting +12 %, decoding 11×, first frame +27 % |
| fat LTO, "z" | 36.60 MB (−20.6 %) | 100 s | log filter about 1.8× (Linux VM) |
| fat LTO, "z", hot crates at 3 | 37.91 MB (−17.7 %) | 106 s | log index +18 %, decoding 3× |
| **fat LTO, application at 3, dependencies "z" except hot paths (shipped)** | **40.53 MB (−12.0 %)** | **103 s** | **within ±2 %; locales and icon +0.1 ms each** |

With fat LTO the whole program is optimized once more at the opt-level of the crate being linked (text3-app). At "s" or "z" that pass no longer vectorizes loops and inlines little, so opt-level 3 for single dependencies does not bring their speed back; with the application at 3 it does, and dependencies at "z" keep their small size. The same profile without the start-up group (text shaping, glyph rasterization, Fluent, PNG at "z") was 0.6 MB smaller but doubled egui's first frame (2.2 → 4.2 ms). Start-up of the shipped profile in the Linux VM (aarch64, Xvfb, `scripts/measure-startup.py`, 3 alternating rounds of 10 runs, medians per round): empty window 88/88/87 ms against main's 92/87/87 ms, 1 MB file 99/101/98 against 100/97/98 ms, 100 MB file 241/236/233 against 239/247/273 ms; peak memory 2 MiB lower.

Per platform, release binary and downloads from the Package workflow (main `45a251b` → this profile):

| Platform | Binary | Downloads |
|---|---|---|
| macOS arm64 | 46.05 → 40.53 MB (−12.0 %) | zip 12.86 → 11.08 MB, dmg 14.57 → 12.56 MB (−14 %) |
| Windows x86-64 | 51.76 → 45.57 MB (−12.0 %) | portable zip 14.22 → 11.85 MB (−17 %), installer 11.84 → 10.34 MB (−13 %) |
| Linux x86-64 | 56.39 → 48.37 MB (−14.2 %) | tar.gz 16.43 → 13.53 MB (−18 %), deb 12.69 → 10.82 MB (−15 %) |

wgpu is built with only the backend each platform draws with (Metal, Direct3D 12, Vulkan): eframe's `wgpu` feature compiled in all four and their shader translators. On macOS the others were already left out by the target, so the binary is unchanged there.

Not done:
- `panic = "abort"` (removes the unwind tables, about 2 MB): a panic in a background thread (syntax highlighting, find, word counts, file search) now ends only that thread; with abort it would close the editor with its unsaved edits.
- The parse tables are half the binary and only fewer languages, or grammars loaded from files beside the binary, would shrink them; neither is a build setting. Their zero-heavy tables compress well, so downloads are about a quarter of the binary.
- Duplicate crate versions (`cargo tree -d`: objc2 0.5/0.6, bitflags 1/2, hashbrown 0.15/0.16/0.17, windows-sys 0.52/0.59/0.61 and others) all come from egui, winit, glutin and AccessKit's own requirements; quick-xml 0.41 is a build-time macro only.
- egui's built-in fonts (1.4 MB): the interface uses them as fallbacks, so leaving them out changes how text looks.
- Build time: a clean release build takes about 40 s longer on the M5 (on the hosted runners, whose times vary: Windows 4.8 → 9.1 min, macOS 3.7 → 7.2 min, Linux 5.3 → 4.5 min per package job).
