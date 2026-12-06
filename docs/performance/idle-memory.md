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

macOS, measured since (2026-12-04, #309, Apple M5, release build in
Text³.app, empty window, footprint 5 s after the first frame, 11 runs):
53.4 MiB (53.5 with two drawables), 43.3 MiB with one; 33.3 MiB without the
drawables' IOSurface. Text³'s own data (font atlas, Fluent, wgpu and naga,
fonts) is about 3 MiB of it; its heap and AppKit share are the size of
TextEdit's or smaller. TextEdit 1.21 (5 runs, 6.5 s): 28.6–37.1 MiB,
median 32.0, with no drawable IOSurface and no GPU driver memory in its
process. The gap is the Metal path: 10.1 MiB per drawable, about 5 MiB
of GPU driver memory, 1.4 MiB of Metal buffers. The ≤ 30 MiB target is
restated as TextEdit + 15 MiB at 30 s (D45).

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

In front (#526, D48): the spare drawable is also freed while Text³ is
the active app, 4 s after the last frame during start-up (until that
first pause or the first input) and after 30 s with no frame later on.
Apple M5, macOS 27.2.1, release bundles of main `e919487` and the
branch, scratch profiles, `footprint -p` (IOSurface row), alternating
launches.

`scripts/measure-startup.py --runs 10 --idle-runs 5` against main (load
average 3–5): first frame, warm, empty window 113.7 → 117.4 ms (+3.3 %),
with Menlo 113.8 → 113.5 ms, 1 MB text 136.9 → 136.2 ms; idle footprint
at 30 s, empty 50.3 → 40.0 MiB, 4 KB Rust file 53.3 → 43.4, 1 MB text
53.2 → 43.8, 16 KB Markdown 63.1 → 51.3; at 5 s, empty 53.2 → 43.2.

| 8 s after launch, no input (1 s start-up rule, 20 launches each) | main | branch |
|---|---|---|
| Executable started directly | 20.2 MiB in 18, 10.1 in 2; footprint 54.1 MiB | 10.1 MiB in 20 of 20; 43.9 MiB |
| `open -n -a` | 10.1 MiB in 18, 20.2 in 2; 43.6 MiB | 10.1 MiB in 20 of 20; 43.7 MiB |

Full screen (one key, then the trim; long idle shortened to 1.5 s in a
traced build, 5 cycles each): LG 4K at 2560 × 1440 pt (5120 × 2880 px)
114.5 → 57.2 MiB of IOSurface; built-in panel 1512 × 982 pt 44.4 → 22.2
MiB.

Idle wake-ups (`proc_pid_rusage` interrupt wake-ups; package-idle
wake-ups were 0–16 on both; 5 launches each, load 4–21), main → branch:

| Phase | Wake-ups | CPU |
|---|---|---|
| One key after the start-up trim, then 40 s with nothing (branch trims at 30 s) | 34 → 33 | 0.2 → 0.2 ms |
| 60 s of editing: 5 keys 150 ms apart, then 3 s pause | 494 → 494 | 10.6 → 12.0 ms |
| Switching to Finder, first 5 s | 14 → 16 | 0.4 → 0.5 ms |
| In the background, the 60 s after that | 34 → 34 | 0.2 → 0.2 ms |

The checks run on one libdispatch timer source that frames move at
most every 50 ms; it fires once per pause, not every second while
frames keep coming. The two extra wake-ups on switching away are the
one frame and check described below.

The drawable on screen is no longer counted by the layer once the pool
is emptied. When two frames then come at once (switching to another app
draws two), the second makes another drawable while the window server
still holds the old one, and it holds it until the window draws again.
After a trim in front, switching away left 30.3 MiB in the background in
1 of 3 probe runs (and 1 of 1 measured above). So the first trim in the
background after a trim in front asks for one more frame, and the next
check trims again. After that: start-up trim then Finder 20 of 20, key,
trim, Finder 10 of 10, and key, trim, five keys, Finder 10 of 10 back to
10.1 MiB within 3 s. In the wake-up runs it was 10.1 MiB in 4 of 5 and
20.2 MiB in 1. Drawing once right after each trim in front instead was
tried and rejected: the window server then kept the old drawable, and
the window stayed at 20.2 MiB in front in 10 of 10.

Unlike after a return (#516), a trim in front gets no extra frame of its
own. Over 60 cycles of key → trim (long idle 1.5 s, LG, load 2–17) it
was 20.2 MiB after the key and 10.1 after the trim in 60 of 60 without
the frame, and the same with it (load 2–7). Switch-away-and-back test on
the final build (Finder and back, 2.5 s each, 60 returns, load 4–21):
10.1 MiB in Finder and 20.2 MiB back in 60 of 60. `screencapture -l`
before and after a trim gave identical files in 6 of 6.

Key to screen (Page Down at the HID tap, 10 MB log; traced build with
the trim switchable, `docs/performance/present-latency-492.patch`):

- Keys 300 ms apart, no trim in between (drawable `presentedTime`, 3
  runs × 22 keys per case, final build): ProMotion 13.9 → 14.4 ms median
  (p95 25.3 → 28.2), LG 4K 60 Hz 24.2 → 21.4 ms (p95 47.5 → 46.9).
- After an idle, `presentedTime` cannot be used: the presented handler
  reports 0 ("not shown") for the key's frames in almost every case even
  though ScreenCaptureKit sees the window change 20–45 ms after the key.
  These rows use ScreenCaptureKit (`displayTime` of the first captured
  frame that changed, key-up 300 ms after key-down).
- Key 4 s after the previous one, 1.5 s after a trim (3 runs × 7 keys):
  ProMotion 28.0 → 12.9 ms median (p95 46.2 → 28.9), LG 20.5 → 20.7 ms
  (p95 60.7 → 37.9). No cost.
- The same in full screen (2 runs × 7 keys), where the key's frame makes
  the whole new drawable: LG 4K (56 MiB) 30.8 → 34.1 ms (p95 49.4 →
  51.2), built-in panel (22 MiB) 33.0 → 32.7 ms (p95 43.2 → 39.1).
- Key 0.2 s after a trim, 1.5 s after the previous key (3 runs × 10
  keys): ProMotion 10.8 → 12.8 ms (p95 28.2 → 46.1), LG 18.3 → 20.6 ms
  (p95 28.6 → 29.1). The 4 s and 30 s pauses make this case rare.
- First key after launch, about 3.6 s after the start-up trim (5 runs per
  case, 5 s rule): ProMotion 92.4 → 89.7 ms, LG 80.6 → 73.3 ms; the first
  key of a process is slow either way.

Fix candidates, ranked by expected saving on the target systems:

| # | Candidate | Saving | Risk |
|---|---|---|---|
| #326, #526 | macOS: the spare Metal drawable is freed while Text³ is in the background (done), and in front 4 s after start-up and after 30 s idle (#526, D48); footprint breakdown still open | measured −10 MiB in the background and when idle in front at the default size (width × height × 4 B: 56 MiB full screen on 5K) | low: one extra frame a second after each return |
| #327 | Windows PC: working set by module, OpenGL against Direct3D 12 | unknown; the OpenGL driver DLL is the likely bulk of the 20 MiB above the VM | medium: renderer default (#95 flicker) |
| #324 | Cap the glyph atlas at 2048–4096 px wide | measured −3.5 MiB Linux, −1.9/−2.5 MiB Windows; est. −3 to −7 MiB macOS | low: more atlas rows, overflow with many glyphs |
| #325 | Load the spell checker only when a tab has words | measured −4.2 MiB Linux, −1.4 MiB Windows, empty window only | low: first word marked a moment later |

The libLLVM, llvmpipe and WARP rows exist only without a graphics
driver; on a GPU desktop the driver takes their place (on the Windows PC
the OpenGL driver DLL, not measured), and a CPU renderer (#292) would
remove them. Windows working set by module:
`scripts/bench/wsmap.ps1`.

### Start-up GPU memory (macOS, 2026-12-04)

Issue #527. Apple M5, 24 GB, macOS 27.2.1; Text³ main `0a8a591`, release
build in Text³.app, started with `scripts/measure-startup.py`'s environment
and a fresh scratch profile, no input, one process at a time. The
footprint peaks at about 128 MiB in the first second. 74 MiB of that is
the Apple GPU driver's, not Text³'s, wgpu's, egui-wgpu's, the font
atlas's or a staging buffer's: the driver keeps one command pool for the
blit and compute channel and one for the render channel, allocates each
the first time a command buffer using that channel is committed, and
frees both about 1 s after the last submission. A 60-line Swift program
using Metal directly (no wgpu, no window) shows it, reading its own
`footprint` after each step ("Owned physical footprint (unmapped)
(graphics)"; the same to 0.1 MiB over 3 or more runs):

| Step | GPU driver memory |
|---|---|
| Device and command queue (default, or `maxCommandBufferCount` 2, 64 or 4096 as wgpu-hal uses) | 0.0 MiB |
| Shader library and render pipeline compiled | 0.0 MiB |
| Blit encoder made and encoded, not committed | 0.0 MiB |
| **First commit with a blit encoder** (512 KiB `fillBuffer`) | **+28.5 MiB** |
| **First commit with a render encoder** (64 × 64 target) | **+38.5 MiB** (and untagged unmapped +1.5–3.0, IOAccelerator +2.3) |
| Compute encoder instead of blit | +28.5 MiB: the same pool as blit |
| Blit and render in one command buffer | 67.0 MiB = 28.5 + 38.5 |
| Idle afterwards | freed 0.75–1.0 s after the last commit |
| A commit every 0.5 s or 0.9 s for 4 s | held throughout, freed 1 s after the last one |
| A frame after the pools were freed | both allocated again at once (+67 MiB) |

The pool sizes do not depend on the queue size or the render target
size, and the memory comes at commit, not when the encoder is made.
Text³ fits the pattern (Metal System Trace, one launch): its own Metal
resources peak at 22.5 MiB (about 2.4 MiB of buffers and textures plus two
10.1 MiB drawables); its first three submissions are blit only (wgpu-core's
zero-buffer clear from `Queue::new`, then the atlas and buffer uploads);
every frame has a blit (egui-wgpu's `write_buffer` goes through a staging
copy) and a render encoder; nothing is submitted after the first 90 ms
or so. 28.5 + 38.5 + about 3 untagged + about 2 IOAccelerator ≈
72–74 MiB, the measured start-up peak.

40 plain launches, footprint sampled continuously from spawn to the
first frame + 6 s, then at + 10, + 20 and + 30 s (load average 1.1–11.9):

| | Median | p95 | Min | Max |
|---|---|---|---|---|
| First frame (s after spawn) | 0.14 | 0.18 | 0.12 | 0.46 |
| Peak footprint (MiB) | 128.3 | 128.7 | 118.0 | 135.0 |
| Peak GPU driver memory (MiB) | 74.0 | 74.0 | 74.0 | 74.8 |
| Pools freed at first frame + (s) | 1.11 | 1.30 | 1.06 | 1.35 |
| Footprint at first frame + 5 s (MiB) | 53.6 | 54.1 | 43.5 | 58.2 |
| Footprint at first frame + 30 s (MiB) | 50.3 | 50.9 | 40.3 | 51.9 |

Pools still held at 5 s: 0 of 40; at 30 s: 0 of 40; allocated again
later: 0 of 40. (Two runs in the #309 breakdown held them at 5 s; both
were in a round with a test library loaded, and any later frame keeps or
brings back the pools.)

- **Read idle memory at 30 s.** A further 3.0 MiB of untagged driver
  memory ("Owned physical footprint (unmapped)") was held at 5 s in 40 of
  40 runs and gone by 30 s in 40 of 40 (it leaves between 10 and 20 s).
  Since 2026-12-04 macOS idle memory is read 30 s after the first frame
  (`scripts/measure-startup.py`, which keeps the 5 s reading beside it;
  D45). Earlier macOS idle figures on this page and in docs/BENCHMARKS.md
  were read at 5 s and include those 3 MiB.
- **Typing (inferred, not measured).** Text³ submits blit and render work
  in every frame, so each burst of input after 1 s or more of idle brings
  the 67 MiB back for about 1 s: footprint while typing is about idle +
  70 MiB. In the Swift program the first frame after the pools were freed
  took 1.0–4.7 ms (median of 6 about 2.1) against 0.48 ms warm (p95
  0.80); that includes the GPU clocking up.
- **What Text³ could change.** The render pool comes with any Metal
  drawing. The blit pool goes only if Text³ never commits a blit or
  compute encoder: no zero-buffer clear in wgpu-core's `Queue::new`,
  texture uploads with `replaceRegion` instead of a staging copy, and
  vertex and index data in mapped shared buffers instead of `write_buffer`.
  That is a patched wgpu for 28.5 MiB of peak for about 1 s; not done
  (#527). It would be a separate issue and a G5 decision, only if the
  peak becomes a goal.
- **TextEdit** has no GPU driver memory at any point of its launch; its
  peak footprint is 36.6 MiB (median of 5).
