# Benchmarks

## Start-up and memory (2026-11-27)
Method: `scripts/measure-startup.py --baseline <old build>` (TESTING.md),
release profile (thin LTO), Rust 1.100.0, macOS 27.2.1, Apple M5 MacBook
Pro, 24 GB, internal SSD. Branch perf/startup-measure on dc101bf.
Scratch profile (TEXT3_CONFIG_DIR/TEXT3_RECOVERY_DIR, never the real
one), TEXT3_LOCALE=en-US, 960×680 pt window on a 2× display. 20 timed
runs per case (5 for 100 MB) plus 3 idle runs; baseline and candidate
launches alternate. The machine was busy with unrelated work (load
average 15–24), so absolute times run 10–30 % above an idle machine;
on a quieter run the same build showed warm median 148 ms. Datasets:
4 KB generated Rust, 1 MiB and 100 MiB generated ASCII log lines (fixed
generator in the script). Times: from spawning the process to the first
frame on screen (with a file: the first frame showing its text). Peak
RSS from `/usr/bin/time -l` up to that frame; idle RSS from `ps` 5 s
later, and the largest RSS sampled every 50 ms in between.

Baseline = dc101bf plus the probe only; candidate = this branch.
Median / p95:

| Case | Baseline | Candidate | Budget |
|---|---|---|---|
| Empty window, warm | 145.8 / 154.7 ms | 134.9 / 150.2 ms | warm ≤ 250 ms: met |
| Empty window, cold-ish | 1021 / 1087 ms | 986 / 1053 ms | cold p95 ≤ 500 ms: missed (see below) |
| Empty window, cold-ish, in-process only | 141 / 169 ms | 134 / 157 ms | — |
| Editor font set (Menlo), warm | 165.0 / 210.0 ms | 133.6 / 140.2 ms | met |
| 4 KB Rust file, warm | 178.6 / 208.1 ms | 165.3 / 183.7 ms | met |
| 1 MB text file, warm | 210.5 / 372.6 ms | 202.9 / 253.8 ms | — |
| 100 MB text file, warm | 586.6 / 607.1 ms | 561.7 / 604.2 ms | ≤ 2 s: met |
| Empty window, idle RSS | 109.1 MiB | 108.0 MiB | ≤ 100 MiB: missed by 8 MiB |
| Editor font set, idle RSS (largest seen) | 533.1 MiB (533.5) | 110.2 MiB (111.0) | missed by 10 MiB |
| 1 MB file, idle RSS | 111.8 MiB | 110.4 MiB | — |
| 100 MB file, peak / idle RSS | 413 / 322 MiB | 411 / 222–322 MiB | — |
| Empty window, peak footprint | 60.4 MiB | 59.5 MiB | — |

Where the time goes (candidate, warm, from `main`): settings 0.05 ms;
localization, recovery folder and command-line files 3–4 ms (1 MB file
7 ms, 100 MB 222 ms to read and decode); eframe creating the window,
NSApplication and the wgpu/Metal device 85–100 ms; app state < 0.1 ms;
first layout 6 ms; paint and present 30 ms. About 9 ms pass before
`main` (exec, dyld). A Time Profiler trace of the main thread
(`xctrace`) agrees: AppKit window creation, wgpu set-up and Core
Animation commit dominate; Text³'s own code is a few ms.

Fixed on this branch:
- The editor font setting (Settings › Appearance › Font) read every system
  font file in full to find the family: about 600 MB on macOS (Apple
  Color Emoji alone is 192 MB). With a font set, RSS went to about
  530 MB on every start and stayed there for several seconds; this is
  where the earlier "empty window ~139 MB" (and worse) came from. fontdb
  now memory-maps each file just long enough to read its names
  (`memmap` feature; memmap2 was already in the tree via egui's system
  font fallback): 533 → 110 MiB, and start-up with a font set no longer
  competes with the scan (p95 210 → 140 ms).
- The first frame waited 20–35 ms for egui's system font list: the "+"
  button's tooltip text was formatted every frame, and formatting a
  shortcut checks the font has ⌥, which the built-in fonts lack. The
  tooltip is now formatted only when shown (the accessible description
  is formatted without the glyph check). Window → first frame 76 → 48 ms
  median in a 30-pair alternating run.
- The macOS menu bar is built at the start of the second frame instead
  of before the first (muda takes about 12 ms; ~5 ms off the first
  frame, the rest overlapped with waiting for the display).
- Inside Text³.app the Dock icon is left to the bundle instead of being
  replaced by the decoded 256 px PNG (saves the decode and a 2 MB image;
  not visible in these numbers, which run the bare binary).

Budgets missed, and why:
- Cold-ish p95 (1053 ms): 860 ms of it is before `main`. macOS checks a
  never-run executable on its first launch (the 46 MB binary; 300–500 ms
  on a quiet machine, 860 ms under this load). That happens once per
  installed or updated binary; stripping symbols (46 → 43 MB) did not
  change it. In-process time is 134 / 157 ms. A true cold start (file
  cache dropped, after reboot) needs root (`purge`) and was not measured.
- Idle RSS 108 MiB: Text³'s own heap at idle is about 3 MB (font atlas
  1 MB; `malloc_history`). The rest is platform: two 10 MB Metal
  drawables for a 2× window (IOSurface 20 MB), AppKit, Core Animation,
  LaunchServices and Metal, plus shared system library pages that RSS
  counts. The private footprint (Activity Monitor's "Memory") is 59 MiB.
  Getting RSS under 100 MiB would mean dropping a swapchain buffer or the
  GPU renderer; not done.

Not measured locally at the time: Windows and Linux (Linux comparison
below, 2026-11-30); typing latency; 10 GB log mode.

## Linux: Text³ and other editors (2026-11-30)
Superseded by docs/PERFORMANCE.md ("Compared with other editors: Linux"),
measured with `scripts/bench/editors.py` (#290): more editors (Sublime
Text, VS Code) and more than start-up. This run's script wrote Text³'s
settings without their header line, so Text³ also showed its first-start
default-apps offer while it was measured. Kept for the memory breakdown.

Method: `scripts/bench/compare-linux.py --runs 10 --settle 5` (since removed) in the Linux
test VM (docs/TESTING.md "Virtual machines"): Ubuntu 24.04 ARM64, kernel
6.8, 4 vCPU, 8 GB, UTM on an Apple M5, under Xvfb (1280×900, software
rendering, no GPU) with openbox. Text³ 0.2.2 release build of main after
batch 3 (#267), drawing with wgpu, Linux's default before #290 (adapter
not recorded). Every app is started the same way with a 2000-line text
file, a fresh scratch HOME/XDG profile and its own D-Bus session; one
discarded warm-up launch, rounds alternate the order. Window = spawn to
the first viewable window naming the file (X server polled every 1 ms).
Idle RSS = the editor's processes summed after 5 s idle. Size: Text³ is
its single binary; the others are the package's own Installed-Size
without the GTK/Qt/KDE libraries they load from the system, so sizes are
not like for like. Raw data: bench/results/2026-11-30-compare-linux-vm.json.

| Editor | Version | First window, median / p95 | Idle RSS | Size |
|---|---|---|---|---|
| Text³ | 0.2.2 | 183 / 315 ms | 189 MiB | 55.3 MiB (binary) |
| Geany | 2.0 | 268 / 300 ms | 75 MiB | 3.9 MiB (+ GTK) |
| Mousepad | 0.6.1 | 296 / 344 ms | 118 MiB | 2.0 MiB (+ GTK) |
| gedit | 46.2 | 317 / 586 ms | 154 MiB | 1.7 MiB (+ GTK) |
| Kate | 23.08.5 | 420 / 584 ms | 117 MiB | 8.9 MiB (+ Qt/KDE) |
| GNOME Text Editor | 46.3 | 556 / 804 ms | 349 MiB | 1.5 MiB (+ GTK) |

Reading: Text³ shows its window first (median), with a wider spread than
Geany and Mousepad (p95 315 ms). Its memory is the second highest:
189 MiB under software rendering, against 108 MiB idle RSS on macOS with
Metal. A breakdown of one Text³ process with a small file
(`/proc/<pid>/smaps_rollup`, 6 s after start): RSS 171 MB, of which
anonymous (Text³'s own heap, font atlas and the rasteriser's buffers)
52 MB and file-backed 83 MB PSS: shared libraries, mostly Mesa's software
rasteriser (libLLVM) and the ten Vulkan drivers the loader opens when it
looks for a device. With a GPU driver those pages are not llvmpipe's, and
other apps on the desktop share them; the GTK editors' RSS likewise
counts the GTK and GL libraries they map. A VM under Xvfb is not a desktop with a GPU; compare these numbers
with each other, not with the Mac table. Windows comparison: below.

## Windows: Text³, Notepad++ and Notepad (2026-11-30)
Superseded by docs/PERFORMANCE.md ("Compared with other editors:
Windows"), measured with `scripts/bench/editors.py` (#290); this run also
had the default-apps offer showing (settings written without the header).

Method: `scripts/bench/compare-windows.ps1 -Runs 10 -Settle 5` (since removed) in the
Windows test VM: Windows 11 Pro ARM64, 4 vCPU, UTM on an Apple M5, no GPU
driver (OpenGL 1.1 until GLOn12 came on 2026-12-02, docs/TESTING.md;
Direct3D through the WARP software adapter), run as an
interactive scheduled task in the desktop session. Text³ 0.2.2, release
build of main 0b29acf for aarch64-pc-windows-gnullvm; Notepad++ 8.9.9.1
portable ARM64 (SHA-256 checked against the release's checksum file),
`-multiInst -nosession`; Windows Notepad 11.2609.11.0. The same 2000-line
CRLF text file, one discarded warm-up per app, rounds alternate the order.
Window = start to the first visible window naming the file (EnumWindows
every 1 ms). Memory = the window's process after 5 s idle: working set and
private bytes. Size: Text³ executable, Notepad++ portable folder, Notepad
package folder. Raw data: bench/results/2026-11-30-compare-windows-vm.json.

| Editor | Version | First window, median / p95 | Working set | Private bytes | Size |
|---|---|---|---|---|---|
| Notepad++ | 8.9.9.1 | 211 / 287 ms | 49 MiB | 16 MiB | 27.4 MiB |
| Text³ | 0.2.2 | 225 / 278 ms | 63 MiB | 276 MiB | 48.8 MiB |
| Notepad | 11.2609.11.0 | 246 / 443 ms | 112 MiB | 41 MiB | 23.9 MiB |

Reading: Notepad++ shows its window 14 ms sooner at the median; Text³ has
the lowest p95. Text³'s time includes a failed OpenGL start and a second
process with wgpu (the fallback added in #268), which a machine with a
graphics driver does not pay. Its working set is between the two, but its
private bytes (276 MiB) are far the highest: committed memory, most of it
not touched (working set 63 MiB). Likely Direct3D's WARP rasteriser and
wgpu's buffers; not investigated yet. As on Linux, a GPU-less VM is not a
typical desktop; compare these numbers with each other only.

## Page Down frame, headless and Linux VM (2026-12-01, #311)
What the frame after a Page Down costs Text³ itself, in a 10 MB file (the
`pagedown-10mb` file of `scripts/bench/workloads.py`, a .txt, so spelling
is checked). main = e498100; branch = this change (per-line spelling
results kept between frames).

Headless, Apple M5, macOS 27.2.1, release: `cargo test -p text3-app
--release --bin text3 pagedown_frame_times -- --ignored --nocapture`
(crates/text3-app/src/shell/frame_bench.rs): the whole window's `ui`
(both passes) and the tessellation of its shapes, 1000 × 700 pt at 2 px
per point, no window or GPU; 200 frames each, five runs alternating the
kept results switched off (main's behaviour, a temporary switch) and on,
per-frame p50 / p95, median run:

| Frame | main | branch |
|---|---|---|
| Page Down, `ui` | 0.63 / 0.80 ms | 0.43 / 0.58 ms |
| Page Down, tessellation | 0.03 / 0.04 ms | 0.03 / 0.03 ms |
| Pointer move, `ui` | 0.20 / 0.21 ms | 0.07 / 0.08 ms |
| Typing a character, `ui` | 0.63 / 0.66 ms | 0.63 / 0.67 ms |

Ubuntu 24.04 VM (4 cores, Mesa llvmpipe, glow), `xvfb-run
scripts/bench/workloads.py --runs 3 --only pagedown-10mb type-10mb
scroll-10mb`, two rounds alternating main and branch (both with the
driver's focus fix below), medians of the rounds' medians:

| Workload | `ui` p50 / p95, main → branch | frame p50 / p95, main → branch |
|---|---|---|
| pagedown-10mb (200 pages) | 0.66 / 0.72 → 0.47 / 0.53 ms | 3.87 / 4.63 → 3.77 / 4.48 ms |
| type-10mb (200 characters) | 0.75 / 1.08 → 0.69 / 1.00 ms | 4.10 / 4.95 → 4.03 / 4.81 ms |
| scroll-10mb (40 lines × 200) | 0.68 / 0.77 → 0.58 / 0.74 ms | 4.10 / 4.92 → 4.02 / 4.77 ms |

Peak memory unchanged (144–148 MiB). Reading: Text³'s own work in the
Page Down frame is about half a millisecond on an M5, so the 20 ms
measured from key to screen on the M5 (editor comparison, 2026-11-30)
is almost all event delivery, presenting and compositing. Where the
frame still goes (`sample` of `pagedown_profile_loop`): laying out the
new rows' text (about 40 %, mostly egui's shaping), the line numbers'
text (10 %), the rest of the window. Before this change spell check read
and checked every visible line (± 20) on every frame, two passes per
Page Down: a third of the Page Down frame and most of an idle one.

Driver fix found on the way: until this change the workload driver's
keys and text never reached the editor where the window had no focus
(Xvfb without a window manager, sessions started over ssh). The type and
scroll results of CI's ubuntu-latest and windows-11-arm jobs (main,
2026-12-01) and of the Linux and Windows VM runs of 2026-11-28 show
`inserted` / `lines_moved` 0, i.e. they measured idle frames; macOS and
windows-latest moved and typed. The driver now marks its frames
focused.

## Page Down frame: reading the rows' lines (2026-12-03, #311)
Second slice of #311. Where the Page Down frame went on main 11264d8
(`sample` of `pagedown_profile_loop`, `--profile profiling`, Apple M5,
headless as above): egui's text layout and shaping of the new page's rows
and line numbers about half of the frame, Text³'s own rope lookups about
a fifth (every drawn row asked the rope for its line's start four times
and its content end twice; in a 10 MB rope each lookup counts line breaks
from the start of a chunk), the first of the two passes (the one egui
discards, #290) a third. The change asks once per row (`LineWalker`,
text3-core: a row's line comes with its start, content end and text; the
next line starts where the previous ended, so it needs no start lookup),
and the fold check uses that start instead of looking it up. It never
reads a line to its end, so a very long line, drawn clipped to the
columns in view, stays as cheap as before.

`cargo test -p text3-app --release --bin text3 pagedown_frame_times
long_line_frame_times -- --ignored --nocapture`, the same bench binary
built from main 11264d8 and from this branch, five runs alternating,
per-frame p50 / p95, median run; load average 5.1 at the start, 4.6 at
the end. *First pass* runs from the start of `ui` to the start of egui's
second pass, so it includes egui's switch between passes. The long-line
files are a single line of the same log text with spaces for line
breaks (plus a short last line), unwrapped, named .log (no spell check,
see below):

| Frame | main | branch |
|---|---|---|
| Page Down, `ui` (both passes) | 0.415 / 0.464 ms | 0.362 / 0.406 ms (−13 %) |
| … first pass incl. pass switch | 0.149 / 0.169 ms | 0.123 / 0.140 ms |
| Page Down, tessellation | 0.030 / 0.032 ms | 0.030 / 0.034 ms |
| Page Down, `ui` + tessellation | 0.445 / 0.496 ms | 0.392 / 0.439 ms (−12 %) |
| Pointer move, `ui` | 0.070 / 0.075 ms | 0.044 / 0.046 ms (−37 %) |
| Typing a character, `ui` | 0.638 / 0.677 ms | 0.605 / 0.639 ms (−5 %) |
| 10 MB single line, pointer move | 0.034 / 0.035 ms | 0.031 / 0.033 ms |
| 10 MB single line, Page Down | 0.060 / 0.069 ms | 0.058 / 0.064 ms |
| 100 MB single line, pointer move | 0.032 / 0.032 ms | 0.030 / 0.032 ms |
| 100 MB single line, Page Down | 0.059 / 0.066 ms | 0.057 / 0.068 ms |

Found on the way, not changed here: the same 10 MB line in a .txt file
(spell checked) costs 163 ms per frame on main, 1.6 s at 100 MB: the
spell check reads the whole line and splits it into words again on
every frame, and never keeps the result, because its 4 ms budget per
frame runs out before the last word.

The window itself (`scripts/bench/workloads.py --binary`, release
builds of main and of this change's first version, which read the
lines with ropey's line iterator; M5, wgpu Metal): two rounds of 5 runs alternating
main/branch/branch/main (load 12.6 falling to 3.2), then 10 single runs
interleaved per workload (load 2.8–3.3). The per-frame `ui` time of
these runs moves between 0.4 and 2.3 ms from run to run on the same
binary (the display's pacing and the CPU's clock), more than the
difference above, so they show no regression rather than the gain:
interleaved medians main → branch, `ui` p50 / p95: pagedown-10mb 1.77 /
2.50 → 1.71 / 2.35 ms, scroll-10mb 1.71 / 3.35 → 1.67 / 2.77 ms,
type-10mb 2.01 / 2.92 → 1.72 / 2.72 ms. Opening (10 runs each): 10 MB
shown 68.9 → 66.7 ms, 100 MB 190.3 → 187.4 ms; peak memory unchanged
(open 100 MB 225 MiB).

What is left in the frame is egui's: about 80 % of the second pass is
laying out the new rows and line numbers (HarfRust shaping, glyph
lists), the rest of the window is drawn twice (the discarded pass). The
whole frame is about 0.4 ms of the 17–20 ms from key to screen measured
on this machine (#311 comments: event delivery about 3.4 ms, presenting
to the screen about 11.5 ms), so the frame alone cannot bring Page Down
under VS Code's 7.4 ms.

## Markdown preview frame, headless (2026-12-03, #387)
What a frame with a Markdown tab in Split costs, on the generated
Markdown of `scripts/measure-startup.py`'s `1mb.md` at four sizes (2 MiB
less 4 KiB, so typing stays under `MAX_PREVIEW_BYTES`). main = 31131e0;
branch = the preview laying out only the blocks in view.

Headless, Apple M5, release: `cargo test -p text3-app --release --bin
text3 preview_frame_times -- --ignored --nocapture`
(crates/text3-app/src/shell/preview_bench.rs): the whole window's `ui`
and tessellation, 1200 × 800 pt at 2 px per point, Split picked so every
size shows the preview; 60 frames each, p50 (p95):

| Frame | 64 KiB main → branch | 256 KiB | 1 MiB | 2 MiB |
|---|---|---|---|---|
| Pointer move | 3.01 → 0.14 ms | 17.70 → 0.13 ms | 79.49 → 0.35 ms | 165.02 → 0.45 ms |
| Wheel scroll | 3.00 (3.04) → 0.15 (0.28) ms | 17.79 (18.88) → 0.13 (0.28) ms | 79.65 (84.19) → 0.30 (0.66) ms | 165.17 (169.05) → 0.31 (0.76) ms |
| Typing a character | 5.04 → 1.99 ms | 27.48 → 7.47 ms | 109.92 → 29.00 ms | 223.05 → 58.84 ms |
| First preview frame | 42.8 → 26.9 ms | 77.2 → 18.0 ms | 285.7 → 28.1 ms | 582.4 → 56.0 ms |

Resize (the window narrowed a point a frame, 60 frames, a third of the
way down; each frame carries a pointer move so frame pacing does not
sleep and the work is what is measured). Before that event was added,
both sides were held at about 8.3 ms by pacing and the numbers above
were not comparable. 64 KiB, five alternating runs against main
91176aa on a quiet machine (load average under 2.3), median of the
p50s, main → branch: resize 4.14 → 0.18 ms, pointer move 3.20 → 0.12
ms, wheel scroll 3.40 → 0.14 ms, typing 5.74 → 2.11 ms. A new width
keeps old heights as estimates and the first block in view in place;
blocks are measured again once the width stops changing. At 2 MiB the
branch's resize frame is 1.59 ms (one run).

Besides the blocks in view, each frame lays out the nearest block with
links above and below the view (so Tab reaches them) and the focused
link's block: cheap for paragraphs, but a frame pays for the whole block
when that is one huge list or table with a link in it.

Reading: idle and scroll frames no longer depend on the document's size.
The first preview frame is the parse plus the blocks in view; the blocks
below are then measured 3 ms a frame (paced frames, so 0.7 s at 1 MiB and
2.2 s at 2 MiB until idle). Typing still parses the whole document again
after each edit, which is most of what remains (about 20 ms at 1 MiB).

With the accessibility tree built each frame (`TEXT3_FRAME_ACCESSKIT=1`,
as with a screen reader on), blocks out of view are plain-text nodes
without layout. At 2 MiB (about 55 000 nodes, three runs, load average
2.5 to 3.8): pointer move p50 11.4 to 12.0 ms, wheel scroll 11.8 to 12.4
ms, resize 12.8 to 13.4 ms, typing 82 to 89 ms. Earlier, on a15b644:
0.38 ms at 64 KiB, 1.10 ms at 256 KiB, 4.73 ms at 1 MiB. Without it,
nothing of this runs.

`scripts/measure-startup.py --runs 10 --big-runs 3` against main
(alternating launches, medians): launch to first frame unchanged within
noise in every case (md-warm 132.2 → 132.9 ms, empty-warm 121.9 → 120.0
ms); idle RSS of the 16 KiB Markdown file in Split 124.7 → 121.9 MiB,
others within 0.5 MiB.

## Markdown typing, parse off the UI thread (2026-12-03, #435)
Same bench and documents as above, main = 2f8b5ec with this bench file;
branch = edits of documents from 64 KiB parsed on a worker thread (the
preview keeps its last model until the new one is in; every finished
parse is sent, tabs served in order) and syntax folds carried through a
one-caret edit by line shift. Five alternating runs, Apple M5, release,
load average 3.4 to 4.0 (other agents' work), median of the p50s (p95 in
brackets):

| Frame | 64 KiB main → branch | 256 KiB | 1 MiB | 2 MiB |
|---|---|---|---|---|
| Typing a character | 2.09 (4.04) → 0.47 (0.67) ms | 7.82 (9.33) → 0.49 (1.00) ms | 30.67 (31.64) → 0.65 (0.86) ms | 61.61 (72.00) → 1.04 (1.62) ms |
| Frame that shows the edit | 2.49 → 0.32 ms | 8.10 → 0.47 ms | 30.55 → 1.26 ms | 61.95 → 2.44 ms |
| Keystroke until the preview shows it | 2.50 → 2.23 ms | 8.10 → 6.32 ms | 30.55 → 21.31 ms | 61.95 → 42.20 ms |
| First preview frame | 18.1 → 18.1 ms | 17.1 → 17.5 ms | 28.6 → 29.2 ms | 56.5 → 58.3 ms |

Pointer, wheel and resize frames are unchanged. "Keystroke until the
preview shows it": wall time from the keystroke frame's start to the
end of the frame that shows the new text, frames in between carrying a
pointer move (so pacing does not hold them); on main that is the
keystroke frame itself. The typing rows type a character every frame
(about 1 ms apart), so the worker's results come in while typing goes
on; the slowest typing frame at 2 MiB was 3.2 to 3.7 ms.

Where the branch's typing frame went: the parse (about 30 ms at 1 MiB,
55 ms at 2 MiB) now runs on the worker; carrying about 30 000 syntax
folds through each edit with four rope lookups each took 10 to 18 ms at
2 MiB (any large file with many folds), now only the folds the edit
touches are looked up; the layout's block hashes and link and image
indexes (8 ms at 2 MiB) are made on the worker with the parse; and the
replaced model (3 ms to free at 2 MiB) is freed there.

With the accessibility tree built each frame (`TEXT3_FRAME_ACCESSKIT=1`,
2 MiB, two runs on the first version of the branch): typing 84 → 17 ms,
the frame that shows the edit 85 → 23 ms; the rest is the tree of about
55 000 nodes, as for pointer moves (above).

Memory, the 2 MiB document as source only, headless test process
(`outline_memory` in preview_bench.rs, three alternating runs, RSS after
opening / after typing 20 characters 150 ms apart): outline panel open,
main 491.4–492.7 / 768.3–772.8 MiB, branch 491.7–494.3 / 773.8–775.3
MiB; panel closed, main 387.2–387.8 / 523.0–531.5 MiB, branch 387.1 /
532.5–535.6 MiB. The outline alone gets only headings from the worker,
no blocks are kept. (A first version that kept the blocks for it was
40 to 50 MiB higher with the panel open.)

## Word completion while typing (2026-12-03, #465)
main = 1d189dd with the workload driver's `TEXT3_BENCH_TEXT` patched in
(not committed there), branch = word completion after the code review
(bounded lookups). Apple M5, macOS 27.2, release, load average 4.9 to 9
(other agents' work).

`scripts/bench/workloads.py --only type-4mb-rs` (4 MB of generated Rust,
under the 8 MB highlighting limit; types
`request_handler.process(value_42, timeout_17)?;` and `let config = `
over and over, 200 characters, one per frame; the list is open in 101 of
200 frames, narrowing as typing goes on), three alternating rounds of
five runs, medians of the runs' medians:

| Metric | main | branch |
|---|---|---|
| `ui` p50 | 0.38 ms | 0.43 ms |
| `ui` p95 | 0.66 ms | 0.69 ms |
| frame p95 | 16.9 ms | 17.0 ms |
| peak memory | 464 MiB | 472 MiB |

The +0.05 ms at p50 is the list itself (lookup and drawing) in the frames
that show it. The lookup (`completion::tests::lookup_times`, release):
p50 / p95 0.013 / 0.036 ms in a 50 000-word index, 0.009 / 0.023 ms over
five tabs of 50 000 words (the 50 k + 200 k budgets), 0.002 / 0.004 ms
for the workload's prefixes; a prefix matching thousands of words walks
the index by count instead of sorting the matches. Complete Word with
fuzzy matches (the current document only): about 1 ms, then narrowed
from the list while typing. A 4 MB document indexes in 26 ms on the
indexer thread.

Headless (`typing_with_word_list_frame_times` in
crates/text3-app/src/shell/frame_bench.rs, same file and text, before
the review's lookup change): typing `ui` p50 / p95 0.28 / 0.42 ms with
suggestions off and 0.30 / 0.43 ms with the list.

Unchanged against main: `type-50mb` (two alternating rounds of three
runs, `ui` p95 3.2 → 3.0 ms; nothing is indexed in a .txt or over 8 MB;
its peak memory is 191 or 292 MiB from run to run on both builds), and
`scripts/measure-startup.py --baseline` (20 runs, first version):
empty window warm 130.5 → 127.9 ms, cold 464.7 → 476.3 ms (noise), 4 KB
Rust 149.3 → 150.4 ms, idle memory 106.9 → 106.0 MiB RSS, peak
footprint 57.7 → 57.8 MiB. No thread, index or per-frame lookup exists
until a code tab is typed in or Complete Word is used.

## Windows VM: OpenGL (GLOn12) against wgpu (2026-12-03, #353)
Since 2026-12-02 the Windows test VM has OpenGL through Microsoft's
OpenCL/OpenGL Compatibility Pack (docs/TESTING.md, "Virtual machines"),
so Text³'s default glow renderer starts there instead of falling back to
wgpu. What that changes in the VM's numbers.

Method: Windows 11 Pro 26H2 ARM64 VM (build 26300; 4 virtual cores,
8 GB; UTM on an Apple M5, 24 GB, macOS 27.2.1; no GPU driver; Defender
on). Release build of main `11264d8` for aarch64-pc-windows-gnullvm.
`scripts/bench/workloads.py --quick --runs 3` as an interactive
scheduled task, `TEXT3_RENDERER=wgpu` and `=glow` alternating, 3 rounds
each (9 runs per renderer, medians). wgpu drew with "wgpu Dx12 Microsoft
Basic Render Driver (Cpu)" (WARP); glow loaded `opengl32.dll`,
`OpenGLOn12.dll`, `d3d12.dll` and `d3d10warp.dll`, i.e. OpenGL mapped
onto Direct3D 12 on the same WARP software adapter. The Mac's 1-minute
load average was 3–11 during the rounds (other builds on the host).
Raw data: bench/results/2026-12-03-renderers-windows-vm.json.

| Workload | wgpu (WARP) | glow (GLOn12 on WARP) |
|---|---|---|
| open-10mb shown | 53.6 ms | 44.5 ms |
| open-100mb shown | 270 ms | 232 ms |
| open-100mb peak memory | 187 MiB | 199 MiB |
| log-200mb indexed / filter | 191 / 268 ms | 174 / 261 ms |
| find-50mb find bar / find | 56 / 31 ms | 146 / 54 ms |
| type-50mb `ui` p95 | 8.3 ms | 8.9 ms |
| type-50mb frame p50 / p95 | 7.7 / 9.5 ms | 19.4 / 39.8 ms |
| type-50mb peak memory | 170 MiB | 283 MiB |
| scroll-50mb frame p50 / p95 | 6.5 / 8.4 ms | 19.5 / 39.0 ms |
| pagedown-10mb frame p50 / p95 | 6.8 / 9.0 ms | 19.8 / 36.9 ms |
| pagedown-10mb peak memory | 93 MiB | 106 MiB |

Reading: Text³'s own work per frame (`ui` p95) is within 2 ms with both;
painting through GLOn12 costs 11.7–13.0 ms more per frame at the
median (p95 about four times wgpu's), and frames that wait on a search
or the find bar show it. Peak memory is higher with glow, most of all while typing into
50 MB (+113 MiB). This is the mapping layer on a software adapter, not
OpenGL on a PC's graphics driver, so it says nothing about a PC with a
GPU (#327). Before 2026-12-02 every Text³ result in this VM was wgpu on
WARP; to compare with them, run with `TEXT3_RENDERER=wgpu` (workloads.py
does on Windows unless the variable is set).

## Spell check of very long lines (2026-12-04, #493)
A spell-checked file (.txt) holding one very long line: before this
change the spell check copied the whole line and split it into words on
every frame, ran out of its 4 ms engine time per frame before the last
word, dropped what it had and asked for another frame, so the window
drew frames for ever. Now lines longer than `LONG_LINE` (4096 chars) are
checked in blocks of 1024 chars, only the blocks the drawn parts touch
(the visible columns, or the wrapped rows in view), with results kept
per block; shorter lines exactly as before.

`cargo test -p text3-app --release --bin text3 long_spelled_line_frame_times
pagedown_frame_times -- --ignored --nocapture`, Apple M5, the same bench
built from main b147e47 and from this branch. Main: 3 rounds alternating
with the first version of this change (results per drawn part); branch
(blocks): 3 runs. 10 MB of short lines: 5 rounds alternating. Per-frame
p50 / p95, median run. Files: one line of different made-up words (none
in the dictionary, so each is asked of macOS's checker once) and a short
last line. *Idle after*: frames drawn after opening until the window
stops asking for another (at most 10 s). Load average 3–21 (other builds
on the machine).

| Case | main | branch |
|---|---|---|
| 10 MB line, unwrapped: pointer move | 232 / 250 ms | 0.036 / 0.043 ms |
| 10 MB line, unwrapped: Page Down | 464 / 475 ms | 0.073 / 0.149 ms |
| 10 MB line, unwrapped: idle after | never (still asking after 10 s) | 2–3 frames |
| 10 MB line, wrapped: pointer move | 238 / 243 ms | 0.138 / 0.158 ms |
| 10 MB line, wrapped: Page Down | 462 / 482 ms | 8.9 / 9.0 ms (see below) |
| 10 MB line, wrapped: idle after | never | 24–25 frames, 0.26 s |
| 100 MB line, unwrapped: pointer move | 2,254 / 3,354 ms | 0.036 / 0.045 ms |
| 100 MB line, unwrapped: Page Down | 4,508 / 4,552 ms | 0.069 / 0.132 ms |
| 100 MB line, wrapped: pointer move | 2,236 / 2,322 ms | 0.073 / 0.080 ms |
| 100 MB line, wrapped: Page Down | 4,525 / 4,658 ms | 0.148 / 0.245 ms |
| 100 MB line: idle after | never | 2–3 frames |

The extra frame or two before idle is the frame the window asks for
when the parts drawn differ from those the spelling was checked for (a
jump such as End then shows its underlines without further input).
Wrapped, a page of the line is about 600 words the checker has not
seen; they take the engine time of the next frames (4 ms per pass, two
passes for a Page Down) until all are checked, as a page of new words
does in any file, and then the window is idle.

Results kept (`long_line_spell_cache_after_scrolling`: a wrapped 2.7 MB
line of words no dictionary knows, 4000 rows down one at a time, each
followed by the frames the window asks for): with results kept per drawn
part (the first version of this change; scroll animation on) 3,839
entries holding 3.27 million misspellings, about 51 MiB; per block
(scroll animation off) 415 blocks, 88,000 misspellings, about 1.4 MiB,
at most 512 blocks per tab (about the text of the 4096 ordinary lines
kept).

10 MB of short lines (the Page Down file above), branch against main,
p50 / p95: Page Down `ui` 0.444 / 0.483 → 0.446 / 0.488 ms, pointer
move 0.075 / 0.077 → 0.075 / 0.077 ms, typing 0.679 / 0.716 → 0.676 /
0.750 ms: unchanged.

## Earlier informal observations
Single runs, not baselines:
- 2026-11-29, system interface font and CJK font (#185, branch
  ui-font-185 against main 0ae9c1c, both release builds, launches
  alternated), `scripts/measure-startup.py --runs 8 --idle-runs 2
  --settle 3 --locale <loc>`, macOS 27.2, Apple M5, empty window, warm,
  medians main → branch: en-US launch to first frame 122.2 → 118.1 ms,
  idle RSS 108.1 → 108.6 MiB, peak RSS 97.2 → 97.8 MiB; ja-JP 135.5 →
  122.4 ms (the system font fallback no longer waits for its font list
  on the first frame), idle RSS 113.6 → 113.4 MiB. The fonts are
  memory-mapped (SFNS.ttf 7.9 MB, Hiragino 23–55 MB collections), so only
  the pages drawn count.
- 2026-11-27, incremental highlighting with injections (branch
  perf/incremental-injections on fb6fe9f), release profile, Rust
  1.100.0, macOS 27.2, Apple M5, warm, same method as below (30 edits
  in the middle of the file, two runs, the second shown), plus one
  keystroke after a pause once the worker has settled. Before → after,
  median / p95:
  Markdown 512 KB 272.4 / 289.7 ms → 14.6 / 25.4 ms (max 55 ms: the
  first keystroke after the initial full analysis, Tree-sitter's
  Markdown grammar re-parses a freshly parsed tree slowly; 11.9 ms
  after a pause);
  HTML 512 KB (a `<script>` and `<style>` per section) 65.7 / 66.8 ms
  → 2.7 / 2.8 ms; PHP 512 KB (HTML around PHP, inline `<?php echo`,
  `<script>`) 111.7 / 114.2 ms → 6.1 / 7.3 ms; Rust and JSON
  unchanged (11.3 / 13.0 ms, 3.0 / 3.4 ms). Most of the Markdown time
  is the incremental parse of the block grammar itself (8–15 ms raw);
  folds take about 4 ms. First full analysis: Markdown 355 → 270 ms,
  PHP 166 → 139 ms.
- 2026-11-26, incremental highlighting (branch perf/incremental-parse on
  f10de67), release profile, Rust 1.100.0, macOS 27.2, Apple M5, warm:
  time from submitting a one-character edit in the middle of the file
  to the syntax worker's result (spans and folds), 30 edits alternately
  inserting and deleting `x`, synthetic generated sources
  (`cargo test --release -p text3-app --lib -- --ignored --nocapture
  bench_`). Before → after, median / p95:
  Rust 1024 KB 173.9 / 177.7 ms → 12.2 / 13.4 ms;
  JSON 512 KB 81.1 / 83.1 ms → 3.3 / 3.4 ms;
  Markdown 512 KB (injections, still highlighted in full)
  330.0 / 335.7 ms → 278.0 / 287.1 ms. First full highlight of the Rust
  file 197 ms → 126 ms (one parse instead of two). The settling pass
  after a typing pause costs about one full highlight.
- 2026-11-26, 147 MB plain-text file (1.3 M lines of 113 chars) opened in
  the editor, release, Apple M5: resident memory 1.43 GB idle and 2.4 GB
  after one keystroke, because the status bar copied and scanned the
  whole text every frame to show the line ending. After the fix (chunked
  scan, cached per revision): 571 MB idle, 726 MB after a keystroke, 0 %
  CPU idle. Also checked without failure: 900 000-char line with word
  wrap, 3 MB of random bytes (encoding dialog), 100 000-deep JSON in the
  structured view.
- 2026-11-25, log viewer (branch m8/log-viewer on 1d37350), release
  profile, Rust 1.100.0, macOS 27.2.1, Apple M5, 24 GB, warm cache:
  synthetic 302 MB / 4,451,708-line ASCII log opened from the command
  line was fully indexed and displayed within 1.2 s; resident memory
  170 MB (an empty window is ~139 MB). A case-insensitive substring
  filter over the whole file finished within 3 s (68,844 matches, equal
  to `grep -ci`).

 See TESTING.md for budgets. Record commit, release profile, toolchain, OS, hardware, dataset generator seed, file size/encoding, run count, cold/warm method, median/p95, peak RSS, failures and raw results path. Workloads: startup empty, 1 MB text, 100 MB log, 100k lines typing, regex search, Markdown preview, 100 tabs restore, 10 GB log P1. Use synthetic data. Report baseline and regression threshold before optimization.
