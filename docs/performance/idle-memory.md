## Where idle memory goes (2026-12-01)

Issue #309, step 1. Text³ commit `45a251b`. Where the memory of a Text³
window sits once start-up is over, empty and with a 2000-line text file
(the editor comparison's start file), in the two VMs; macOS is estimated
from earlier measurements, not measured again.

Method, Linux: Ubuntu 24.04 ARM64 VM (4 cores, 8 GB), Xvfb 1280x900 with
openbox, OpenGL (glow) on Mesa llvmpipe, `--profile profiling` build.
Mappings from `/proc/<pid>/smaps` 8 s after start (5 runs per case,
medians, spread under 1 MiB). Heap owners from `valgrind --tool=massif`
(`vgdb detailed_snapshot` at idle, threshold 0.01 %), each allocation
given to the first known component on its stack. Windows: Windows 11
ARM64 VM, Direct3D 12 WARP (no GPU driver; `TEXT3_RENDERER=wgpu`;
before the VM had OpenGL, 2026-12-02), release
build, working set from `QueryWorkingSet` mapped to loaded modules,
10 s after start. Savings: a throwaway build with the font atlas limited
to 2048 px wide (`max_texture_side` in `raw_input_hook`) and the spell
checker off (`spelling_language` set to a missing language), A/B on the
same binary.

| Owner | Linux VM, empty | Linux VM, 2000 lines | How measured |
|---|---|---|---|
| **Resident (RSS)** | **130.9 MiB** | **133.4 MiB** | smaps_rollup |
| Anonymous (the app's own, D34) | 43.5 MiB | 45.9 MiB | smaps_rollup |
| libLLVM, llvmpipe's JIT (shared library) | 56.2 MiB | 56.2 MiB | smaps |
| Other Mesa, GL and X libraries (libgallium …) | 14.0 MiB | 14.0 MiB | smaps |
| `text3` binary, pages read | 16.9 MiB | 17.0 MiB | smaps (clean, file-backed) |
| Other shared libraries | 7.9 MiB | 7.9 MiB | smaps |
| X shared memory (window image) | 2.5 MiB | 2.5 MiB | smaps |
| *Heap, by owner (live bytes):* | | | massif |
| Mesa: GL context (llvmpipe) | 27.7 MiB | 27.7 MiB | |
| Mesa: rasteriser threads, LLVM | 8.1 MiB | 8.1 MiB | |
| Mesa: shaders, draw buffers, surface | 3.3 MiB | 3.9 MiB | |
| Mesa: copy of the font atlas texture | 2.0 MiB | 2.0 MiB | |
| Font atlas, CPU image (16384 × 32 px RGBA) | 2.0 MiB | 2.0 MiB | |
| Spell checker (Hunspell en_US, spellbook) | 4.2 MiB | 4.2 MiB | |
| X11, xkb, winit | 0.7 MiB | 0.7 MiB | |
| Fluent locales (en-US bundle) | 0.5 MiB | 0.5 MiB | |
| egui state, galleys, tessellation | 0.1 MiB | 0.3 MiB | |
| System font fallback (fontique, fontconfig) | 0.2 MiB | 0.2 MiB | |
| Fonts parsed (egui defaults) | < 0.1 MiB | < 0.1 MiB | |
| Document (rope), recovery, session | < 0.1 MiB | 0.1 MiB | |
| Tree-sitter | 0 | 0 | not loaded for .txt |
| Other (Text³ shell, AT-SPI, below threshold) | 0.9 MiB | 0.9 MiB | |
| Threads | 18 | 18 | 4 llvmpipe, 1 Mesa disk cache, 2 AT-SPI (zbus), 4 Text³ workers, 7 others |

Massif counts bytes allocated: the heap and anonymous mappings in RSS
(34 MiB) are less than the 49.5 MiB live, so part of what is allocated,
most of it Mesa's, is never written. Measured savings, Linux VM,
anonymous memory (medians of 5): font atlas 2048 px wide −3.5 MiB (empty and file); no spell
checker −4.2 MiB empty, −5.8 MiB with the file; both −7.7 / −9.3 MiB.

| Owner | Windows VM, empty | Windows VM, 2000 lines | How measured |
|---|---|---|---|
| **Working set** | **71.1 MiB** | **73.2 MiB** | 5 runs, median |
| Private working set | 16.5 MiB | 18.0 MiB | performance counter |
| Loaded images (69 DLLs and the exe), shareable | 47.3 MiB | 47.6 MiB | QueryWorkingSet, one run |
| … `text3.exe` | 6.5 MiB | 6.7 MiB | |
| … OneCoreUAPCommonProxyStub.dll (COM proxies) | 6.3 MiB | 6.3 MiB | |
| … Direct3D: WARP, D3D12, d3dcompiler, dxgi, shader cache | 9.8 MiB | 9.8 MiB | |
| … spell checker (MsSpellCheckingFacility.dll) | 1.0 MiB | 1.0 MiB | |
| … shell32, windows.storage, explorerframe | 2.0 MiB | 2.0 MiB | |
| Other private memory (heap, WARP's buffers and textures) | 13.8 MiB | 15.0 MiB | QueryWorkingSet |
| Other shareable (mapped files, sections) | 9.7 MiB | 9.9 MiB | QueryWorkingSet |

Measured savings, Windows VM, working set (medians of 5): font atlas
2048 px wide −1.9 / −2.5 MiB, no spell checker −1.4 / −1.5 MiB, both
−3.1 / −3.5 MiB. Private bytes (275 MiB) are WARP's reservations, not
memory in use.

macOS (estimated, not measured; the footprint after start with the file
is 45.6 MiB against TextEdit's 30.3): two Metal drawables for a window of
960 × 712 pt (content 960 × 680) at 2× are 2 × 10.0 MiB (wgpu keeps `maximum_frame_latency + 1`
= 2; CAMetalLayer allows no fewer; measured 2026-12-03 while pressing
keys: IOSurface 20 MB, footprint 148 MB with a 10 MB file open; a third
drawable added 10 MB and was not taken, D44), the font atlas is 16384 px wide (Metal's
limit) and at 2× at least 32 px high, 2–4 MiB on the CPU plus the same
again as a texture, and Text³'s own heap was about 3 MB on 2026-11-27
(`malloc_history`). The rest is AppKit, Metal and NSSpellChecker, much
of which TextEdit pays too (not measured).

macOS Metal drawables, measured (2026-12-04, #326): Apple M5, macOS
27.2.1, window 960 × 712 pt (content 960 × 680) at 2×, so one drawable is 1920 × 1360 × 4 B =
10.0 MiB; `footprint -p`, IOSurface row. After start with no input the
window holds one drawable; after any input, or one switch to another app
and back, it holds two for good (IOSurface 20 MiB, footprint 68–69 MiB).
Freeing the spare one while Text³ is in front was rejected: the first key
after each pause then reached the screen about one refresh later on
ProMotion (9.4 → 18.7 ms median). Since #326 (part of) it is freed one
second after the last frame while another app is active or the window is
minimized or covered (IOSurface 20 → 10 MiB, footprint 69 → 59 MiB), at
no cost to keys after coming back (QA, 20 keys × 5 runs per display).
Coming back draws a few frames within milliseconds, and when the second
one came before the window server had let go of the old drawable, that
one stayed alive next to two new ones until the window drew again (30 MiB
in 3–4 of 60 returns). The window therefore draws one more frame a second
after it is back. Switch-away-and-back test (Finder and back, 2.5 s each,
12 cycles × 5 runs per display, release build, load 2.5–4.9): back in
Text³ 20 MiB in 60 of 60 returns on the LG 4K (60 Hz) and 60 of 60 on
the built-in ProMotion panel, in the other app 10 MiB in all 120.

Fix candidates, ranked by expected saving on the target systems:

| # | Candidate | Saving | Risk |
|---|---|---|---|
| #326 | macOS: the spare Metal drawable is freed while Text³ is in the background (done); two stay while it is in front; footprint breakdown still open | measured −10 MiB in the background at the default size (width × height × 4 B: 56 MiB full screen on 5K); none in front | low: one extra frame a second after each return |
| #327 | Windows PC: working set by module, OpenGL against Direct3D 12 | unknown; the OpenGL driver DLL is the likely bulk of the 20 MiB above the VM | medium: renderer default (#95 flicker) |
| #324 | Cap the glyph atlas at 2048–4096 px wide | measured −3.5 MiB Linux, −1.9/−2.5 MiB Windows; est. −3 to −7 MiB macOS | low: more atlas rows, overflow with many glyphs |
| #325 | Load the spell checker only when a tab has words | measured −4.2 MiB Linux, −1.4 MiB Windows, empty window only | low: first word marked a moment later |

The libLLVM, llvmpipe and WARP rows exist only without a graphics
driver; on a GPU desktop the driver takes their place (on the Windows PC
the OpenGL driver DLL, not measured), and a CPU renderer (#292) would
remove them. Windows working set by module:
`scripts/bench/wsmap.ps1`.
