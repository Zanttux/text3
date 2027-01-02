# Benchmarks

Idle memory is read at a fixed time after the first frame, and each
entry says when. On macOS that is 30 s since 2026-12-04 (D45,
`scripts/measure-startup.py` default, which also keeps the 5 s
reading); elsewhere 5 s. The Apple GPU driver keeps about 3 MiB until
10–20 s after the last frame (#527, docs/PERFORMANCE.md "Start-up GPU
memory"), so macOS idle figures below read at 5 s are about 3 MiB
higher than a 30 s reading. Older macOS idle and peak figures from the
bare `target/release/text3` are also about 2.7 MiB high: outside
Text³.app it decodes its Dock icon (#309).

## Editor comparison: when a run counts (load rule, #733, #734)
Written on 2026-12-06 during the macOS and Linux refresh (#745) and
fixed for every later `scripts/bench/editors.py` run that goes into
docs/PERFORMANCE.md. Decided before a workload's results are read:
- **macOS (owner's Mac):** a workload starts only when the owner has had
  no keyboard or mouse input for 3 minutes (ioreg `HIDIdleTime`) and the
  1-minute load average is below 5, and it counts only if the load
  average at its end (recorded by editors.py) is below 10. A run stops at
  once, and its editors are quit, if the owner comes back.
- **Linux and Windows VMs (UTM on the owner's Mac, #755):** the VM shares
  the Mac's CPU, so the host's load counts as much as the guest's. The
  host's 1-minute load average is sampled every 30 s (`sysctl -n
  vm.loadavg`, written to `host-load.log`) for the whole run, and a
  workload counts only if no sample between its start and 30 s after its
  end reached 10. The same start condition as on macOS applies before the
  run: owner idle for 3 minutes, host 1-minute load below 5. During the
  run no builds, no other agents and no other VM run on the host, and the
  VM is started for the run and stopped afterwards. Anything else still
  running on the host (other apps, emulators) is listed in the run's
  reading. All editors of a platform are measured in the same run, so
  they see the same host load.
- **Linux server (the owner's, from 2027-01-01, #1215):** real hardware that
  nobody else uses during a run. Nothing else is built or measured on it, and
  its load is sampled every 10 s; the limits are those above.
- A workload that does not count is run again on its own (`--only`) and
  the attempt is kept in `bench/results/set-aside/`; a result built from
  several runs keeps the raw files, the host-load log and a manifest in
  `bench/results/parts/<run>/`, and `scripts/bench/compose.py` writes it
  with a `sources` map (workload → raw file). Nothing is dropped because
  of its numbers, only by this rule.

### Building Text³ for a run (#807)

`scripts/bench/editors.py` measures the editor passed with `--text3` and
stops with an error when it is missing; other editors that are not
installed are skipped. On macOS it must be the bundle, not the bare binary:

    scripts/macos-bundle.sh release     # builds target/release/Text³.app
    python3 scripts/bench/editors.py --text3 "target/release/Text³.app" --only start

The `text3` binary inside the bundle (`Text³.app/Contents/MacOS/text3`) is
accepted and stands for its bundle. On Linux and Windows `--text3` is the
`text3` / `text3.exe` executable (`target/release/`).

## Editor comparison: weekly hosted-runner run (#775)

`.github/workflows/editors.yml` runs the comparison every Monday (and on
demand) on `ubuntu-24.04` and `windows-latest`, in the workload groups of
`scripts/bench/hosted.py`, one runner per group. Its `editors-results`
artifact holds a patch with the raw files, `bench/results/hosted/` and the
regenerated docs/PERFORMANCE.md. The workflow's token is read-only, so the
PR is opened from the patch:

    gh run download <run id> -n editors-results -D <new empty folder>
    git switch -c bench/hosted-<date> origin/main
    git apply <new empty folder>/editors-results.patch
    python3 scripts/bench/report.py    # again, in case main moved

Hosted rows are named by runner, are not ranked and never enter the
scoreboard or a table with a local machine's results (G2, #734). A system
with a missing workload is left out and the run fails. macOS stays a manual
run while the owner is away.

## Editor comparison: content area for key latency (#750, from 2026-12-07)
Written before any run that counts with it. It applies to `type`,
`type-10mb` and `pagedown-10mb` of `scripts/bench/editors.py`, the same
way for every editor. Start-up, open and memory are unchanged. A first
macOS attempt with an earlier draft of this method was stopped after
review and does not count. Its files are not in the repository.

**Before #750.**
- Before the first key, the harness waited until the window showed at
  most two different images within 0.7 s. The difference between them
  was the noise floor.
- A key counted at the first frame that differed from the one before
  the key by more than `noise + max(48, noise/2)` bytes. On macOS the
  capture is the whole window, title bar included.
- *Asymmetry.* An editor with a blinking caret already shows two
  images (caret on and off). So a 0.7 s window that also caught another
  change showed three images, was rejected, and was tried again.
  Text³'s caret does not blink. Any single change made two images,
  which were accepted at once, so that change became its noise floor.
- In the 2026-12-06 macOS run this gave Text³ a floor of 7,891–8,632
  bytes in 8 of its 9 key runs. The other editors stayed at 280–452
  bytes, their caret blink. With the high floor a typed character's
  change was too small, and those keys counted only on a later frame.
  The captures were not kept, only these numbers.

**Probe (idle only, no keys, no latency).** Each macOS editor was
opened as in `type`, and its window was watched for 8 s, twice. The
data is in `bench/results/diagnostics/2026-12-07-macos-idle-rows.json`
(helper command `idle`). 1 row = 1 pt; the title bar is 32 pt. Per row,
the largest change from the first frame:
- **Text³** changed in three bands:
  - rows 0–28 (the title bar): 3,982 / 7,106 bytes, up to 492 per row;
  - rows 31–35: 1,272 bytes;
  - rows 676–699 (the status bar's rows): 254 bytes.

  In the second round the three add up to 8,632, the old floor. No
  caret blink shows. Measured later (2026-12-20, main 3fe89759, macOS
  27.2, #757): unfocused, 36 s of CPU time stayed flat at 0.32 s with 0
  idle wakeups; focused, 30 s of CPU time stayed flat with 0–1 wakeups
  per 3 s sample. A 5 s `sample` shows the main thread parked in
  `__CFRunLoopRun` / `mach_msg` in 4047 of 4047 samples, 0 in `text3_app`.
  So Text³ does not redraw while idle; the bands are the window
  server's recomposite, which #835 already ignores.
- **TextEdit and VS Code** changed in title-bar rows 3–28, up to about
  200 bytes per row, plus their caret blink.
- **CotEditor** changed in rows 13–38, its taller title bar and
  toolbar, plus its caret blink.

**From #750 the content area counts:**
- **Title bar.**
  - macOS leaves out the top rows of a titled window's title bar
    (`NSWindow.frameRect`: 32 pt on macOS 27, asked from the helper).
    The offset is that many rows of the capture's bytes per row.
  - X11 and Win32 already grab only the client area. That leaves out
    the title bar the window manager or system draws, but keeps bars
    an editor draws itself (GTK header bars, VS Code's title bar).
  - So "title bar" does not mean the same pixels on every OS. Within
    one platform it is the same rule for every editor.
- **Idle changes.**
  - After the window settles, it is watched for 2 s more. Every byte
    that changes in that time is left out of every comparison of that
    run: caret blink, the bands above, whatever their cause.
  - A run is an error if more than 1 % of its content area is left out
    this way (`masked` > 0.01 × `content_bytes`).
  - A frame whose size differs from the mask is compared without the
    mask and counted in `mask_skipped`.
- **Limit and response (from 2026-12-07; written after the first macOS
  run with this method was read, see below).**
  - `noise` is the largest change of the content area between the first
    settled frame and any frame during the 2 s watch, *not* masked: the
    caret blink for the editors that blink, the idle bands for Text³.
    It is measured per run (`limit_rule: idle-content`).
  - The limit is `noise + max(48, noise/2)`.
  - A key counts at the first frame whose content change from the frame
    before the key (outside the left-out bytes) is over the limit:
    Typometer's first change. This is what the tables rank.
  - Diagnostics, not ranked: after each key the frames are recorded
    until the window has changed by more than the limit and then shown
    no new frame for 0.15 s (at most 2 s; `timeouts` counts the keys
    that did not settle). Per key: `hit_bytes` (the change at the hit),
    `final_bytes` and `settled_ms` (the settled change and when it was
    shown), and `half_latency_ms`, the first frame with at least half
    of the settled change.
  - On X11 and Win32 only the grabbed images and their times are kept
    while waiting; they are compared after the window settles, so every
    grab takes the same time.
- **Why the rule changed after a run.** The first macOS run with the
  content area (`bench/results/set-aside/2026-12-07-macos-750-first/`,
  ranks not published) took `noise` from the masked bytes (normally 0,
  limit 48). It counted caret-sized frames of 210–310 bytes 0.04–18 ms
  after the key: TextEdit 6 of 118 keys (`type`) and 4 of 119
  (`type-10mb`), CotEditor 6 of 120 and 10 of 116. Taking `noise` from
  the unmasked idle change (the caret blink) puts the limit above those
  frames, for every editor.
- **Not adopted: the half rule.** In that run VS Code's Page Down
  counted a change of about 800 bytes 0–16 ms after the key in 79 of 83
  keys. A rule counting the first frame with half of the settled change
  was proposed and withdrawn: it was chosen after reading the results,
  and in practice it would change mainly VS Code's Page Down. It is
  recorded only as `half_latency_ms`. Before it could rank anything,
  that 800-byte frame has to be captured and identified (`--shots`) and
  the owner has to agree on #734. VS Code's first place in the earlier
  macOS Page Down rows may rest on the same frame. That is inferred: the
  2026-11-30 and 2026-12-06 runs did not record hit sizes, but their
  floor (about 434 bytes) was below that change.
- **Old comparison, kept for reference.**
  - The comparison before #750 is computed on the same frames: the first
    whole-grab frame over the old floor. It is recorded
    (`full_latency_ms`) if it came no later than the hit, otherwise the
    key counts as `full_late`, or as `full_missed` when there was no hit.
  - `report.py` publishes only the content-area result.

**macOS: the window server's second composite (#835, from 2026-12-14).**
- *Found.* About 1 s after a window's last update, macOS 27 composites
  the window again, and ScreenCaptureKit delivers frames that differ
  from the ones before by 1, at most 2, in every byte that is neither 0
  nor 255: antialiased text, the window's rounded corners. The next
  update brings the first look back; 1 s later it changes again.
  ScreenCaptureKit also delivers frames of an unchanged window up to the
  display rate (about 70 a second), so "a new frame" never stopped.
- *Not the editor.* Text³ drew no frame in that time (its frames were
  logged with a temporary build), and the same happened to a bare
  Metal window and to a bare Core Animation window with no editor code
  (Apple M5, 2× display; colour space sRGB, Display P3 or none, opaque
  or not, display sync on or off: no difference).
- *Effect before.* A screen full of text (the long-line workloads) has
  about 60,000 such bytes. Text³'s `noise` was 60,642 bytes (limit
  90,963), so a typed character (700–6,000 bytes) was never counted
  (`type-long-line-end`: 39 of 40 keys missed), and the masked bytes
  were over 1 % of the content area (`scroll-long-line-end` failed).
  Every key in every workload hit the 2 s timeout, because frames kept
  coming. Editors whose caret blinks update the window at least every
  second and so rarely show the second composite; their noise is the
  blink.
- *Rule.* The macOS helper counts a byte as changed only when it moved
  by more than 3 (`ROUNDING` in `mac-helper.swift`), in every
  comparison: noise, idle mask, response and the old whole-window
  method. "Settled" and "still" mean no *changed* frame (by the same
  rule) for 0.15 s and 30 ms. A frame is a change when it differs from
  the last frame that counted (not from the frame just before it), so
  an animation that moves bytes by 3 or less per frame still counts once
  its total move is larger (`ChangeGate`). A frame with exactly the
  bytes of the one before is decided by `memcmp` alone. Helper CPU over
  its 2.9 s settle and idle watch of a bare 2,500 × 1,380 pt window that
  stays idle (13 MB per frame, about 70 frames a second): main 1.30 s,
  this rule 0.94 s (first draft without the `memcmp` path: 2.18 s).
  A drawn change (a glyph, the caret, a scrolled line) moves its bytes
  by far more than 3. The same rule applies to every editor on macOS. X11 and Win32 grabs read the
  window's pixels directly, do not show this rounding and keep exact
  comparison.
- Each macOS key run records `rounding: 3`. `report.py --check` and
  `compose.py` count it as part of the method, so runs from before this
  rule never share a table with runs after it; the macOS table changes
  only after a full re-run.
- *After* (one run each, `--runs 1`, Text³ from main ae0532e8):
  `type-long-line-end` 39 missed → 0, timeouts 40 → 0, `noise` 60,642
  → 102, settled median 1,984 → 101 ms, key to screen median 21.3 ms (22.4
  in a second run);
  `scroll-long-line-end` failed (idle changes over 1 %) → 0 missed,
  timeouts 30 → 0, settled median 1,994 → 16 ms. With the reference
  frame and `memcmp` path (one run each): `type-long-line-end` 0 missed,
  0 timeouts, settled 101 ms, key to screen 21.5 ms;
  `scroll-long-line-end` 0 missed, 0 timeouts, 14.5 ms.
- The published method note says that bytes moving by 3 or less do not
  count when the runs used this rule.

**Checks.**
- `report.py --check` and `compose.py` fail when one result's key runs
  mix the two methods, or use different title-bar rows. Failed runs
  kept in `raw` (no comparison made) do not count.
- Each editor table in docs/PERFORMANCE.md names its method.
- A platform's table changes only after a full re-run of every editor
  there:
  - macOS first;
  - the Linux VM after the #747 decisions;
  - Windows on the owner's PC.

  Until then each platform keeps its last result, measured before #750.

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

## Markdown preview: jumps, the end and the first parse (2026-12-04, #387)
Slice 2 of #387. The first slice laid out only the blocks in view, but a
scroll target (caret sync, outline jump, Find, `#anchor`), Ctrl/Cmd+End,
a view at the end and a link reached by Tab still measured every block
above them in one frame, and a large document's first parse ran on the
UI thread. Now no frame measures more than the view and the 3 ms
background budget: targets are placed by the heights known so far and
kept in place on screen while the blocks above are measured; the end
measures only the blocks that fill the view; the first parse of a
document of 64 KiB or more runs on the worker (#435).

Same bench and documents as above, with new cases (preview_bench.rs):
the slowest frame from opening until the preview is shown, a jump to the
last heading right after it, resizing a point a frame with the view at
the end, and a jump after a width change (the heights are then old
estimates). main = 7aec90b with this bench file; five alternating runs
main/branch, Apple M5, release, load average 3.3 to 11.7 (other agents'
work); median of the runs' p50 (p95 in brackets), ms:

| Frame | 64 KiB main → branch | 1 MiB | 2 MiB |
|---|---|---|---|
| Jump to the last heading right after opening | 5.6 → 3.3 | 197.8 → 3.5 | 392.8 → 3.5 |
| Jump after a width change | 6.60 (9.79) → 3.28 (3.44) | 94.35 (187.06) → 3.44 (3.69) | 194.58 (376.55) → 3.71 (3.93) |
| Resize with the view at the end | 6.17 (7.07) → 0.19 (0.31) | 131.95 (145.60) → 1.31 (2.61) | 264.77 (298.89) → 1.24 (2.11) |
| Slowest frame until the preview is shown | 23.4 → 17.4 | 41.1 → 16.9 | 64.7 → 16.7 |
| Opening until the preview is shown (wall time) | 41.1 → 41.8 | 68.0 → 70.7 | 84.4 → 86.2 |
| Resize a third of the way down | 0.16 (0.48) → 0.16 (0.48) | 0.81 (5.79) → 0.91 (6.15) | 1.62 (2.17) → 1.63 (2.17) |
| Pointer move | 0.10 → 0.10 | 0.10 → 0.13 | 0.10 → 0.10 |
| Wheel scroll | 0.11 (0.22) → 0.11 (0.22) | 0.12 (0.26) → 0.13 (0.28) | 0.11 (0.29) → 0.13 (0.32) |
| Typing a character | 0.30 (0.72) → 0.39 (0.65) | 0.65 (1.45) → 0.71 (1.42) | 1.04 (2.25) → 1.07 (2.11) |
| Keystroke until the preview shows it | 2.24 (2.78) → 2.53 (3.22) | 22.52 (27.93) → 22.05 (30.69) | 45.36 (49.09) → 44.51 (53.13) |

The jump right after opening is one frame, so its row is the median of
the five runs. The slowest frame until the preview is shown is now the
frame that first draws it, about 16 ms at any size (egui's first layout
of the preview's text styles; 18 ms at 64 KiB in #435's table too); the
parse no longer adds to it. The preview appears as soon as before (the
wall time row): the parse takes as long, but on the worker, so the frames
meanwhile stay short.

Earlier rounds of the same comparison at load 2.3 to 3.9 (six runs each,
a build of this branch with a debugging print since removed) gave the
same picture: jumps 188–390 → 3.4 ms, resize at the end 127–259 →
1.5–2.3 ms, slowest frame until shown 45–63 → 16.3–16.4 ms. In those
rounds pointer and wheel frames of the branch were 0.2 to 0.4 ms against
main's 0.10 to 0.16 at 1–2 MiB, and at 64 KiB the other way round; in
other rounds, and in the final ones above, they are equal (0.09 to
0.13 ms). Likely the CPU's clock: main's heavy jump and resize frames
just before (190 to 390 ms) leave it at full speed for the pointer
frames, the branch's light ones do not.

The same goes for the highest "keystroke until the preview shows it" of
ten (p95 30.7 against 27.9 ms at 1 MiB): it is the first keystroke,
whose parse on the worker takes about 20 instead of 15.5 ms; with 300 ms
of busy work on the UI thread just before it (a test patch, not kept) it
is 16 to 17.7 ms like the others. The bench now also waits for the
preview to catch up with the typing above before the keystrokes, so the
first one no longer waits for the worker's last parse (on both builds).

Not measured here: start-up (`scripts/measure-startup.py`): the first
frame does not run the preview on either build (it waits a frame, #364)
and Markdown under 64 KiB, as `md-warm`, still parses in place on the UI
thread. Memory: not measured (no new caches; the layout gained three small
fields).

What this means for the 64 KiB split-view default (#436): at 1 and
2 MiB every preview frame measured is now under 4 ms except the first
one that draws it (about 16 ms at any size, also at 64 KiB), and typing
frames stay under 2.5 ms (p95) with the parse on the worker (the preview
shows an edit 22 ms after the keystroke at 1 MiB and 45 ms at 2 MiB).
Frame times no longer argue for the 64 KiB limit. What still does, and
should be measured in #436 before raising it: the idle memory of a 1–2 MiB
document in Split (the parsed model and the layout's heights), and the
background measuring after opening (3 ms of work a frame until every
block is measured).

Closed in #436 (2026-12-04): both were measured at 64, 128 and 256 KiB
(section "Markdown split-view default raised to 256 KiB" below) and the
default was raised to 256 KiB, not 1–2 MiB, with the memory accepted as
D47.

## Markdown preview: edits keep the view, and what is left of #387 (2026-12-04)
Slice 3 of #387. A new model (every edit) used to drop the block kept in
place, so an edit above the view with the caret on the same line (no
caret sync) moved the view by the edited block's old height less its
estimate, for good (5 pt in `edit_above_the_view_keeps_the_view_in_place`
on main). The first block in view is now matched to the new model by the
unchanged prefix and suffix of the block hashes, one pass over them per
new model, and kept in place as for a new width. The same goes for
typing at the end of a paragraph that straddles the top of the view
(the next heading moved by 46 pt on main in
`edit_in_a_paragraph_across_the_top_keeps_the_view_in_place`); the
paragraph now grows upwards.

Same bench (`preview_frame_times`), main = 7c8644f with this bench
file, three alternating runs main/branch, Apple M5, release, load
average 7 to 22 (other agents' builds); median of the runs' p50 (p95), ms:

| Frame | 64 KiB main → branch | 1 MiB | 2 MiB |
|---|---|---|---|
| Pointer move | 0.09 → 0.10 | 0.10 → 0.09 | 0.09 → 0.09 |
| Wheel scroll | 0.11 (0.22) → 0.12 (0.22) | 0.12 (0.27) → 0.12 (0.26) | 0.12 (0.29) → 0.12 (0.29) |
| Resize a third of the way down | 0.16 (0.50) → 0.17 (0.53) | 0.82 (6.03) → 0.84 (6.11) | 1.57 (2.28) → 1.53 (1.58) |
| Resize with the view at the end | 0.18 (0.24) → 0.19 (0.26) | 0.63 (1.02) → 0.62 (1.01) | 1.12 (1.39) → 1.08 (1.16) |
| Jump right after opening | 3.4 → 3.3 | 3.6 → 3.4 | 3.4 → 3.5 |
| Jump after a width change | 3.20 (3.25) → 3.26 (3.45) | 3.43 (3.51) → 3.44 (3.57) | 3.76 (3.94) → 3.74 (3.82) |
| Typing a character | 0.32 (0.68) → 0.34 (0.80) | 0.64 (1.35) → 0.61 (1.41) | 0.96 (2.17) → 0.97 (2.23) |
| Frame that shows the edit | 0.42 (0.47) → 0.44 (0.53) | 1.30 (2.21) → 1.31 (1.57) | 2.78 (4.35) → 2.51 (2.78) |
| Keystroke until the preview shows it | 2.42 → 2.52 | 22.2 → 22.2 | 48.2 → 43.8 |
| Slowest frame until the preview is shown | 16.3 → 16.7 | 8.0 → 8.7 | 9.1 → 7.9 |

Unchanged within noise. The jump rows are the 3 ms background measuring
budget plus the view. At 10 MiB there is no preview (`MAX_PREVIEW_BYTES`
is 2 MiB, the pane says so); `jump_frame_times` at 10 MiB, two runs
each, is the same on both (typing at the end p50 0.80–0.83 → 0.82–0.90
ms wrapped, slowest frame after the first Cmd+End 2.43 → 2.41–2.68 ms).

What is left of #387: every repeated frame is under 8 ms at 2 MiB
(p95 ≤ 6.1 ms); typing, resize and edit-to-preview still grow with
size (typing p50 0.32 → 0.97 ms and the frame that shows an edit 0.42 →
2.5 ms from 64 KiB to 2 MiB; an edit shows 22 ms after the keystroke at
1 MiB and 44–48 ms at 2 MiB, the parse on the worker).

The frame that first draws a preview is not egui's first layout of the
text styles, as #518's notes guessed: it is the preview's syntax
highlighter, made on the UI thread for the first fenced code block
(`text3_language::Highlighter::new` and a first Rust highlight take
8.7–10.3 ms, each time a highlighter is made). A probe (not kept), three
runs each, 2 MiB, the frame the worker's model arrives in and is drawn:
a fresh process 17.7–18.0 ms; after a 16 KiB preview drawn in another
egui context of the same process (the thread's highlighter made, the
fonts of the new context cold) 7.6–7.8 ms; in the same context 6.8–7.5
ms; the frames after it 3.3 ms (the 3 ms measuring budget). That is why
`preview_frame_times` shows 16 ms only for its first size (64 KiB) and
8–9 ms for later ones. Making the highlighter off the UI thread would
take the 9 ms out of the first preview of a session.

Idle memory of Split against Source (`split_memory`, new, headless
test process without a window or GPU, every block measured, two runs,
RSS MiB). These are the test process, not the app's idle size: #386's
+6.4 MiB at 16 KiB was the app's (with the GPU's font textures), and
`measure-startup.py` was not run for this (no GUI session). The
preview's highlighter (above) is part of the Split column wherever a
fenced code block is drawn.

| Document | Source | Split | Split costs |
|---|---|---|---|
| 16 KiB | 45.0–46.6 | 50.2–54.8 | +4 to +10 (three runs) |
| 64 KiB | 52.5 | 63.4 | +11 |
| 256 KiB | 84.4–85.4 | 106.1–106.2 | +21 |
| 512 KiB | 130.1–130.3 | 163.7–165.4 | +34 |
| 1 MiB | 217.6 | 280.8–281.2 | +63 |
| 2 MiB | 386.9–387.0 | 471.6–509.0 | +85 to +122 |

For #436 (split-view default, today 64 KiB): frame times no longer set
the limit; memory (about 60 MiB per MiB of Markdown) and how soon an
edit shows (22 ms at 1 MiB) do. Proposed: 256 KiB,
where pointer, wheel, resize and typing frames stay under 2 ms (p95)
and jumps at 3.4 ms (256 KiB run of the table's bench), an edit shows
within a frame at 60 Hz (6.4 ms) and Split costs about 21 MiB more than Source.

## Markdown split-view default raised to 256 KiB (2026-12-04, #436, D47)
`DEFAULT_SPLIT_MAX_BYTES` 64 → 256 KiB. What a Markdown file in the new
range costs in Split, on main 776d473 with this branch's limit (the
benches pick Split themselves, so the limit does not change them);
headless, Apple M5, release, load average 13–17, three runs each.

Memory and background measuring (`split_memory` from #569, not on main
when this was measured, with the frames and their time until idle added;
RSS of the test process, not the app's idle size, every block measured;
"until idle" counts the harness's 21 settle rounds, at least a frame
each, so Source's 23 frames and about 40 ms are the floor):

| Document | Source RSS | Split RSS | Split costs | Frames until idle, Source → Split | UI time until idle, Source → Split |
|---|---|---|---|---|---|
| 64 KiB | 52.8 MiB | 63.5–63.8 MiB | +11 MiB | 23 → 28–30 | 38–42 → 101–137 ms |
| 128 KiB | 59.7–63.3 MiB | 76.0–77.8 MiB | +14 to +16 MiB | 23 → 32–34 | 37–44 → 143–170 ms |
| 256 KiB | 85.8 MiB | 101.0–107.3 MiB | +15 to +21 MiB | 23 → 40–45 | 38–40 → 230–288 ms |

So after opening a 256 KiB file in Split the UI thread works about
200–250 ms more than for the source alone, spread over about 20 frames
(the 3 ms measuring budget a frame, plus the first preview frame); with
frame pacing that is under half a second of wall time, once per opening.
The memory is held only while the file is shown in Split.

Frames (`preview_frame_times`, the new 128 KiB size added; one size per
process, so every first preview frame is a fresh process's; median of
the runs' p50 (p95), ms):

| Frame | 64 KiB | 128 KiB | 256 KiB |
|---|---|---|---|
| Pointer move | 0.09 (0.10) | 0.10 (0.10) | 0.09 (0.10) |
| Wheel scroll | 0.11 (0.21) | 0.12 (0.22) | 0.11 (0.22) |
| Resize a third of the way down | 0.17 (0.48) | 0.20 (0.81) | 0.30 (1.54) |
| Resize with the view at the end | 0.18 (0.24) | 0.21 (0.26) | 0.27 (0.38) |
| Jump after a width change | 3.21 (3.25) | 3.20 (3.28) | 3.23 (3.29) |
| Typing a character | 0.31 (0.44) | 0.33 (0.97) | 0.38 (0.91) |
| Frame that shows the edit | 0.24 (0.48) | 0.65 (1.01) | 0.47 (0.74) |
| Keystroke until the preview shows it | 2.19 (2.50) | 4.11 (7.35) | 6.89 (7.09) |
| Slowest frame until the preview is shown | 16.2 | 16.5 | 16.5 |
| Opening until the preview is shown (wall) | 41.8 | 45.4 | 49.0 |

The slowest frame until shown is the same at every size: it is the
syntax highlighter compiled on the UI thread for the first code block
(#573); with #579 it is about 5 ms. Every other frame stays under 2 ms
(p95) except jumps (the 3 ms measuring budget), and an edit reaches the
preview within 7.4 ms (p95) at 256 KiB, parsed on the worker.

## Markdown preview with a screen reader, nodes without widgets (2026-12-03, #474)
Same bench, 2 MiB, `TEXT3_FRAME_ACCESSKIT=1`; main = 3ed1f0a, branch =
out-of-view text nodes without an egui widget each (one container
widget per range). Five alternating runs, Apple M5, release, load
average 3.4 to 5.7 (other agents' builds), median p50 (p95):

| Frame | Heading per section, main → branch | Few headings | Accessibility off |
|---|---|---|---|
| Pointer move | 3.21 → 1.65 ms | 0.65 → 0.37 ms | 0.25 → 0.19 ms |
| Wheel scroll | 3.25 → 1.77 ms | 0.52 → 0.39 ms | 0.25 → 0.19 ms |
| Resize | 4.81 → 3.12 ms | 1.98 → 1.89 ms | 1.62 → 1.61 ms |
| Typing a character | 5.85 (8.56) → 3.24 (5.88) ms | 1.68 (3.41) → 1.36 (3.12) ms | 1.03 (2.42) → 1.05 (2.29) ms |
| Frame that shows the edit | 6.18 → 4.59 ms | 3.20 → 3.02 ms | 2.57 → 2.52 ms |

Where typing frames lost time (profiled with `sample`): the same
`text_nodes` work as on pointer frames (about 18 500 nodes, ids and
count unchanged by typing) ran 1.5 times slower, with spikes, while the
threads each edit wakes (Markdown worker, syntax, counts) ran beside it;
three synthetic parse threads during pointer frames did the same. Over
half of that work was an egui widget per node. Accessibility-off rows
are noise (single runs overlap).

## Markdown preview: syntax grammars off the UI thread (2026-12-04, #573)
The frame a preview model arrived in cost 17–18 ms in a fresh process at
any size: about 10 ms was compiling the first code block's grammar
(`Highlighter::new` and a first Rust highlight, 8.7–10.3 ms; JavaScript,
PHP or C# take 50–60 ms; every highlighter compiled its own copy), the
rest the 3 ms measuring budget spent twice (egui runs that frame's pass
twice) and the view. Now the grammars are compiled once per process on
one grammar thread and shared; the preview uses only compiled ones and
queues missing ones first in line, drawing the block in the text colour,
same size, until then; the Markdown worker sends a model first and then
queues its code blocks' languages (with the grammars their injections
name); the measuring budget is per frame.

A document with several languages (`preview_languages`, new: 100 KiB of
sections with JavaScript, TypeScript, Python, Bash and C# blocks in
turn, fresh process each run, 5 alternating runs, load average 15–35):

| | main | branch |
|---|---|---|
| Slowest frame until the preview is shown | 55.7–61.7 ms | 4.9–5.0 ms |
| Opening until the preview is shown (wall) | 80.1–85.0 ms | 28.0–30.4 ms |
| Opening until every grammar is compiled (wall) | (in the frame above) | 53.3–55.4 ms, frames meanwhile ≤ 3.5 ms |

On main the five grammars were compiled in the frame that drew the
preview; on the branch the preview is shown in plain colours after
30 ms and is fully coloured after 54 ms, still before main showed it.

Headless `preview_frame_times`, Apple M5, release, main = 776d473,
alternating runs, load average 5 to 9:

Fresh process, 2 MiB only (`TEXT3_PREVIEW_BENCH="2 MiB"`, 5 runs each on the first version, which compiled the grammars on the Markdown worker before sending; 3 more runs on the final one: main 16.4–27.4, branch 4.6–6.7 ms):

| | main | branch |
|---|---|---|
| Slowest frame until the preview is shown | 17.1–20.6 ms (median 17.4) | 4.7–6.4 ms (median 4.9) |
| Opening until the preview is shown (wall) | 89.0–107.2 ms (median 92.6) | 82.6–108.2 ms (median 91.6) |

All sizes in one process (3 runs each, median of the runs' p50 (p95), ms):

| Frame | 64 KiB main → branch | 1 MiB | 2 MiB |
|---|---|---|---|
| Slowest frame until the preview is shown | 21.4 → 4.7 | 7.8 → 5.0 | 9.8 → 4.9 |
| Opening until the preview is shown (wall) | 42.9 → 36.2 | 62.2 → 54.7 | 87.5 → 81.2 |
| Typing a character | 0.40 (0.97) → 0.35 (0.86) | 0.95 (2.06) → 0.91 (1.98) | 1.33 (3.68) → 1.03 (2.34) |
| Frame that shows the edit | 0.47 (0.64) → 0.50 (0.84) | 1.43 (2.79) → 1.35 (1.45) | 2.72 (3.61) → 2.71 (2.99) |
| Resize a third of the way down | 0.48 (1.09) → 0.47 (1.15) | 0.83 (6.13) → 0.83 (6.28) | 1.69 (4.39) → 1.54 (4.42) |
| Jump after a width change | 3.25 → 3.27 | 3.48 → 3.48 | 3.80 → 3.73 |

Pointer and wheel frames at 2 MiB were 0.09–0.10 ms in 5 of 8 branch
runs and 0.21–0.38 ms in 3; main showed the same split at 1 MiB (0.27–0.30
in 2 of 3 runs). The pattern #518's notes put down to the CPU's clock;
nothing in this change runs in an idle frame. Until idle after opening
(background measuring) is a little shorter at 1–2 MiB (680 → 649 ms,
1799 → 1584 ms) and longer at 64 KiB (19 → 41 ms): one 3 ms budget per
frame instead of up to two.

Memory (Split, test process, every block measured, 3 runs): 64 KiB
62.5–63.7 → 61.4–63.1 MiB; at 2 MiB the runs spread over 236–517 MiB on
both builds (when the allocator returns freed models), so no conclusion
there. One compiled copy of each grammar instead of one per thread.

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

## Typing with the syntax tree built (2026-12-04, #600)
`type-4mb-rs` types into its 4 MB generated .rs file about a second after
opening it, and each keystroke cancels the first full parse, so its runs
have no syntax tree. `type-4mb-rs-highlighted` (report only, no budget;
docs/TESTING.md) opens the same file, waits until highlighting has
finished (`TEXT3_BENCH_HIGHLIGHTED=1`), then types the same 100
characters (`--quick`). CI run of PR #601 (commit 7f6d5c6 on main
0928ce1), 3 runs each, medians (peak memory: the three runs):

| Runner | Peak memory, type-4mb-rs | Peak memory, highlighted | `highlighted_ms` | `ui` p95, plain → highlighted | frame p95, plain → highlighted |
|---|---|---|---|---|---|
| ubuntu-latest | 165, 170, 170 MiB | 307, 305, 307 MiB | 1324 ms | 1.1 → 1.8 ms | 8.3 → 9.0 ms |
| windows-latest (working set) | 207, 208, 208 MiB | 289, 292, 293 MiB | 2163 ms | 3.8 → 3.8 ms | 168 → 167 ms |
| windows-11-arm (working set) | 222, 219, 223 MiB | 298, 300, 297 MiB | 1720 ms | 2.0 → 4.0 ms | 151 → 166 ms |
| macos-latest | 309, 413, 229 MiB | 444, 454, 548 MiB | 1348 ms | 10.2 → 3.7 ms | 18.8 → 6.2 ms |

With the tree, peak memory is about 140 MiB higher on Linux (above
`type-4mb-rs`'s 260 MiB Linux limit), 80-85 MiB on Windows and
100-250 MiB on the macOS runners, whose spread between runs is large.
Typing stays well inside a frame: each keystroke now updates the tree
incrementally instead of restarting a parse. Word completion's list was
open in 55 of 100 frames in both workloads, and all 100 characters were
inserted.

CI cost: the variant's three runs take about 6.6 s on ubuntu (2.2 s
each; `type-4mb-rs` 1.0 s), 5.8 s on macOS, 53 s on windows-latest and
54 s on windows-11-arm (17-18 s each: 100 frames at about 170 ms on the
software adapter plus the 1.3-2.2 s wait). The workloads step went from
33 to 36 s (ubuntu), 55 to 57 s (macOS) and 235 to 295 s
(windows-latest) against main's run at 0928ce1; windows-11-arm's step
(106 → 286 s) ran on a slower runner (`type-4mb-rs` frame p95 63 ms on
main, 151 ms here), so its own difference is about the 54 s above.
Whether the highlighted state needs a limit, and what Rust syntax tree
memory work it implies, is left to the issue's follow-up decision.

## Rows after an edit wrapped later (2026-12-06, #633)
An edit in a long wrapped line that moves every later row (minified
JSON, a repeated sentence) wrapped the rest of the line in the keystroke's
frame. Now it wraps 64 Ki chars past the edit and leaves the rest as the
old rows, moved, to be wrapped 512 Ki chars a frame (once a frame,
before its input) in frames without an edit. Against #639's branch (3160e0e), release, Apple M5, 2
alternating runs, `ui` ms:

| Bench | base | branch |
|---|---|---|
| `shifting_line_frame_times`, 10 MB minified JSON line, typing p50 / p95 / max | 11.33–11.34 / 11.5–11.6 / 13.4–13.6 | 1.26–1.27 / 1.5–1.7 / 1.7–2.1 |
| Same, frames until every row is wrapped (slowest) | (in the keystroke) | 21 (0.72) |
| 10 MB repeated sentence line, typing p50 / p95 / max | 1.09 / 11.2 / 11.9–12.3 | 1.09 / 1.2–1.3 / 1.3–1.4 |
| Same, frames until every row is wrapped (slowest) | (in the keystroke) | 21 (0.85) |
| `long_markdown_line_frame_times` max at the start / after Page Downs | 11.4–11.5 / 11.6 | 1.38–1.40 / 1.32 |
| Same, after End p50 / p95 | 1.02–1.03 / 1.20–1.25 | 1.12–1.14 / 1.70–1.78 |
| `pagedown_frame_times` Page Down / typing p50 | 0.358–0.361 / 0.615–0.616 | 0.358–0.359 / 0.60–0.66 |
| `open_wrapped_ready_times` 100 MB ready (runs 1–4) | 143.8–167.0 | 155.9–164.7 |

After End, typing sometimes wraps its 64 Ki chars ahead where the old
rows past the last waiting point could not be used (+0.5 ms at p95).

## Wrap by grapheme cluster (2026-12-06, #624)
The editor's wrap now measures grapheme clusters (an emoji sequence is
two columns as a whole). Against the #553 branch (wrap-typing-553,
a9065dd) it is built on, release, Apple M5, alternating runs, load
average 4–15.

App benches (2–3 runs each):

| Bench | base | branch |
|---|---|---|
| 10 MB wrapped Markdown line, typing `ui` p50 (start / after Page Downs / after End / line end) | 1.01–1.06 / 1.02–1.15 / 1.02–1.13 / 0.96–1.07 ms | 1.02–1.08 / 1.04–1.19 / 1.03–1.19 / 0.96–1.06 ms |
| Same, the keystroke that wraps the rest of the line again (max) | 23.3–24.5 ms | 11.9–12.8 ms |
| `pagedown_frame_times` Page Down / typing `ui` p50 | 0.359–0.363 / 0.62–0.63 ms | 0.358–0.370 / 0.60–0.68 ms |
| `open_wrapped_ready_times` 100 MB, ready (runs 1–4; bimodal on both) | 131.5–166.0 ms | 131.1–167.4 ms |

`RowMap::build` (`wrap::tests::build_time_probe`, committed and
ignored; the two builds alternating, 3 runs, medians of 9; test-only
counters removed from both): one 10 MB line at 120 columns, ASCII words
16.8–18.7 → 8.6–8.8 ms, no whitespace 14.4–16.0 → 7.9–8.1 ms, Finnish
(ä, ö between ASCII) 28.5–28.8 → 21.7–23.3 ms, Japanese 28.0–29.2 →
23.5–24.3 ms; 40 MB of lines up to 80 columns at 100 columns, Cyrillic
63.5–63.6 → 66.2–67.0 ms (+4–5 %), Greek 64.1–64.5 → 63.8–65.7 ms,
Japanese 131.5–134.5 → 132.5–136.3 ms. (A review round found the first
version's one-row check counting every non-ASCII char as 2 columns, so
short Cyrillic and Greek lines all went through the wrap: 40 MB 61–76 →
194–226 ms; now each char counts its own width, at least 1.) The app
benches above were measured before that fix, which touches only
non-ASCII text.

How: runs of ASCII go byte by byte with the row's state in locals;
chars of the common scripts that never join their neighbours (`simple`)
one at a time, Latin and CJK widths without the table lookup; only
other runs (emoji sequences, combining marks, flags, jamo) go through
`unicode-segmentation`, about 1 KiB at a time; the row break, which
calls back into the #553 resync check, is out of the hot loop. A first
version that handed every char through a cluster iterator was 30 % slower
on ASCII and 2.5× on Finnish.

## Typing in a huge wrapped line (2026-12-05, #553)
`shell::frame_bench::long_markdown_line_frame_times` (one Markdown line
of 10 MB, wrapped and not; 50 typed characters at the start, after 10
Page Downs and after End), main de73fc36 against the
branch, release, Apple M5, 2 alternating runs, load average 7–18; typing
`ui` p50 (max), ms:

| Wrapped, typing | main | branch |
|---|---|---|
| At the start | 33.5 / 29.8 (43.9) | 1.12 / 1.13 (22.0) |
| After Page Downs | 33.8 / 30.9 (42.2) | 1.15 / 1.18 (27.0) |
| After End | 33.8 / 29.4 (41.8) | 1.17 / 1.13 (3.2) |
| At the line's true end (second round of runs) | 28.8 / 25.5 (31.0) | 1.02 / 0.98 (1.3) |

`sample` of main's typing frames: `Builder::wrapped` (wrapping the whole
edited line again in `RowMap::update`) and ropey's `Chars::next_impl`
inside it were 98 % of the samples. The branch wraps from a fresh row
start before the edit to the first row after it that starts where an
old row did, and moves the rest. The max is one keystroke in 50 where
the bench's generated words (3–5 letters, nearly periodic) do not
realign, so the line is wrapped to its end; that path is now faster too
(`chars_of`: `str::chars` over the rope's chunks instead of ropey's
per-char iterator): a 10 MB line's full wrap 23–28 → 16–18 ms. Edits at
the line's first and last char take the fast path as well (it is tried
before the ±1-char widening that would take in the neighbouring line).

Unchanged: unwrapped typing (0.72–0.90 ms p50 both), `pagedown_frame_times`
typing 0.62–0.70 → 0.61–0.65 ms p50, `open_wrapped_ready_times` 100 MB
ready 131.2–138.0 → 131.5–138.2 ms.

## Far jumps and typing far down a large Markdown file (2026-12-04, #519)
After a jump to the end of a large Markdown file, frames were slow
because of spell check's Markdown pass, not the caret follow, the wrap
map or the preview (`sample` on a profiling build of
`preview_bench::jump_profile_loop`: `md_skips` and ropey's line lookups
filled the profile). It read every line from the document's start to the
view, once on the first look far down and again after every edit, so
every keystroke near the end paid for it too. Now the state that matters
(front matter, an open fence) is kept at every 512th line and read at
most 2 ms a frame. The 10–12 ms in #518's notes were frame pacing's
8.3 ms sleep counted in frames without input; every frame of this bench
carries a pointer move.

Headless `preview_bench::jump_frame_times` (whole window `ui` +
tessellation, Markdown in Split, 1200 × 800 pt at 2 px/pt, Apple M5,
release), main 2b2ef2f against the branch, 5 rounds alternating, load
average 7.7–12.8 (other agents building). Median of the rounds, ms:

| Frame | 1 MiB main → branch | 10 MiB main → branch |
|---|---|---|
| Slowest frame after the first Cmd+End, wrapped | 32.3 → 2.5 | 280.3 → 2.4 |
| The same, unwrapped | 33.6 → 2.5 | 278.1 → 2.2 |
| Typing at the end, p50 / p95, wrapped | 34.7 / 43.6 → 0.46 / 1.20 | 275.7 / 304.3 → 0.82 / 1.87 |
| Typing at the end, p50 / p95, unwrapped | 34.3 / 42.3 → 0.36 / 0.86 | 274.5 / 302.6 → 0.56 / 0.74 |
| Cmd+End frame p50, wrapped / unwrapped | 0.34 / 0.33 → 0.33 / 0.31 | 0.35 / 0.36 → 0.17 / 0.17 |
| Go to line (middle) frame p50, wrapped / unwrapped | 0.37 / 0.37 → 0.35 / 0.35 | 0.38 / 0.40 → 0.20 / 0.22 |
| Frames after a jump, p50 / p95, wrapped | 0.22 / 0.41 → 0.19 / 0.48 | 0.23 / 0.37 → 0.13 / 2.09 |

At 10 MiB (840,000 lines) the first look at the end reads the starts of
the lines above over about 25 frames of 2 ms (the p95 of 2.09 ms);
underlines in view appear after them. Later jumps and typing read at most
512 lines above the view. Not measured: other platforms, a document with
the view at the end when it opens (the same reading, spread the same way).

## macOS key to screen in the window (2026-12-03/04, #492, D44)
Where the time between an input and the screen goes after Text³'s own
frame (about 0.4 ms headless, #311), and two ways to cut it: a third
Metal drawable, or holding egui's frame after the input. Apple M5, macOS
27.2.1, release builds, wgpu Metal, `AutoNoVsync`. Load average 2.7–12
(other agents building); reported per run in the raw data.

**Method** (no synthetic system input, no screen capture): a traced build
of main b147e47 (`docs/performance/present-latency-492.patch`, not
shipped) logs each drawable's `presentedTime` (when it reached the
display, `-[MTLDrawable addPresentedHandler:]`) and the GPU times.
(`presentedTime` is 0 for frames after about a second of idle even when
they were shown, #674. Re-reading the round 2 traces with
`scripts/bench/present_trace.py` found 0 untimed of 675 in these traces
and gives the same medians and the same "not shown" counts; the #674
probe saw some untimed drawables at 300 ms gaps too, so check each run.)
`scripts/bench/workloads.py --quick --runs 1 --only <workload>` drives
the input through the window's own code, one input every 300 ms (keys
pressed by a person, display idle in between), every 33 ms (key repeat)
or every frame (the scroll and type workloads). *Input to screen*: from
the frame start that takes the input to the first drawable presented at
or after it that reached the screen; the first 5 inputs are skipped. It
leaves out the system's event delivery (about 3.4 ms in #311), so it is
lower than the editor comparison. One binary; the variant was switched
per run with environment variables and the variants alternated run by
run; the window was placed on each display (`TEXT3X_POS`):
- *main*: one queued frame (two drawables); egui's frame after an input
  frame is held to 8.33 ms after it (`shell/pacing.rs`, #300).
- *3 drawables*: `TEXT3X_LATENCY=2` (`desired_maximum_frame_latency` 2).
- *hold*: two drawables; the frame after an input frame waits until
  17 ms after it started (`TEXT3X_FOLLOW_MS=17`). Rounds 2–3.
- *hold, display* (shipped): the same, but the wait is one refresh of the
  display the window is on (`TEXT3X_HOLD=display`; `hold_for` in
  shell/pacing.rs): 16.666 ms on the 60 Hz display (the same as *hold*
  there), 8.333 ms on ProMotion (the same as main there). Round 4.

**What happens on main:** after every input egui draws one more frame
(any input asks for an immediate repaint). Presented 8–10 ms after the
input's frame, it replaced that frame before the window server had shown
it: on the 60 Hz display the input's own frame never reached the screen
for 28–37 of 45 inputs per run in round 1 and 17–23 in round 2, and the
change showed a refresh or more later. With two drawables `nextDrawable` also waited for the window
server, up to 20 ms (with three, at most 4 ms in these runs).

Median input to screen per run, ms (p95: median over runs):

| Display, input | main | 3 drawables | hold (shipped) |
|---|---|---|---|
| LG 4K, 60 Hz, keys 300 ms apart, round 2 (5 runs each) | 42.7, 41.6, 39.7, 42.8, 41.8 (p95 66.0) | 34.6, 39.5, 37.8, 38.2, 41.6 (p95 49.3) | 30.4, 40.0, 27.5, 41.5, 33.2 (p95 49.3) |
| … input frame not shown, of 45 | 17–23 | 16–21 | 1–2 |
| LG 4K, 60 Hz, keys 33 ms apart (5 each) | 7.8, 49.4, 49.4, 9.3, 46.4 (p95 49.4) | 65.5, 41.6, 65.7, 65.6, 41.7 (p95 65.7) | 65.6, 41.6, 45.5, 47.1, 49.9 (p95 55.1) |
| LG 4K, 60 Hz, scrolling, input every frame (5 each) | 65.5, 12.8, 11.8, 65.6, 65.6 | 65.5, 65.7, 65.7, 65.5, 65.6 | 12.6, 65.7, 65.7, 65.6, 65.6 |
| LG 4K, 60 Hz, typing, input every frame (5 each) | 13.5, 65.7, 65.7, 65.6, 65.6 | 65.5, 65.6, 65.7, 65.5, 65.6 | 65.6, 12.5, 12.1, 65.6, 65.5 |
| Built-in ProMotion, keys 300 ms apart (3 each, round 3) | 3.8, 3.3, 3.4 (p95 6.2) | — | 3.4, 3.4, 3.5 (p95 5.5) |
| Built-in ProMotion, keys 33 ms apart (3 each) | 3.6, 3.4, 3.7 (p95 17.2) | — | 3.1, 3.2, 3.1 (p95 13.2) |
| Built-in ProMotion, typing every frame (3 each) | 13.7, 13.2, 13.1 (p95 30.9) | — | 14.9, 12.8, 13.2 (p95 32.0) |

The ProMotion rows of round 3 used the fixed 17 ms hold; the shipped
rule keeps main's 8.333 ms there (round 4 below).

Round 1 (the day before, main against 3 drawables only, 5 runs each,
keys 300 ms apart): LG 60.1, 62.8, 58.3, 60.2, 58.0 against 43.5, 43.1,
42.5, 39.5, 25.6 ms; built-in 3.8, 3.7, 4.8, 3.6, 3.8 against 3.2, 3.1,
3.1, 3.2, 3.1 ms. The LG's level moved between the days (main 60 → 42 ms
median) with nothing changed in Text³; compare within a round only.

Reading:
- With input every frame the LG run is in one of two states for the
  whole run, about 12–13 ms or about 65 ms (four refreshes), for every
  variant; with three drawables it never reached the fast state (0 of 10
  runs, main 3 of 10, hold 3 of 10). At keys 33 ms apart three drawables
  were also slower (median 65.5 against 46.4 ms). Three drawables keep
  more frames queued under continuous input.
- Holding the frame after an input frame gets the spaced-key gain (and
  more) without the third drawable's memory, and leaves continuous input
  and the built-in display as they were or slightly better.
- Scrolling workload frame-to-frame time p50 16.6–16.7 ms in every
  variant (60 Hz).

**Events closer together than a refresh** (round 4, scroll workload
with one Down-key step every 8 or 12 ms, like trackpad scrolling or a
drag; 5 runs each, alternating, load 3.3–4.7; input frames per second
and the median of the per-run input-to-screen medians):

| Display, events every | main | hold, display (shipped) |
|---|---|---|
| LG 60 Hz, 8 ms | 81.2 input frames/s; 14.1 ms (p95 39.1) | 59.5 input frames/s; 15.3 ms (p95 37.1) |
| LG 60 Hz, 12 ms | 55.6 /s; 14.2 ms (p95 36.4) | 54.7 /s; 19.1 ms (p95 65.5) |
| ProMotion, 8 ms | 94.6 /s; 10.5 ms (p95 30.6) | 93.0 /s; 7.8 ms (p95 32.4) |
| ProMotion, 12 ms | 53.4 /s; 7.1 ms (p95 19.4) | 54.9 /s; 7.6 ms (p95 24.5) |

Per-run medians on the LG are again in two states (about 11–15 or
59–65 ms) for both: 8 ms main 63.4, 58.7, 14.1, 13.3, 13.4, hold 64.9,
15.3, 12.0, 64.9, 10.9; 12 ms main 64.9, 65.3, 13.9, 14.2, 12.8, hold
64.8, 19.1, 65.4, 13.3, 11.2. On ProMotion the shipped rule is main's
8.333 ms, so the two rows differ only by noise. The cost on a 60 Hz
display: with events every 8 ms the window draws about 60 input frames a
second instead of 81 (the display shows 60); each frame then takes the
events that arrived meanwhile. With events every 12 ms, about +5 ms is
expected for events landing inside the hold (median 14.2 → 19.1 ms, p95
36.4 → 65.5 ms); runs are bimodal.

**Rejected: three drawables.** Besides the continuous-input result, the
third drawable is made once a frame needs it (the first key or pointer
move): footprint while pressing keys in a 960 × 680 pt window at 2×,
148 → 157–158 MB (IOSurface 20 → 30 MB, 2 runs each), ≈ +10 MB; about
56 MiB on a 5K-backed display at full screen, more on larger displays.

**Cost of the hold** (60 Hz display): a key or event that arrives while
the held frame waits is drawn after the wait and after the held frame's
own work (about 1 ms here): up to about 17.7 ms after the previous input
frame started, against about 9.3 ms on main. Keys 33 ms apart: median
46.4 → 47.1 ms, p95 49.4 → 55.1 ms (round 2). Events 8 and 12 ms apart:
the table above. Memory and drawables unchanged. Not on Windows (not
measured there); ProMotion and unknown rates keep main's 8.333 ms.

Checks against main 74de87d, real builds without tracing (the fixed
16.7 ms hold build; these workloads put input in every frame, where
neither hold applies):
- `workloads.py --quick --runs 3`, two rounds (main, branch, branch,
  main; load 4.4 in the first, 25–28 in the second): every median within
  the rounds' spread, peak memory within 1 %. Page Down again, three
  alternating rounds (load 9): shown 68.5 / 67.3 ms, `ui` p95 0.86 /
  0.82 ms, frame-to-frame p50 4.3 / 4.2 ms, main / branch medians.
  Workloads put input in every frame, where the hold does not apply.
- Idle CPU, empty window, 30 s from 5 s after start: 0.00 s on both;
  footprint 52 / 43 MB (varies run to run, 43–53 MB on 2026-12-03 on
  both builds). Raw per-run data:
`bench/results/2026-12-04-present-latency-macos.json`.

Not measured: the editor comparison (`scripts/bench/editors.py`, system
key events and screen read-back) needs the owner's go-ahead for GUI
automation.

## macOS: presentedTime after idle (2026-12-06, #674)
Why the #492 trace reads the first key after a pause as 80–100 ms. Apple
M5, macOS 27.2.1, LG HDR 4K at 60 Hz and the built-in ProMotion panel,
load average 2.1–4.9, owner idle. Method: a standalone probe (Swift,
its own 320 × 200 pt CAMetalLayer window, never activated) presents a
flat colour per drawable in bursts of 2 (12.6 ms apart, like a key frame
and egui's follow-up frame) or 1 after idle gaps, 4–6 bursts per gap,
and logs the present, the presented-handler call and `presentedTime`;
a ScreenCaptureKit stream of the window gives each colour's first
`displayTime`. 496 drawables in all.

First drawable after the gap with `presentedTime` 0, of 6 (base: 2
drawables, `displaySyncEnabled` off as in Text³):

| Gap | LG base | LG displaySync on | LG + CVDisplayLink running | LG 3 drawables | LG presentsWithTransaction | ProMotion base |
|---|---|---|---|---|---|---|
| 300 ms | 0 | 2 | 1 | 1 | 3 | 1 |
| 700 ms | 0 | 2 | 2 | 1 | 1 | 2 |
| 800–1300 ms | 4–6 (LG, 6 gaps) | | | | | 5 (1000 ms) |
| 1500 ms | 6 | 6 | 6 | 6 | 6 | 6 |
| 3000 ms | 6 | 6 | 6 | | | 6 |

Single drawables (no follow-up) at 1500 ms: 6 of 6. Built-in with
`displaySyncEnabled` on: 0, 0, 6 of 6 at 300, 700, 1500 ms. The LG
columns ran without ScreenCaptureKit except the 800–1300 ms row; a
first LG run with it (4 bursts per gap) had 1, 3, 2, 4 and 4 of 4 at
100, 300, 600, 1000 and 1500 ms, so short gaps are not always timed.

- The handler was called for every drawable (0 missing of 496). The
  `NA` frames in the Text³ traces were trace lines garbled by two
  writers; the patch now writes each line in one `write`.
- The drawables were shown: ScreenCaptureKit saw each untimed drawable's
  colour. Handler call minus that `displayTime`: median −2.9 ms (LG,
  n = 39, p5 −3.6, p95 +7.0) / −3.3 ms (ProMotion, n = 29, p5 −6.9,
  p95 −1.8).
- Not ProMotion's adaptive rate (the fixed 60 Hz LG does the same), not
  display sleep (display sleep off, ScreenCaptureKit delivered frames at
  60 Hz throughout), not the present mode, drawable count, transaction
  or a CVDisplayLink.
- So after about 0.8–1 s without a frame the window server shows the
  window's next frames without frame timing, and the handler then runs
  at composition. For timed drawables the handler runs 0.41 ms (LG, p95
  0.46) / 0.22 ms (ProMotion, p95 0.51) after `presentedTime`, which is
  12.3 ms (LG, p5 10.6, p95 13.1, n = 28) / 9.5 ms (ProMotion, p5 −1.2,
  p95 15.4, n = 24) after ScreenCaptureKit's `displayTime`. Untimed
  handler times therefore read about 15 ms (LG) / 13 ms (ProMotion)
  earlier than a `presentedTime` would.
- Some drawables with `presentedTime` 0 get their handler only when the
  next frame comes (seconds later); those carry no time at all.

On the #526 Text³ traces (keys 1.5 s and 4 s apart, ScreenCaptureKit
running), the key's first drawable was untimed in 54 of 60 (built-in)
and 58 of 60 (LG) keys at 1.5 s and in all 84 at 4 s; its handler ran
1.5–2.3 ms (median) before ScreenCaptureKit saw the change.

`scripts/bench/present_trace.py` now reports timed and untimed inputs
separately and never pools them. Re-reading #492 round 2 (keys 300 ms
apart, LG) with it gives the published medians and "not shown" counts
unchanged (main 42.74, 41.56, 39.66, 42.81, 41.82 ms; 21, 21, 17, 23,
23 of 45): those frames were replaced, not untimed. The "after idle"
rows of #526 used ScreenCaptureKit and are on its clock (about 12 ms
earlier than `presentedTime` on the LG); compare them only with each
other. Not measured: other Macs or macOS versions, Windows and Linux
(no `presentedTime` there).

## macOS: keys skip the menu search (2026-12-06, #649)
`-[NSApplication sendEvent:]` searched the main menu for a key
equivalent on every key, and that search rebuilt the Window menu (about
3 ms, #492). A key-down local monitor now sends keys no menu item can
take straight to the window (`text3-platform/src/keyfast.rs`). Method
as in #492 (the re-measure on #649): a traced release build
(`docs/performance/present-latency-492.patch` plus a mark at the
monitor, i.e. the start of `sendEvent:`, and one in winit's view
`keyDown:`), Page Down posted with `CGEventPost` at the HID tap ~300 ms
apart, key-up 70 ms later, 25 keys per run, the first 3 skipped, 960 ×
680 pt window on a 10 MB log. One binary; `TEXT3X_KEYFAST=0` turns the
fast path off ("before" = main's behaviour). Variants alternated run by
run, 3 runs each per display. Apple M5, macOS 27.2.1, Mac idle, load
1.6–2.3. "Screen" is the drawable's `presentedTime`.

Median (p95), pooled over the runs, ms; final code (exact modifier
matching for named keys, review of #651), Page Down:

| Step | ProMotion before | ProMotion after | LG 4K 60 Hz before | LG 4K 60 Hz after |
|---|---|---|---|---|
| `sendEvent:` → view `keyDown:` | 3.45 (5.93) | **0.12** (0.14) | 3.42 (4.78) | **0.15** (0.18) |
| key posted → `keyDown:` | 6.62 (10.77) | 2.94 (6.39) | 6.92 (11.22) | 3.71 (8.63) |
| key posted → on screen | 14.2 (18.9) | **10.0** (18.3) | 23.0 (39.4) | 23.0 (33.1) |
| run medians, posted → on screen | 14.2, 14.2, 14.1 | 10.2, 9.6, 10.4 | 23.0, 22.5, 23.0 | 19.2, 23.0, 25.6 |

↓ (Down arrow) on ProMotion, 3 runs each: `sendEvent:` → `keyDown:`
0.51 → **0.12** ms (p95 0.60 → 0.15); posted → on screen 8.6 → 8.1 ms
(p95 12.4 → 12.7). The menu search is much cheaper for the arrows than
for Page Down (it did not rebuild the Window menu here), so the gain is
smaller. The first version of the fast path (blanket ⇧/⌥ checks) gave
the same Page Down figures (3.38 → 0.12 ms, 13.2 → 10.2 ms on screen).

The key reaches the editor about 3.3 ms sooner. On the 60 Hz display
the wait for the next refresh absorbs it in the median (only the p95
moves). Typing was not measured: posted letter keys reach the window
but go through AppKit's text input (`insertText:`), which this trace
does not mark (as in #492). Letters, Tab, Return and the Finnish dead
acute (´ then e) typed through the same posting reach the document the
same with the fast path on and off (`ab\t\né\n` both times, saved with
⌘S through the menu).

Pitfall: a key posted at the HID tap with a modifier flag (⌘S here)
leaves that modifier set in the HID system state until a flags-changed
event clears it; later posted keys then carry ⌘ (and fn after Page
Down) and take the menu path in both variants. The driver now posts a
flags-changed key-up with no flags after each run.

## Key to screen: what is left after the two macOS fixes (2026-12-22, #492)
No new measurement and no code change: this collects the re-measure
posted on #492 (2026-12-06, main 3748572, before #651), the fast path's
own runs (#649, above) and a reading of the Windows and Linux code.

**macOS, Page Down, keys 300 ms apart.** Medians in ms, the traced build,
Apple M5, on main before the fast path:

| Step | ProMotion | LG 60 Hz | Text³ can change it? |
|---|---|---|---|
| key posted → `sendEvent:` | 2.6 | 2.8 | no: the system's routing |
| `sendEvent:` → `keyDown:` | 3.4 | 3.1 | done: 0.12 / 0.15 with #651 |
| `keyDown:` → frame start | 0.6 | 0.6 | little to win |
| frame start → tessellation | 1.8 | 1.9 | Text³'s own work (#311) |
| tessellate, acquire, encode, present | 0.9 | 0.9 | acquiring the drawable is 0.05: no wait |
| present → `presentedTime` | 3.3 | 17.7 | no: GPU about 1.1, then the display's refresh |

- The issue's "11.5 ms in presenting" was mostly the measuring method.
  With ScreenCaptureKit streaming the window, as `editors.py` does, a
  drawable on ProMotion reached the screen 18.8–21.0 ms after present
  instead of 3.3. Such numbers compare editors measured the same way;
  they do not split the time inside one.
- Present settings tried and rejected in the same runs, key posted → on
  screen, median ProMotion / LG, against main's 13.7 / 27.9 ms: Fifo
  47.9 / 34.9; three drawables 12.4 / 29.8, with a drawable more memory;
  no hold (before D44) 13.4 / 30.6, with 30 of 66 input frames never
  shown on the LG. `presentsWithTransaction` was slower in #311.
- Text³ does not wait for a refresh before it draws an input's frame:
  `pace_frame` never delays a frame with input, and a key ends the hold
  of the frame after it (#751).

**Windows and Linux: read, not measured.** Both draw with OpenGL (D36)
and eframe's default `vsync`, so the buffer swap has interval 1 on
Windows and X11, and 0 on Wayland, where winit paces by the compositor's
frame callbacks. The macOS steps do not carry over: there is no menu
search and no Metal drawable. Whether interval 0 on Windows would show a
key sooner is an open question. It needs key-to-screen runs on a PC with a
graphics driver, tearing and idle CPU included; headless benchmarks have
no swap to time, so the setting was not changed.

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

## Windows start-up: where the window time goes (2026-12-04, #554)
On the owner's PC (AMD Radeon 660M, glow) 144 ms of the 194 ms from
`main()` to the first frame passed between the `files` and `window`
marks, inside eframe. That span split into steps, and what Text³ can
move out of it.

Method: Windows 11 ARM64 VM (as in "Windows VM: OpenGL (GLOn12) against
wgpu"; OpenGL through
GLOn12 on WARP, no GPU driver). Release builds for
aarch64-pc-windows-gnullvm of main `7c8644f` and of the change, both
with local copies of eframe 0.37.0, glutin 0.32.3 and glutin-winit
0.5.0 that only add wall-clock marks at each step (for this
measurement; not committed). `TEXT3_MEASURE_STARTUP` +
`TEXT3_MEASURE_EXIT=1`, scratch profile, as an interactive scheduled
task, the two builds alternating, 40 runs each (empty window) and 30
(a 2000-line file); medians.

| Step (main, empty window) | ms after `main()` | step |
|---|---|---|
| `files` (settings, language, files) | 1.6 | |
| winit event loop created | 4.2 | 2.5 |
| main window created (hidden) | 10.6 | 6.4 |
| glutin's helper window: first pixel format, **the OpenGL driver loads** | 45.2 | **34.4** |
| helper context, WGL extensions, helper destroyed | 51.5 | 6.3 |
| pixel format chosen, OpenGL context created | 58.6 | 7.1 |
| surface, made current, swap interval | 59.5 | 0.9 |
| GL functions loaded, egui_glow painter (shaders compiled) | 64.6 | 5.1 |
| AccessKit adapter | 66.6 (`window`) | 2.0 |
| shell built (`app`) / first frame laid out (`first_ui`) | 67.1 / 70.3 | 0.5 / 3.2 |
| first frame painted | 71.1 | 0.8 |
| window shown (`set_visible`, before the swap) | 88.6 | 17.5 |
| buffers swapped / `first_frame` | 92.0 / 92.6 | 3.4 |

The largest step is the driver itself: the first pixel-format call in a
process makes `opengl32.dll` load the adapter's OpenGL driver (ICD).
eframe creates the event loop and the window first and only then asks,
so nothing else runs meanwhile. Since this change Text³ asks for one
pixel format of the screen on a helper thread at the start of `main`
(`text3_platform::warm_opengl`, glow only; `TEXT3_GL_WARM=0` turns it
off, to compare). No window, context or pixel format is made. The
helper's `gl_driver` mark shows when the driver was loaded.

| Median, ms after `main()` | main | change |
|---|---|---|
| empty: `window` | 66.6 | 60.3 (−9 %) |
| empty: `first_frame` | 92.6 | 85.6 (−8 %) |
| 2000-line file: `window` | 123.8 | 106.2 (−14 %) |
| 2000-line file: `text_frame` | 176.3 | 158.4 (−10 %) |

The two loads cannot fully overlap: the main thread's window creation
waits for the loader while the driver loads (6 → 19 ms), so the gain is
less than the driver's time. The rest of the span is the driver's own
work (contexts, shaders), which stays on the main thread. Earlier
variants: a helper window with its own context gained about the same
in two sessions and lost 7 ms in a third; the windowless one was
kept. The VM numbers vary between sessions (the same build's `window`
median ranged from 67 to 142 ms), so only interleaved runs are
compared. The VM has no GPU driver; the owner's PC decides. With the
change's build there: run Text³ with `TEXT3_MEASURE_STARTUP` set,
alternating with and without `TEXT3_GL_WARM=0`, or
`scripts/bench/run-windows.ps1 -Only start` once a nightly has it.

### Showing the window: winit's keyboard table (2026-12-06, #554)
After #574 the largest step on the main thread after the driver was
showing the window with the first frame (`set_visible`, 20 ms in the
VM). Method: as above, local copies of eframe and winit that add
wall-clock marks and time every message winit's window procedure
handles (measurement only, not committed). Inside the show,
`WM_ACTIVATE` took 15–16 ms, 10 ms of it winit's `WM_SETFOCUS`: on its
first focus winit 0.30 builds a table of the keyboard layout (every key
in every modifier state, thousands of `ToUnicodeEx` calls), timed
directly at 9.9–10.6 ms. The text input framework loading in the same
step costs about 1 ms (preloading it on the driver thread gained
nothing measurable, so it was dropped). Icon decoding, the title-bar
theme calls, DPI and fonts are not on this path.

Change: `text3_platform::warm_keyboard_layout`, a CBT hook on the main
thread for the start only. When glutin creates its helper window
("WglDummy Window", just before the main thread waits for the driver),
the hook sends winit's main window ("Window Class") a `WM_KILLFOCUS`,
which winit answers by building the table and by sending key releases
for any keys held down at that moment (egui ignores releases of keys it
never saw pressed). The window is still hidden and has not had focus
(both checked first), so focus does not change. If either class name
changes, the hook does nothing and the table is built on first focus as
before; the `keys_table` start-up mark shows whether it ran, and a test
reading Cargo.lock fails on a winit other than 0.30 or glutin other
than 0.32. Same switch as the driver warm-up (`TEXT3_GL_WARM=0`).

| Instrumented builds, quiet VM, 20 alternating rounds, medians, ms after `main()` | without | with |
|---|---|---|
| keyboard table built at | 91–94 (inside `set_visible`) | 33–35 (while waiting for the driver) |
| `set_visible` | 25.8–26.6 | 12.9–14.0 |
| `window` | 74.1–77.7 | 71.8–73.1 |
| `first_frame` | 108.4–113.6 | 93.6–96.5 (−13 %) |

Two clean release A/B series (main `54e7113` against the change, 25
and 30 alternating runs, empty window and a 2000-line file) ran while
other builds loaded the host, so the VM was 2–5× slower than usual:
`first_frame` medians −12.8 % and −12.2 % (empty), `text_frame` −11.7 %
and −6.3 % (file), with wide spread (paired medians −2.5 to −44 ms). At
worst the change is neutral: the same table is built once on the main
thread before the first frame either way, now at a moment when that
thread would otherwise wait. Real key presses typed into a CRLF file in
both builds saved identical bytes. The owner's PC decides; on a native
CPU the table probably takes a few ms rather than 10.

Still on the main thread after the driver (VM): glutin's helper context
and WGL extensions 7.6 ms, the real context 6.8, shaders 5.0, AccessKit
2.2, the rest of the window activation about 4 ms. Upstream ideas: winit
could build the table on the first key instead of on focus; glutin
could skip its helper context when the extensions are already known.

### Steps recorded by every build (2026-12-23, #554)
The tables above needed instrumented copies of eframe, so the owner's PC,
the only machine here with a real Windows OpenGL driver, never had its
span split. The vendored eframe (D51) now reports its steps to
`TEXT3_MEASURE_STARTUP`; without that variable nothing is installed. Each
mark is the time a step ended; its cost is the gap from the mark before it
on the main thread (`gl_driver` is on its own thread):

| Mark | Step that ended |
|---|---|
| `options` → `event_loop` | winit event loop |
| `main_window` | main window created, hidden (with the warm-up only) |
| `keys_table` | winit's keyboard table (with the warm-up only) |
| `gl_config` | wait for the driver, helper context, pixel format; without the warm-up also the window |
| `gl_context` | OpenGL context |
| `gl_surface` | surface, make current, swap interval |
| `gl_painter` | GL functions, shaders |
| `accesskit` → `window` | AccessKit adapter |
| `first_ui` → `painted` | first frame drawn |
| `shown` | window made visible |
| `swapped` → `first_frame` | buffers swapped |

On the owner's PC, once a nightly has this:
`powershell -ExecutionPolicy Bypass -File run-windows.ps1 -Only start`.
The report's "Text³ inside" line lists the medians. Not measured yet: no
start-up numbers were taken for this change.

## Memory of a large highlighted file (2026-12-04, #570)
Why a 2 MiB Markdown file in Source view sat at ~387 MiB RSS in the
headless test process (found while measuring #387's split view). New bench `preview_bench::source_memory`
(`TEXT3_MEM_EXT=md|txt|rs`, `TEXT3_MEM_TABS`, `TEXT3_MEM_OFF=wrap,counts,
spell,suggest,minimap`; heap = bytes malloc'd and in use from
`/usr/bin/heap`, which unlike RSS and the physical footprint does not
move with memory pressure or freed pages the allocator keeps). Release,
Apple M5, main = 7c8644f, two runs each (identical heap numbers).

Feature switches at 2 MiB .md (RSS): all on 388; wrap off 384; spell
check off 369 (NSSpellChecker's ICU data); counts, suggestions, minimap
± 1. The same text as .txt: 43 MiB RSS, 8.4 MiB heap. So almost all of
it is Markdown highlighting. Heap profile (`MallocStackLogging=lite`,
`malloc_history -allBySize`, profiling build), 2 MiB .md, idle:

| What | MiB | Allocations |
|---|---|---|
| Tree-sitter tree of the Markdown block grammar (kept for incremental edits) | 198 | 1 962 000 |
| Trees of ~65 000 injected layers (inline per paragraph, fenced code) | 114 | 1 231 000 |
| Layer bookkeeping (range lists, `Box<Layer>`, injection lists) | 25 | 130 000 |
| Spans (worker 12, UI 7.4) | 19 | 46 |
| Rope, wrap rows, egui and the harness | < 10 | |

The real app adds the window, wgpu and Metal (about 100 MiB at idle,
"Start-up and memory" above) but the same syntax worker, so a 2 MiB
Markdown file should cost it about the same 330 MiB on top; not measured
in a GUI session here.

Fixed (cheap and safe): the worker keeps analyses of tabs neither shown
(active tab, split panes) nor analysed last only up to 1 MiB of text in
all (`KEEP_OTHERS_BYTES`; it kept the last four whatever their size); a
from-scratch analysis is not cancelled by newer requests for its own
tab, so typing in a tab whose analysis was dropped gets colours after
one fresh parse (about 1 s at 2 MiB of Markdown) and incrementally from
then on (the first version restarted the parse with every key: no
colours until typing stopped); after from-scratch analyses only, layer
lists, spans and folds lose their spare capacity (nothing extra per
edit); `CharSpan` with `u32` offsets (12 bytes, was 24).

Main = 776d473 with this bench file, branch = it merged, release,
Apple M5, both builds side by side and run in turns. Heap (identical in
every run) and RSS (two runs):

| Case | Heap MiB | RSS MiB |
|---|---|---|
| 2 MiB .md, one tab | 335.7 → 318.6 | 386.9–387.6 → 380.9–382.7 |
| 2 MiB .md, three tabs | 1003.3 → 342.6 | 1049.9–1052.6 → 710.6–710.7 |
| 2 MiB .rs | 111.3 → 104.4 | 143.3–145.2 → 137.4–139.1 |
| 256 KiB .md (first version, 7c8644f) | 45.1 → 42.8 | 85.8 → 83.3–83.4 |
| 2 MiB .txt (first version) | 8.4 → 8.4 | 42.8–43.4 → 42.8–42.9 |
| 2 MiB .md after typing 20 characters (`outline_memory`, panel closed) | 324.9 → 322.5 | 707.3–711.0 → 698.6–700.2 |

RSS after the three-tab run and after typing stays high: the freed trees'
pages stay with the allocator until the system asks for them (#577).

Highlighting while typing (`syntax::bench::bench_one_char_edit`, time
from submitting a one-character edit to its result, median of 30 edits
per run; ten runs each, main and branch in turns, load average 4 to 16
from other agents' builds; median of the runs, ms): Rust 1 MiB 12.29 →
11.54, JSON 512 KiB 3.04 → 3.04, Markdown 512 KiB 15.34 → 14.98,
Markdown 2 MiB 71.38 → 70.89; fastest run 14.27 → 14.26 and 68.89 →
68.60 for the two Markdown sizes. The first version of this change also
dropped spare capacity on every edit and was 2 to 6 % slower on
Markdown; that is gone.

Left, filed with these numbers: the block tree (#575), the inline
layers' trees (#576), the full re-analysis after each typing pause, 1 s
of CPU at 2 MiB of Markdown, and the pages it leaves behind (#577).

Typing right after opening (CI `type-4mb-rs` on ubuntu-latest, budget
260 MiB peak RSS; main 157–177): with every from-scratch analysis left
uninterrupted by keystrokes, the 4 MB file's first parse finished while
typing went on (on main typing keeps interrupting it, so the run ends
without a syntax tree): 276.3 MiB. Freeing the incremental trees before
settling (from 1 MiB of text, `SETTLE_FREES_FROM`, part of #577) left it
at 275.6–277.3. Now only an analysis the worker itself let go of (budget
or settling) runs on through same-tab requests; a first analysis is
interrupted as on main (CI numbers in #578). On the Ubuntu VM (aarch64, 7 runs, VM
shared with other agents' builds, load 11–14 on 4 cores) the peak
depends on timing: main median 223.2 MiB (max 227.5), the first version
193.2 (225.1), with the settle change 176.2 (210.1, 11 runs).

## Windows VM: opening 100 MB, where the time goes (2026-12-04, #312)
Opening a 100 MB file from the command line, as the editor comparison
does. Windows 11 Pro 26H2 ARM64 VM (4 virtual cores, 8 GB, UTM on an
Apple M5; GLOn12 on WARP, Text³'s default glow renderer; Defender on),
release builds for aarch64-pc-windows-gnullvm of main `501b6a0` and of
this change. `scripts/bench/editors.py --only open-100mb start --runs 9
--candidate …` (main, branch and Notepad++ 8.9.9.1 alternating), which
now also keeps Text³'s start-up marks for the open runs. Raw data:
bench/results/2026-12-04-open-100mb-windows-vm.json.

Main, median ms since `main()` (startprobe marks): `files` 189 (the file
read, decoded and built into a rope before the window is made),
`window` 250 (window and renderer: 61 ms), `text_frame` 298 (first frame
with the text: 48 ms). Per-thread CPU (GetThreadTimes, own sampler) and
the load path alone (`text3_io::load_into` into a rope, 4 runs): FNV-1a
over the bytes 100 ms, building the rope 60 ms, reading 6 ms, UTF-8
check 2 ms; about half of the UI thread's time in the load was kernel
time (page faults for the rope). After the first frame one more thread
works for about 170 ms of CPU: the word-wrap row map of the whole file
(`view.rs`, all platforms), which the *ready* time counts. The VM has no
CPU sampling profiler (xperf's PROFILE provider is not supported there).

The change: the files named at start-up load on a thread of their own
while settings, recovery, window and renderer are made (`Preload`,
joined when the app is built), and files from 4 MiB up are hashed on a
second thread while the text is decoded and the rope built (same
FNV-1a value, so fingerprints and recovery snapshots are unchanged).

| Open 100 MB, median (p95) | main | branch | Notepad++ |
|---|---|---|---|
| Window | 326 ms | 195 ms | 335 ms |
| Ready | 585 (697) ms | 443 (484) ms | 435 (486) ms |
| First frame with the text, in-app | 298 ms | 170 ms | |
| Working set / private bytes | 218 / 185 MiB | 220 / 185 MiB | 264 / 232 MiB |
| Start with a 2000-line file, window | 147 ms | 146 ms | 206 ms |

`scripts/bench/workloads.py --only open-10mb open-100mb --runs 3` (wgpu
on WARP; the file is opened after the first frame), 2 alternating rounds
per build: open-100mb `shown_ms` 232.9 → 153.5 ms, `open_call_ms` 195.8
→ 116.8 ms, peak memory 186.7 → 189.9 MiB (the hashing thread and its
two queued 1 MiB pieces); open-10mb `open_call_ms` 21.0 → 15.9 ms, peak
82.6 → 84.7 MiB. macOS (Apple M5, load path alone, alternating, median):
100 MB 124.8 → 99.2 ms, 10 MB 12.5 → 10.3 ms, 1 MB and 4 KB unchanged
(1.25 and 0.02 ms).

Reading: in the VM the window now comes 130 ms sooner than on main and
140 ms before Notepad++'s, and *ready* is level with Notepad++. What is
left after the window is mostly the word-wrap row map (above). Not
measured: the owner's Windows PC with a graphics card (#306: ready
876 ms against Notepad++ 606 ms), where window and renderer creation
take longer and hide more of the load; `scripts/bench/run-windows.ps1`
measures it.

## Windows VM: opening 100 MB, second look (2026-12-06, #312)
The same 100 MB generated log file opened from the command line in the
Windows 11 ARM64 VM (4 cores, GLOn12 on WARP), release builds for
aarch64-pc-windows-gnullvm of main `9d4116a` and of this change. Where
the time goes was found with a per-thread sampler (every 5 ms:
`GetThreadTimes` and `QueryThreadCycleTime` for each thread, its name,
and the module its start address is in) and temporary frame traces:

- Before the first frame, the load (`text3-open` building the rope,
  `text3-hash` with FNV-1a, about equally long) still ends after the
  window: `app` waits about 45 ms for it. FNV-1a is serial (one
  multiply per byte), so it cannot be split; moving it after the open
  would change when a fingerprint exists (G4), so it stays.
- In the first frame the status bar's line-ending scan over the whole
  rope took 7–18 ms on the UI thread.
- After it, the word-wrap row map took 43–74 ms on one thread; the
  Windows spell checker's COM engine is made in the second frame (about
  10 ms); the later frames are mostly WARP's painting.

The change: `RowMap::build` wraps a document from 8 Mi chars without
folds in up to 8 runs of lines on threads of their own and joins them
(identical rows), and `Editor::open` finds the line-ending style in the
loader's pieces while they are in the cache, so the first frame does
not scan the rope.

| VM, 15 alternating runs, median | main | branch |
|---|---|---|
| Word-wrap rows of the whole file (thread, traced) | 46 ms | 30 ms |
| First frame laid out (`first_ui` − `app`) | 19.3 ms | 12.4 ms |
| First frame with the text (`text_frame`) | 176 ms | 178 ms |
| Text³'s own threads quiet, since launch (sampler) | 455 ms | 433 ms |

The host was busy with other builds during these runs (load average
4–40), so the editors.py *ready* times taken alongside (21 runs) moved
by less than their spread and are not shown. On an Apple M5 (load path
alone, release, 15 runs, median): the row map 15 → 5 ms (8 parts), the
line-ending scan in 1 MiB pieces during the load 2.8 ms instead of
4.1 ms over the finished rope in the first frame.

Review changes (same PR): a split build uses one thread fewer than the
cores (at most 8), only one split build runs in the process at a time
(others scan on their own thread as before), and a wrap whose job was
replaced (a new width during a window drag) stops within a line. Memory
of the row map for 100 MB at 80 columns, bytes allocated above the rope
(counting allocator, Apple M5): main peaks at +36.3 MiB and keeps it
(one scan reserves a row per line plus one per 80 chars and never gives
the rest back); the split build peaks at +42.5 MiB for a moment while
the runs are joined and keeps +21.3 MiB (exact). Opening a file with
Revert or Reopen with Encoding still finds its line endings in the
first frame's status bar (lazily, as before).

Reading: both changes take work off the path to *ready*, but in the VM
the largest parts left are the load (FNV-1a) before the first frame and
WARP's painting after it. The owner's PC with a graphics card paints
much faster and has 12 cores for the row map, so the change should show
more there; `scripts/bench/run-windows.ps1 -Only open-10mb,open-100mb`
on the PC decides #312.

## Opening 100 MB: the content hash in lanes (2026-12-22, #312)
The second look above says FNV-1a "is serial (one multiply per byte), so
it cannot be split". That was wrong. A byte changes only the low 8 bits
before the multiplication, so a part of the file can be hashed on its own
once the low byte it starts with is known, and that byte can be found
ahead with bit operations on 512 bytes at a time. `text3-io/src/fnv.rs`
explains it (our own derivation; constants from RFC 9923). The value is
the same, so stored fingerprints and recovery snapshots stay valid; the
hash still runs on the one `text3-hash` thread.

Headless, `open_wrapped_ready_times` (whole window's `ui`), Apple M5,
release, main `cced2c73` and this change, 8 rounds with the order swapped
each round, 8 runs each (64 per build), load average 2-4. Median (p95), ms:

| File | | main | branch |
|---|---|---|---|
| 100 MB | open call | 113.5 (116.2) | **62.7 (65.7)** |
| | first frame with the text | 117.0 (121.6) | **66.4 (69.5)** |
| | ready | 140.7 (144.6) | **90.2 (93.9)** |
| | process CPU | 200 (210) | **150 (160)** |
| 10 MB | open call | 21.1 (24.2) | **14.1 (18.0)** |
| | ready | 47.4 (60.3) | **38.5 (51.8)** |
| 1 MB | open call | 4.0 (5.8) | 3.7 (5.0) |
| | ready | 14.8 (29.3) | 13.8 (29.0) |

The hash alone (`cargo test -p text3-io --release --lib probe_hash_time
-- --ignored --nocapture`, 100 MiB): 99 → 46 ms. A first version that
took 64 bytes at a time was dropped: 100 MB opened faster, but 10 MB
opened about 2.5 ms slower than main, as it gained nothing on a slow or
idle-clocked core.

Not measured: Windows, Linux and any x86-64 processor. On the owner's PC
the load runs beside the window's creation, so *ready* can gain at most
the time the window waits for the load there, which is not known.
`scripts/bench/run-windows.ps1 -Only open-10mb,open-100mb` on that PC
decides #312.

## Spell check of huge Markdown lines and Next Spelling Error (2026-12-04, #502)
After #493 (blocks of long lines) and #519 (lines above the view), a
Markdown file's spell check still copied a line longer than the view
whole, twice, on every edit (the pass that finds code, links and tags),
and Next Spelling Error copied and split a whole line before it looked
at its 300 ms limit. Now the Markdown pass reads only the start of a
line over 4096 chars and finds its code, links and tags in each 1024-char
block it checks (read with up to 256 chars before the block); Next Spelling Error reads such lines in the same blocks,
from the caret's, and checks its limit before each block.

`cargo test -p text3-app --release --bin text3 -- --ignored --nocapture
--test-threads=1 --exact shell::frame_bench::long_markdown_line_frame_times
shell::frame_bench::next_spelling_error_long_line_times`, Apple M5, the
same benches built from main 643a2a5 and from this branch, 2 rounds
alternating; load average 11–63 (other agents' builds), so the main
column of round 1 was much slower and is left out. An engine that knows
every word (`AllWords`, `AllBut`), so the numbers are Text³'s own work.
Files: one Markdown line of made-up words, every 31st in inline code,
a link or a tag, and a short last line. Per-frame `ui` p50 / p95.

| Case | main | branch (2 rounds) |
|---|---|---|
| 10 MB line, unwrapped: typing at the start | 35.7 / 40.6 ms | 1.0–1.3 / 2.5–2.8 ms |
| 10 MB line, unwrapped: Page Down | 0.18 / 36.8 ms | 0.06 / 1.1 ms |
| 10 MB line, unwrapped: typing after End | 42.0 / 60.7 ms | 0.8–1.3 / 2.1 ms |
| 10 MB line, wrapped: typing at the start | 64.6 / 124.5 ms | 34.7–38.5 / 44–53 ms |
| 10 MB line, wrapped: Page Down | 0.77 / 38.6 ms | 0.61–0.71 / 1.5–3.2 ms |
| 10 MB line, wrapped: typing after End | 68.9 / 83.8 ms | 31.9–37.9 / 39–48 ms |
| 100 MB line (.md): Next Spelling Error, error 1 MB after the caret | 2,805 ms | 23–45 ms |
| 100 MB line (.md): from near the end, error after the caret | 2,370 ms | 0.1–0.2 ms |
| 100 MB line (.md): Previous from near the end | 2,327 ms | 0.1–0.2 ms |
| 100 MB line (.md): next error 99 MB away | 3,680 ms in one frozen press | 300 ms a press, says it is still looking; found on the 10th press (2.3 s in all, at load 31) |
| 100 MB line (.txt): error 1 MB after the caret | 1,882 ms | 24–34 ms |

The wrapped typing frames that remain (about 35 ms) are not this
change's spell code (unwrapped, the same code runs in frames of about
1 ms in all); they are followed up in #553. Next Spelling Error now stops at its limit
inside a line too. When it does, it says it is still looking and names
the shortcut (before, the limit between lines showed "No spelling
errors."); pressing again continues where it stopped, so the second
unknown word, 99 MB further along the line, is found on the tenth press
instead of after 3.7 s of frozen window.

Normal files, same builds (`pagedown_frame_times`, 10 MB of short
lines; `preview_bench::jump_frame_times` with `TEXT3_JUMP_BENCH=10`,
typing at the end of 10 MiB of Markdown), 2 rounds, p50: Page Down
0.397–0.411 → 0.403–0.410 ms, typing 0.69–0.73 → 0.71–1.99 ms (the
1.99 ms round ran at load average 39; the other 0.71), Markdown typing at the end
wrapped 1.04–1.96 → 0.92–1.32 ms, unwrapped 0.56–0.71 → 0.62–0.80 ms:
within the noise of a loaded machine; the code on these paths is one
length check per line.

## Markdown inline layers without kept trees (2026-12-04, #576)
Follow-up of #570: the ~65 000 injected layers of a 2 MiB Markdown file
(inline content per paragraph, heading and list item; fenced code) kept
a Tree-sitter tree each, 114 MiB. Now an injected layer without
injections of its own spanning at most 4 KiB keeps no tree between
analyses; it is parsed again from its ranges when an edit reaches it or
a highlighted region needs it, and the tree is dropped after the
highlight pass. Base = `mem-md-source-570` (799530e, #578), branch = it
plus this change; release, Apple M5, both builds side by side and run in
turns, load average 4.4 to 5.8.

| Case | Heap MiB, base → branch | RSS MiB |
|---|---|---|
| 2 MiB .md, idle | 318.6 → 214.6 | 382.6 → 380.6 |
| 512 KiB .md, idle | 82.9 → 56.6 | 129.9 → 128.8 |
| 2 MiB .md after typing 20 characters (`outline_memory`) | 321.5 → 217.6 | 698.8 → 586.2 |
| 2 MiB .rs | 104.4 → 104.4 | 139.3 → 137.6 |
| 2 MiB .txt | 8.4 → 8.3 | 42.8 → 42.8 |

Idle RSS stays: the first analysis still builds every layer's tree
before the highlight pass drops them, so the peak is the same, and the
allocator keeps the freed pages until the system asks for them (#577).

Highlighting while typing (`syntax::bench::bench_one_char_edit`, median
of 8 runs' edit medians, ms, base → branch): Markdown 512 KiB 15.35 →
14.43, Markdown 2 MiB 70.37 → 68.50, Rust 1 MiB 11.65 → 11.54, JSON
3.04 → 3.04, HTML 2.59 → 2.44, PHP 5.78 → 5.77. An edit inside a
paragraph parses that paragraph's inline layer from scratch (microseconds)
instead of updating its tree. A from-scratch analysis is 3 to 6 % slower
(512 KiB 269.9 → 285.9 ms, 2 MiB 975 → 1008 ms): freeing the dropped
trees. That is the first analysis of a file and the check after each
typing pause (settle, #577), both on the syntax worker; the Markdown
preview's highlighter for fenced code blocks (preview.rs) runs on the UI
thread and builds and drops such layers too, microseconds per block
(#573 moves it off).

Large edits: an edit whose region was at least half of the document used
to highlight the whole document again, which now parsed every tree-less
layer outside the edit too. Such an edit now highlights only its region
(`bench_paste_half_markdown`: a 1100 KiB paste into 1000 KiB of
Markdown, median of 7, three alternating runs): base 662.7–671.6 ms,
this change before 849.3–868.9 ms (+29 %), after 579.7–592.0 ms
(−12 %). The release stress test (`stress_incremental_equals_fresh`)
checks the same number of updates as on the base (Markdown 3280,
7 trees unlike a fresh parse on both); more of them are now partial,
each still equal to a full highlight.

## Owner's Windows PC, nightly 5e02d73 (2026-12-04)
The editor comparison on a Windows PC with a graphics driver, the
machine most Windows users have. It replaces the Windows VM as the
Windows column of the scoreboard and docs/PERFORMANCE.md ("Compared with
other editors: Windows"); the VM run stays in
bench/results/2026-11-30-editors-windows-vm.json.

Machine: the owner's Windows 11 PC (build 26300), AMD Ryzen 5 7535HS
(x64, 12 logical CPUs) with AMD Radeon 660M graphics and the vendor
driver, 1920 × 1080 screen, the owner's desktop session. Method: the owner ran
`scripts/bench/editors.py --text3-wgpu` (as `scripts/bench/run-windows.ps1`
does): every editor started and driven from outside the same way, a
fresh scratch profile per launch, one warm-up, alternating order; 10 runs
for start, 5 per open, 3 × 40 typed keys and 3 × 30 Page Downs per editor,
median / p95. Text³ is the nightly build of main 5e02d73 (after the
0.2.4 tag; the binary reports 0.2.4). Text³ draws with its default OpenGL
(glow); "Text³ (wgpu)" is the same executable with
`TEXT3_RENDERER=wgpu` (Direct3D 12 on the same GPU). Raw data, every
run: bench/results/2026-12-04-editors-windows-pc.json, the file
editors.py wrote on the PC.

| Test | Text³ | Text³ (wgpu) | Notepad++ 8.9.9.1 | Sublime Text 4215 | VS Code 1.148.0 | Notepad 11.2609 |
|---|---|---|---|---|---|---|
| Start, 2000 lines: window | 321 / 333 ms | 414 / 420 ms | 351 / 363 ms | **190 / 200 ms** | 1,621 / 1,642 ms | 355 / 402 ms |
| … working set / private | 88.5 / 93.2 MiB | 179 / 332 MiB | **58.3 / 40.5 MiB** | 84.7 / 44.5 MiB | 1,415 / 1,186 MiB | 156 / 85.9 MiB |
| Open 10 MB: ready | **368 / 438 ms** | 440 / 455 ms | 498 / 527 ms | 774 / 800 ms | 5,115 / 5,539 ms | 4,594 / 4,719 ms |
| … window | 368 ms | 440 ms | 356 ms | 192 ms | 1,631 ms | 545 ms |
| … working set / private | 105 / 110 MiB | 194 / 349 MiB | 81.5 / 63.5 MiB | 128 / 89.7 MiB | 1,462 / 1,247 MiB | 200 / 130 MiB |
| Open 100 MB: ready | 877 / 921 ms | 946 / 975 ms | **626 / 643 ms** | 3,666 / 3,706 ms | 3,802 / 5,919 ms | 19,247 / 19,303 ms |
| … window | 560 ms | 627 ms | 481 ms | 197 ms | 1,626 ms | 2,052 ms |
| … working set / private | **233 / 246 MiB** | 319 / 485 MiB | 274 / 255 MiB | 328 / 293 MiB | 1,505 / 1,307 MiB | 604 / 536 MiB |
| Typing, 2000 lines | 15.7 / 17.0 ms | 15.7 / 16.8 ms | **15.3 / 16.6 ms** | 15.8 / 33.6 ms | 15.4 / 34.3 ms | 49.1 / 67.1 ms |
| Typing, 10 MB | 16.1 / 17.3 ms | 16.3 / 17.7 ms | 182 / 184 ms | **15.1 / 16.3 ms** | 32.1 / 34.1 ms | 65.3 / 133 ms |
| Page Down, 10 MB | 15.8 / 17.2 ms | 15.8 / 16.9 ms | **14.9 / 16.5 ms** | 15.2 / 33.4 ms | 32.5 / 48.0 ms | 15.7 / 50.0 ms |
| Size on disk | 44.1 MiB (exe) | same | 26.4 MiB (portable) | 65.8 MiB (portable) | 1,088 MiB (zip) | 17.7 MiB (package) |

Median / p95; open windows are medians only. No key was missed (120
typed, 90 Page Downs per editor). Bold: the best of the five editors
(Text³ (wgpu) is not counted).

Text³'s start-up marks, median ms since its `main()` (2000-line file):

| Mark | glow | wgpu |
|---|---|---|
| settings | 0.5 | 0.5 |
| files | 5.0 | 5.0 |
| window (window and renderer made) | 149 | 238 |
| app | 157 | 250 |
| first_ui | 167 | 260 |
| first_frame = text_frame | 194 | 289 |

Against the targets:
- **Start-up** (warm ≤ 250 ms from launch to the first frame, G2):
  missed. The window is seen from outside at 321 ms; inside, the first
  frame is 194 ms after `main()`. Second of five (Sublime Text 190 ms),
  ahead of Notepad++ (351 ms), which was the goal of #373. 144 ms of the
  194 ms is eframe making the window and the OpenGL context (`files` →
  `window`), against 45 ms for Text³'s own shell, layout and first paint:
  #554. About 127 ms more is before `main()` or between the first present
  and the window being seen, not measured yet. The first run on this PC
  (2026-11-30, #306) measured 661 ms, with a harness that could not keep
  the keyboard; the two runs are not an A/B.
- **Open 100 MB** (≤ 2 s; #312, beat Notepad++): 877 ms, second, 251 ms
  behind Notepad++. PR #546 (load beside the window, hash beside the
  read) measured −142 ms *ready* in the Windows VM; a re-run here is
  needed once it ships.
- **Open 10 MB**: first, 130 ms ahead of Notepad++.
- **Memory, small file** (D34: working set on Windows ≤ 100 MiB, met;
  #309: ≤ 58 MiB, Notepad++): 88.5 MiB, third, 30 MiB above Notepad++ and
  3.8 above Sublime Text. Private bytes 93.2 MiB against 40.5 and 44.5.
  D45 restated only the macOS target; the Windows one is unchanged.
- **Memory, 100 MB file**: first (233 MiB working set, Notepad++ 274).
- **Typing into 10 MB**: 16.1 ms, 11 times faster than Notepad++ (182 ms)
  and level with Sublime Text (15.1); the same as typing into 2000 lines.
- **Typing into 2000 lines and Page Down**: the first four editors are
  within 1 ms of each other (14.9–15.8 ms), so the order there is noise;
  Text³'s p95 (17 ms) is about half of Sublime Text's (34 and 33 ms).
- **Renderer** (D36, #327): on this GPU OpenGL is ahead of Direct3D 12 in
  start-up and opening (start 321 against 414 ms, 10 MB 368 against
  440 ms, 100 MB 877 against 946 ms), level in typing and Page Down, and
  far lighter (private bytes at start 93 against 332 MiB; 246 against
  485 MiB with 100 MB), with the same typing. This confirms glow as the
  Windows default on a PC with a graphics driver.

## Word wrap of a large file after it opens (2026-12-04, #547)
After the first frame a wrapped file's display rows are built on a
thread over the whole file (`RowMap::build`); in #312 that was most of
the time between the window showing the text and the process going
quiet. The build now scans the rope's chunks eight bytes at a time and
wraps char by char only lines that may not fit; while it runs, the
lines around the caret are wrapped at once and the caret (or the top
line) stays in place when the rows arrive.

`RowMap::build` alone (`cargo test -p text3-core --release --lib
probe_build_time -- --ignored --nocapture`, Apple M5, 5 runs, same
rows checked equal):

| Text | before (line by line) | after |
|---|---|---|
| 100 MB of `workloads.py` log lines, 110 columns (one row each) | 143–157 ms | 19–22 ms |
| 50 MB of 108-char lines, 80 columns (every line wraps) | 244 ms | 245 ms |

Opening 100 MB with wrap on, headless (`cargo test -p text3-app
--release --bin text3 open_wrapped_ready_times -- --ignored
--nocapture`, the whole window's `ui` at 1000 × 700 pt, main 9a73b85
and this branch built in separate target directories, 6 rounds
alternating, 3 runs each, load average 9–17 from other builds).
*Ready*: the frame that takes the wrap thread's rows; CPU: the whole
process from the open call to 300 ms after that (`ps`, 10 ms steps).
Median (p95):

| Open 100 MB | main | branch |
|---|---|---|
| open call (read, tab) | 174 (288) ms | 184 (242) ms |
| first frame with the text | 195 (317) ms | 199 (263) ms |
| ready | 436 (555) ms | **230 (306) ms** |
| first frame to ready | 197 (266) ms | 27 (48) ms |
| process CPU | 380 (410) ms | **200 (220) ms** |

Frames in a wrapped 10 MB file (`pagedown_frame_times`, 3 rounds
alternating, same load), p50 per round: Page Down `ui` 0.44 / 0.46 /
0.42 ms → 0.44 / 0.43 / 0.43 ms, pointer move 0.053 / 0.055 / 0.050 →
0.052 / 0.052 / 0.051 ms, typing 1.20 / 1.60 / 0.72 → 0.73 / 0.78 /
0.82 ms (an earlier run at load 8, with main's binary wrongly linked
to the new `text3-core` but this view: typing 0.62–0.63 ms both):
unchanged within the noise.

Files whose lines mostly wrap (long paragraphs at a narrow width) are
not faster: their time is `wrap_line` itself.

## Settling only what can differ, later in large files (2026-12-05, #577)
The syntax worker analysed every incremental result again from scratch
300 ms after the last edit, to replace results that Tree-sitter's
incremental parse got differently. Now a result counts as settled unless
a layer has a syntax error, an untrusted grammar, or is a Markdown inline
layer updated from an older tree since its last fresh parse (#594's
emphasis quirk; small inline layers are parsed from scratch, #576). The
check walks every layer: 0.12 ms at 2 MiB of Markdown
(`bench_may_differ`).

Which grammars are trusted comes from the release stress test, which now
covers all 29 Tree-sitter grammars and asserts that every result counted
as settled has the colours and folds of a fresh analysis (20 seeds × 300
random edits each). Results with other colours or folds:

| Grammar | Checked | Other colours or folds |
|---|---|---|
| PowerShell | 2780 | 24 (same trees) |
| R | 2262 | 4 (same trees, or the highlight region unlike a full one) |
| Diff | 4441 | 6 |
| Tsx | 1307 | 2 (and 2 trees unlike a fresh parse, cause not yet known) |
| JavaScript | 1696 | 38, all from known Tree-sitter quirks: its comment quirk can move the end of a fold, and a new one (a `<!--` line kept as a comment where a fresh parse finds an error, after a chain of edits; reproduced with Tree-sitter alone) |
| Markdown | 4154 | 0 (6 emphasis quirks, all flagged) |
| the other 23 | 900–4290 each | 0 |

Those five grammars are untrusted: their results are always settled, as
before. PowerShell, R, Diff and Tsx are tracked in #626, and the stress
test tolerates their differences. JavaScript is not tolerated: the test
still fails on any JavaScript difference that is not one of its known
quirks. Results that still need settling wait 2 s a MiB (300 ms to 10 s).
After real frees of 1 MiB or more of text's analyses (a tab closed, an
analysis evicted, trees dropped for settling, a failed analysis; not an
incremental replacement, which shares most trees) the worker gives
memory back when idle, at most once per 30 s: `malloc_trim` on Linux
(glibc); macOS's footprint already drops on free.

Headless, release, base = #586 (bd15b0c), runs alternating. CPU used
during a typing pause after five keystrokes (`bench_settle_cpu`, Apple
M5, two runs each):

| Document | 1 s pause | 3 s pause | 6 s pause |
|---|---|---|---|
| Markdown 2 MiB | 790–800 → 0–10 ms | 1010–1100 → 0 ms | 1010–1050 → 0 ms |
| Markdown 256 KiB | 170 → 0 ms | 150–170 → 0 ms | 140–170 → 0 ms |
| Rust 1 MiB | 130–170 → 0 ms | 120 → 0 ms | 120–150 → 0 ms |

Typing (`bench_one_char_edit`, 8 alternating runs, load 6–14): within
the noise of the machine; the two quietest rounds, base → branch:
Markdown 2 MiB 72.2 / 73.2 → 73.6 / 71.2 ms, 512 KiB 15.2 / 16.1 → 16.1 /
16.7 ms, Rust 1 MiB 12.5 / 13.4 → 13.1 / 12.5 ms, JSON 3.05 → 3.05 ms.
The keystroke after a 1.2 s pause in 2 MiB of Markdown: 332–2496 →
62–138 ms (6 runs), no settle in its way.

Ubuntu 24.04 VM (aarch64, UTM), RSS, two runs each (identical):

| Case | Base | Branch |
|---|---|---|
| One 2 MiB Markdown tab | 381.4 MiB | 381.4 MiB |
| Three 2 MiB Markdown tabs (two evicted), at once | 621.7 MiB | 619.5 MiB |
| The same, 35 s later | 621 MiB | 453 MiB |
| After typing 20 characters into 2 MiB of Markdown | 507.4 MiB | 494.3 MiB |
| The same, 12 s later | 507.4 MiB | 494.3 MiB |

The three-tab case gives memory back once the second eviction's trim is
due (30 s after the first); typing frees no whole analyses, so nothing is
trimmed there, and the 13 MiB is the settle pass not run. macOS RSS is
unchanged by design (freed pages stay in RSS there, not in the
footprint).

## Why four grammars' incremental results differed (2026-12-06, #626)
The release stress test's cases for PowerShell, R, Diff and Tsx, replayed
with Tree-sitter alone and compared node by node with bounds (`to_sexp`
hides unnamed nodes and bounds): R was our re-highlighting (a change
reaching over several statements did not widen to them; fixed, R trusted
again), the others are Tree-sitter's (PowerShell and Diff: node bounds,
Tsx: JavaScript's comment placement) and stay always settled. All 29
grammars now pass the stress test with no tolerance for unexplained
differences. The wider re-highlight costs nothing measurable
(`bench_one_char_edit`, 6 alternating runs, load 2–4, edit median, base
= #621 d28aaee → branch): Markdown 2 MiB 64.7 → 65.1 ms, 512 KiB 13.3 →
13.3 ms, HTML 512 KiB 2.44 → 2.44 ms, PHP 512 KiB 5.49 → 5.77 ms (the
runs alternate between 5.49 and 5.77 on both).

Follow-up (2026-12-06, #626): the PowerShell, Diff and Tsx cases,
minimised to 6–58 bytes, all need a syntax error that a later edit fixes
(Tree-sitter keeps what its error recovery built). Those grammars are now
settled only after a syntax error, until a fresh parse; JavaScript stays
always settled. CPU in a typing pause after five keystrokes
(`bench_settle_cpu` with temporary 512 KiB cases, base = #634 9003d55,
Apple M5, load 5–14, 1/3/6 s pauses, two runs each): PowerShell 100–110 →
0 ms, Diff 60–80 → 0–10 ms; Tsx 80–100 → 30–120 ms because that
benchmark's keystroke lands in JSX and makes a syntax error (settled on
both). Typing (`bench_one_char_edit`, same runs, edit median, base →
branch): JSON 512 KiB 3.36 → 3.05 ms, Markdown 2 MiB 71.1 → 67.0 ms,
HTML 2.74 → 2.77 ms, PHP 6.09 → 5.50 ms, PowerShell 5.48 → 5.18 ms; a
third pair of runs at load 55–63 (other builds) was dropped. The
keystroke after a pause (12 per language, load 25–65) was within the
noise of that load.

Review of #661: the first version kept every grammar settled after a
fixed syntax error. `bench_settle_cpu` now has typo cases (a `(` at the
start of a line typed and deleted twice). CPU per pause at 1/3/6 s, two
runs each, load 3–15, main (fa02ec0) / first version / fixed: Rust 1 MiB
typo 0 / 0–150 / 0 ms, Python 512 KiB typo 0 / 90–110 / 0 ms,
PowerShell 512 KiB letters 80–100 / 0 / 0–10 ms, PowerShell typo
60–100 / 70–100 / 70–100 ms (settled after the error on all three), Tsx
512 KiB typo 70–110 on all three, Markdown and Rust letters 0–10 on all
three. The lingering mark is now kept only for PowerShell, Diff and Tsx.

## Large Markdown in chunks without trees (2026-12-06, #575)
Markdown from 256 KiB is analysed in chunks of about 8 KiB (at most
32 KiB) that start where a block starts at the top level, and keeps no
syntax trees; an edit parses the chunks it reaches again (design in
`crates/text3-language/src/chunked.rs`). Base = the #634 branch
(6d6dcb7, with #586 and #621), branch = it with this change; release,
Apple M5, both builds side by side and run in turns.

Memory, `source_memory` (one tab, source only, idle; heap identical in
every run, RSS three and two runs):

| Case | Heap MiB | RSS MiB |
|---|---|---|
| 2 MiB .md | 214.7 → 25.8 (26.0 after the review fixes) | 380.6–381.1 → 63.5–64.8 |
| 512 KiB .md | 56.6 → 8.8 | 129.4 → 48.9–49.1 |
| 2 MiB .md after typing 20 characters (`outline_memory`) | 218.3 → 23.8 | 518.7 → 101.6 |

Typing (`syntax::bench::bench_one_char_edit`, median of 30 edits per
run, six runs each in turns, load 3–18; median of the runs, ms): Markdown
2 MiB 69.1 → 7.3 (p95 of the runs' medians 100 → 8), 512 KiB 14.6 →
4.8; first analysis unchanged (about 1000 and 280 ms). In the language
crate (`chunked::tests::bench_markdown_chunks`, whole document with
trees against chunks, three runs, edit median ms): 128 KiB 3.0 → 3.8
(not chunked in the app: below 256 KiB), 256 KiB 6.0 → 3.9, 512 KiB
13.6 → 4.0, 2 MiB 65 → 5.3; first analysis equal. Pasting 1.1 MiB into
1 MiB (`bench_paste_half_markdown`, three runs, median): 657–870 →
536–583 ms. Settling after a pause (`bench_settle_cpu`): 0 ms at 2 MiB
on both (chunked results equal a fresh analysis, nothing to settle).

The chunk size: at 32 KiB an edit took about 16 ms and at 16 KiB
about 8–11 ms, slower than the whole document with trees at 256 KiB
(6 ms); 8 KiB is faster than it from 256 KiB up. A document keeps its
trees, as smaller Markdown does, when a chunk cannot be made: a stretch
longer than 32 KiB with no place a block may start (a long list or
table; found by a byte scan before any parsing, so it costs nothing),
a chunk that would still grow past 32 KiB (a fence left open while
typing), or a syntax error in a chunk (Tree-sitter's recovery can end a
heading's section well before the error; a missing line break at the
very end is not one). It goes back to chunks at its next analysis from
scratch (usually the worker settling after the pause). The repository's
own docs concatenated (390 KB) are analysed in chunks; with docs/STATUS.md
(an 87 KB list) they keep their trees.

Colours and folds equal a fresh analysis of the whole document:
- the release stress test runs every third Markdown seed in 48-byte
  chunks (every other one of those with a 160-byte limit, so it switches
  to trees and back) and checks every chunked result against the whole
  document (920 chunked results, all equal;
  `stress_incremental_equals_fresh`);
- 34 adversarial documents (setext headings, the seven HTML block kinds,
  link reference definitions, lazy and list continuation, indented and
  tab code, fences with headings inside or left open, tables,
  footnotes, YAML and TOML front matter, a thematic break first,
  `$$`, CRLF, emphasis over blank lines, indented headings after a list,
  no final line break), each and all together, at 1- to 512-byte
  targets (`adversarial_documents_in_tiny_chunks`);
- an edit fuzz builds documents from pieces of those and makes 1500
  random edits (pieces in and out, characters, the final line break
  removed), comparing each chunked result with the whole document
  (`edit_fuzz_in_tiny_chunks`; a one-off run of 75 000 edits: 73 356
  chunked results, all equal).

Heading sections, which reach over chunks, are folded from the heading
list: levels, whether a heading is indented (the section before it then
ends on its line), and where a section is seen to end inside its chunk
(`markdown_sections_from_headings_equal_the_section_nodes`).

Left for #575: a document that falls back to trees returns to chunks
only at its next analysis from scratch; long lists and tables are not
cut (a list's fold reaches over its items); front matter left open keeps
the whole document one chunk.

## Typing after an open `(` in 1 MiB of code (2026-12-06, #692)

Typing `(` and 20 more characters right before a function in the middle
of 1 MiB of code leaves the `(` open. In JavaScript inside one function
(`(function () { … })();`) Tree-sitter's error recovery then nests the
rest of the file in one chain about 14 000 levels deep (Rust: 7800).
Tree-sitter's own parse stays at 0.1–0.25 s a key (Rust 0.4–0.5 s);
what took seconds were two walks whose every step costs time with the
depth: `Tree::changed_ranges` between the old and the new tree (10–43 s
a key, measured with Tree-sitter alone) and `TreeCursor::depth`, called
for every node in the fold walk (3.8 s). The folds now keep their
ancestors' rows themselves, and a tree nested deeper than 1000 levels
along the path through the middle of each node (2 µs to find out in 1
MiB of ordinary code) is compared with the old one by `cover_changes`
instead of Tree-sitter (see `layers.rs`).

`text3-language` `bench_typing_after_open_paren` (release, Rust 1.100.0,
macOS 27.2, Apple M5, main 84d732dc against the branch, one run each;
21 keys, median / slowest / total):

| Case | main | branch |
|---|---|---|
| JavaScript inside one function | 264 ms / 30.0 s / 142.9 s | 169 ms / 238 ms / 3.3 s |
| JavaScript | 120 / 223 ms / 2.4 s | 96 / 144 ms / 1.7 s |
| TypeScript (inside one function) | 82 / 150 ms / 2.0 s | 47 / 110 ms / 1.4 s |
| C | 10 / 273 ms / 1.7 s | 7 / 202 ms / 1.4 s |
| Rust | 1870 / 2242 ms / 39.7 s | 423 / 468 ms / 8.9 s |
| Python | 307 / 356 ms / 5.4 s | 270 / 309 ms / 4.7 s |

What is left in JavaScript, Rust and Python is Tree-sitter's parse in the
error state, on the syntax worker; a newer key interrupts it, and the
`(` closed or a pause brings the colours back. A time limit for the
parse was not added: it would leave the colours as they were until the
pause anyway, and the tree could not be updated from a parse given up.

Not changed: the release stress test gives the same counts for every
grammar as main; the same random edits with every tree compared by
`cover_changes` (`stress_own_change_cover_equals_fresh`, 20 seeds of 300
edits in 29 grammars) give a full highlight's and, where the trees
equal, a fresh analysis's colours and folds; `long_edit_fuzz` (with #682
merged in locally) seeds 1–3 at 1000 rounds pass.

## Syntax errors in large Markdown (2026-12-06, part of #647)
Until now one syntax error in any chunk sent a whole large Markdown file
back to full syntax trees until its next analysis from scratch. Typing
common Markdown one character at a time (tables, inline code, emphasis,
links, HTML, fences, lists, quotes, setext headings, link references,
footnotes, math) makes errors in one place only: in a table's data row
while it is typed. The chunk now keeps an error that sits in a data row
of a table in the document or a heading's section. Every other error
still keeps the trees. That includes an error in the document or a
section (a broken table), in a table's header or delimiter row (the
table can then run on over blank lines and take in what follows), and
in a table inside a list item or quote (#678 review). Tree-sitter's
recovery from those depends on the text around them: it can take in the
rest of the document or pop finished sections, in 21 of 20 000 random
documents making the root an error node. A design that parsed the rest
of the document from such a chunk on with trees failed the edit fuzz on
section folds (branch `md-errors-tail-attempt`, follow-up #680).

`chunked::tests::bench_markdown_syntax_error`: 2 MiB of Markdown, text
typed one character at a time into the middle, each version analysed
from the one before. Heap held with the analysis (`/usr/bin/heap`),
release, Apple M5, main 27f8186 and the branch in turns, load 10–14:

| Typed | main | branch |
|---|---|---|
| a table (48 keys) | 83.1 ms median, 1007 ms max; heap 14.9 → 199.6 MiB | 6.3 ms median, 7.0 ms max; heap 14.9 → 16.9 MiB |
| a broken table (19 keys) | 253.4 ms median; heap → 163.7 MiB | 238.3 ms median; heap → 164.1 MiB (unchanged, trees) |

The edit fuzz now counts chunked results with syntax errors, and its
long version is reproducible: `TEXT3_FUZZ_SEED=<n> TEXT3_FUZZ_ROUNDS=3000
cargo test --release -p text3-language --lib long_edit_fuzz -- --ignored
--nocapture` (docs/TESTING.md). Seeds 1 to 10, 3000 rounds of 25 edits
each: 69 379–69 944 results in chunks per seed, 4 734–5 098 of them with
syntax errors, all equal to the whole document for nine seeds. Seed 8
stopped at a bug that was already on main (#682, fixed since): no syntax
error in the Markdown, but code injected into a fence parsed differently
in a chunk. Tree-sitter counts the text before a tree's first token (its
padding, bytes and lines from the start of the text) in what recovering
from a syntax error costs. So one injected line of C, `lazy`, became a
`type_identifier` after 21 lines of a document and an `identifier`
after 5 lines or in a chunk. An injected layer parsed from scratch is
now parsed as if it began the text (`incremental::parse`). Then its
tree is moved to its place with an edit that grows only that padding.
Its colours no longer depend on where it starts: not in a chunk, and
not after an edit before it changes its line.

The fuzz found two older bugs, both fixed:
- A heading section in a section inside a block quote was left out of
  the folds.
- Front matter opened by an indented ` ---` was not recognised, so a
  chunk could end inside it.

Front matter is now recognised exactly as tree-sitter-md's scanner does
it: up to three spaces, exactly `---` or `+++`, and a closer of exactly
three at column 0. The first chunk's parse still confirms it. A first
version of this change also took `----`, `-----`, `++++`, or a tab or
four spaces before `---`, which would have kept such files on full trees
(#678 review).

## Syntax errors in the document, large Markdown (2026-12-06, #680)
#678 kept a table row's syntax error in its chunk. A syntax error in the
document itself (a broken table, for example) still sent a large
Markdown file back to full syntax trees until its next analysis from
scratch. No chunk boundary near such an error can be shown to equal the
whole-document analysis: Tree-sitter's recovery takes in the rest of the
text, pops finished sections, or makes the root an error node. Keeping
trees only from the erroring chunk to the end of the text was tried
(branch `md-errors-tail-attempt`) and failed the fuzz on section folds.

What this change does instead, so the guarantee is the one untrusted
grammars already have (#577):
- **While typing:** an edit is analysed in chunks as usual and the
  result is flagged (`may_differ_from_fresh`, `Chunked::approximate`).
  Chunks end at any place a block may start, so an error that takes in
  the rest of the text does not make one chunk of it.
- **When typing pauses:** the worker settles flagged results. The
  analysis from scratch of such a document is that of the whole
  document (`Highlighter::whole`). Its trees are dropped as soon as its
  spans and folds are taken, and its chunks are cut where the whole
  tree has a block at the top level.

`chunked::tests::bench_markdown_syntax_error`: 2 MiB of Markdown, text
typed one character at a time into the middle, each version analysed
from the one before. Heap held with the analysis; release, Apple M5:

| Typed | main / #678 | this change |
|---|---|---|
| a broken table (15 keys) | 253 ms a key; heap → 164 MiB | 6.0–6.4 ms a key; heap 17.1 MiB |
| then settled from scratch | (trees kept) | 3.0 s (the chunk pass up to the error, then the whole parse); heap after 10.2 MiB |
| a table (48 keys) | 6.1–6.3 ms; 16.9 MiB | 6.0 ms; 16.9 MiB, not flagged |

The whole document's trees exist only while settling, then they are
freed (on Linux given back with `malloc_trim`, #577). Typing in a
document without such an error is unchanged.

Fuzz: `long_edit_fuzz`, seeds 1 to 12, 3000 rounds of 25 edits each:
75 000 results in chunks per seed (9 359–10 612 with syntax errors,
12 718–14 842 flagged). Every result is equal to the whole document's
analysis, or flagged with its settled analysis from scratch equal to it.
The release stress test passes (920 chunked Markdown results).

## A fenced block too large for a chunk (2026-12-06, #716)

A fenced block larger than a chunk (32 KiB) sent a large Markdown
document back to full trees: at every key the block grammar parsed the
fence again (150 ms at 1 MiB, little reuse inside a fence) and folded
its tree (22 ms), on top of the fence's language. Such a block is now a
chunk of its own: the block grammar parses that chunk without the
block's content, the content is parsed by its language as the whole
document's injection would, and both trees are kept; a key in the
content parses only the content again, a key elsewhere in that chunk
takes the content's tree and colours over.

`text3-language` `chunked::tests::bench_typing_in_large_fence` (60
characters typed in the middle of a 1 MiB fence, or before it, in
`# Title / text / fence / text`; release, Rust 1.100.0, macOS 27.2,
Apple M5, base = #704's branch 77f87441, one run each, load 8–12, so the
base's numbers are noisy; median per key / total / first analysis /
heap held with the analysis):

| Case | base (trees) | branch (fence chunk) |
|---|---|---|
| JavaScript, in the fence | 1683 ms / 126 s / 1534 ms / 118.8 MiB | 11.5 ms / 1.3 s / 196 ms / 52.5 MiB |
| JavaScript, before it | 72 ms / 4.8 s / 1005 ms / 118.7 MiB | 9.1 ms / 0.6 s / 170 ms / 52.4 MiB |
| Rust, in the fence | 1047 ms / 84 s / 3043 ms / 124.1 MiB | 69 ms / 11.5 s / 133 ms / 53.9 MiB |
| Rust, before it | 23 ms / 1.7 s / 415 ms / 124.1 MiB | 10.4 ms / 0.7 s / 188 ms / 53.8 MiB |

The typed line is not valid Rust at item level; what is left in the Rust
fence is Rust's own error recovery (#692 territory). Large Markdown
without such a fence is unchanged: `bench_markdown_syntax_error` (2 MiB,
two runs each in turns) holds 14.9 MiB of heap on both, peaks 16.9 /
17.1 / 17.4 MiB on both, typing medians within noise (7.1–10.6 against
7.8–9.0 ms for a table); `bench_markdown_chunks` likewise.

Equality with the whole document: the edit fuzz (`long_edit_fuzz`) now
limits blocks to 160 bytes in every other round and seeds a large fence
(Rust, Python, JavaScript with backtick lines inside); seeds 1–12 at
1000 rounds pass, each with about 4400–5000 results holding a fence
chunk. Two things it found are in the code: a fence inside front matter
whose closing line is in the content (now not taken), and the content's
first line edited at the very start of the content. The release stress
test passes as before (Markdown: 4549 checked, 994 in chunks).

## Typing in large embedded code (2026-12-06, #685)

Typing 60 characters (`let typed = compute(alpha, beta) + 42; // …`)
on a new line in the middle of 1 MiB of JavaScript embedded in another
language re-highlighted the whole embedded block at every key: the edit
lies inside one node of the outer grammar (HTML `raw_text`, Markdown
`code_fence_content`, PHP `text`), and the region was widened to that
node and its parent, and again to any highlighted node reaching past it
(a fenced block's `@text.literal`). Now an edit is widened to its nodes
only where a highlight pattern tests the text of a node touching it
(`#eq?`, `#match?`, `#any-of?`; the kinds are read from each grammar's
query when it is compiled), and a layer whose tree did not change in
structure is not widened by its highlighted nodes. Results stay those of
a full highlight of the same trees.

`text3-language` `bench_typing_in_injected` (release, Rust 1.100.0,
macOS 27.2, Apple M5, main abc454e3 against the branch, two runs each in
turns, load 2–4; median / slowest key in ms, bytes highlighted again per
key, median):

| Case | main | branch |
|---|---|---|
| HTML, 1 MiB `<script>` | 84.7–85.1 / 185, 1 048 674 B | 12.9–13.7 / 147–151, 107 B |
| Markdown, 1 MiB fence (trees, too large for a chunk) | 357.8–358.0 / 557, 1 048 666 B | 203.9–207.7 / 558–561, 117 B |
| PHP, 1 MiB `<script>` | 89.4–89.6 / 188, 1 048 691 B | 16.8–17.3 / 150–160, 107 B |
| the same JavaScript alone | 10.3–10.5 / 143 | 10.2–10.4 / 145–149 |

The slowest keys are those of the JavaScript itself (an open `(` makes the
rest of the file an error for one key, half of it highlighted again; in
the fence one key still highlights all of it, as every key did before).
The Markdown time left is Tree-sitter's block grammar parsing the edit
(150 ms: it reuses little of a 1 MiB fence, 234 000 nodes) and the folds
of that tree (22 ms), not highlighting. Typing into a comment inside one
1 MiB JavaScript function: 85 → 10 ms a key (comments are not tested by
text). Compiling all 30 grammar configurations on the grammar thread:
153.9 → 156.4–157.1 ms (+2 %, off the first frame).

Not changed: the release stress test gives the same counts for every
grammar (checked, trees unlike a fresh parse, known quirks), with a few
more partial results (JSON 507 → 514, YAML 1940 → 1978, XML 1160 → 1165,
INI 4277 → 4278); `long_edit_fuzz` (with #682 merged in locally) seeds
1–3 at 1000 rounds pass. Still slow and not in this change: typing into
one 1 MiB JavaScript function highlights all of it again after edits that
change the structure (the parent of the changed node is the function
body), and while a `(` is open Tree-sitter's own reparse takes 5–24 s a
key (the same on main).

## Windows CI: the one-paint tail of ui time (2026-12-06, #343)
On windows-latest runners with the faster WARP (Direct3D's software
adapter at 11-17 ms per frame; about 20 % of jobs) `ui_ms_p95` of the
scroll, Page Down and word-typing workloads is about one paint above its
p50; on the slower WARP runners (150-220 ms per frame) and on
windows-11-arm it is not. Data: the `workloads-windows-*` artifacts of
the 72 `ci.yml` pushes on main from 2026-12-04 08:00 to 2026-12-06 UTC
(143 jobs, 3 runs each, 100 stepped frames per run), with the UI
thread's CPU time per frame (`ui_cpu_ms`, #524). Job medians:

| Workload | Runner | ui_ms_p95 | ui_cpu_ms_p95 |
|---|---|---|---|
| scroll-50mb | faster WARP (13 jobs) | 10.5 | 2.4 |
| | slower WARP (58) | 2.2 | 2.1 |
| | windows-11-arm (72) | 1.9 | 1.9 |
| pagedown-10mb | faster WARP | 11.1 | 2.5 |
| | slower WARP | 2.3 | 2.2 |
| type-4mb-rs | faster WARP | 12.8 | 3.4 |
| | slower WARP | 3.1 | 2.9 |
| type-50mb | faster WARP | 27.9 | 21.0 |
| | slower WARP | 20.6 | 20.4 |

- **Not extra work.** The UI thread's CPU time in the same span is
  the same on both kinds of runner (2.4 against 2.1 ms); in a tail run
  `ui_ms_p95 − ui_cpu_ms_p95` is 8-9 ms, about one paint.
- **Not later frames.** In the tail runs `frame_ms_p95` is 0.9-3.5 ms
  above `frame_ms_p50` (medians), not 8-10 ms: the time moves from
  painting into `ui`, the frame does not reach the screen later.
- **Not the timer.** The extra time follows the job's paint time
  (8-21 ms), not the 15.6 ms timer tick (QA pass of 2026-12-04 in #343).
- **Cause:** WARP draws the previous frame on worker threads after
  `Present` returns; on these 4-vCPU runners it is fast enough to still
  be drawing while the next frame's `ui` runs, and the UI thread waits
  for a CPU (or for the renderer) meanwhile. A PC with a GPU does not
  draw on the CPU; a PC without one sees the same frame rate either way.
  Neither a product change nor a looser limit is called for.
- **Measurement fix:** the Windows budgets add `ui_cpu_ms_p95` limits,
  about 1.5x the highest job median on any Windows runner (type-50mb 37,
  type-4mb-rs 6, scroll-50mb 5, pagedown-10mb 5 ms), which catch more
  app work that the one-paint `ui_ms_p95` limits (70, 30, 30, 24, from
  #338, unchanged) would hide. All 143 jobs pass them, the highest at
  66 % of its limit.

## Damage-limited frames without a GPU (2026-12-07, #742, #743, #744, #741)
Ubuntu 24.04 ARM64 UTM VM (4 vCPU) on an Apple M5, Xvfb 1280×900 +
openbox, Mesa 25.2.8 llvmpipe (LLVM 20, no GPU), 1000 × 700 window,
release builds of main 2bef74e and of the branch, side by side.
Method as #733 (`scripts/bench/editors.py`, alternating editors per
round, 3 runs); CPU time per key from `/proc/<pid>/stat` while 40 keys
(30 Page Downs) are sent 150 ms apart with xdotool; frame times from an
experiment-only traced build (`T3X_TRACE`, not shipped). Host load 2–4
(other agents).

**Where the time went (main).** egui draws four frames per key: the
key press (with the character), the key release, and the frame egui
asks for after each frame with input. llvmpipe rasterised each one
whole: 4–5 ms warm, 7–10 ms for the first frame after the window has
been idle (the four llvmpipe threads and their vCPUs wake up), and the
typed key's first frame took 9.5 ms from the start of `ui` to the end
of the swap. Overdraw is low (all triangles together 1.34 × the window
area); the fragments are simply rasterised on the CPU. Turning egui's
dithering off, `LP_PERF` flags and fewer llvmpipe threads did not help
(1 thread: Page Down's first frame 30 ms instead of 14).

**What changed.** Each frame's triangles are hashed into 32 px tiles
(`text3_app::damage`); with the back buffer's age known, only changed
tiles are cleared and drawn (patched eframe, `vendor/README.md`). GLX
under Xvfb reports age 0 (unknown), EGL reports 1, so Linux asks for EGL
first. An off-screen copy of the frame (FBO, GLX) was tried instead and
rejected: 56 ms CPU per key against 25 with EGL, and an extra window-
sized buffer. The editor area is no longer filled (the window is cleared
with the canvas colour), and spelling underlines follow the key typed in
the same frame (they were drawn a character off for one frame, which in
the 10 MB log redrew 61 % of the window twice per key).

| Per key | main | branch |
|---|---|---|
| Typing, 2000 lines: Text³ CPU | 84 ms | 14 ms |
| Typing, 10 MB: Text³ CPU | 106 ms | 16 ms |
| Page Down, 10 MB: Text³ CPU | 109 ms | 30 ms |
| Xvfb CPU (typing / Page Down) | 3 / 3 ms | 8 / 6 ms |
| Typing: first frame, `ui` start to swap end (median) | 9.5 ms | 2.6 ms |
| Page Down: first frame (median) | 14 ms | 11.6 ms |
| Idle 9 s | 0 | 0 |

Xvfb works more because EGL's software path sends the whole frame with
`XPutImage` without shared memory; the sum still falls from 87 to 22 ms
per typed key. `TEXT3_RENDERER=wgpu` (lavapipe) on main: 98 ms per
typed key, 116 per Page Down, heavier than OpenGL either way.

Key to screen (`editors.py`, median / p95, 120 keys or 90 Page Downs):

| Workload | main | branch | Mousepad | Kate |
|---|---|---|---|---|
| Typing, 2000 lines | 19.3 / 27.5 | **11.7 / 18.0** | 8.2 / 13.2 | 9.4 / 14.6 |
| Typing, 10 MB | 22.4 / 29.2 | **13.6 / 19.6** | 7.8 / 13.1 | 8.0 / 12.5 |
| Page Down, 10 MB | 23.9 / 34.8 | 22.8 / 27.9 | 10.8 / 17.9 | 11.7 / 16.5 |
| Start, window (ms) / RSS | 127 / 145 MiB | 127 / 146 MiB | 152 / 119 MiB | 282 / 116 MiB |

A typed key now spends about 2.4 ms from the XTEST event to the start of
the frame, 3.4 ms in the frame and 4.4 ms from the end of the swap to the
benchmark's screen read (median of 35 keys, timestamps on one clock); the
GTK and Qt editors take 8–9 ms for all of it. Still behind (third in
typing among these four, Page Down unchanged): a Page Down redraws most
of the window, which llvmpipe rasterises in 6–7 ms after idle, and the
whole frame goes to the X server on every swap. Presenting only the
changed rectangles (`EGL_KHR_swap_buffers_with_damage`) would cut the
latter but needs a full present after an uncovered window (X11 without a
compositor), which eframe cannot tell from other redraws yet. On a
desktop with a GPU none of these costs exist (not measured here: no
Linux desktop with a GPU was available).

**Correctness.** Screenshots of main and the branch after the same
scripted steps (typing, Return/Backspace, selection, Page Down, find bar,
File menu, scrolling, a window covering and uncovering the editor, a
10 MB file paged and typed in) are identical pixel for pixel, except one
step where xdotool typed different text (characters outside the keymap).
EGL without a vendor library falls back to GLX and draws.

**After review (2026-12-07).** The hook is installed only for a software
rasteriser (`GL_RENDERER` llvmpipe/softpipe/swrast), not with
`TEXT3_GL_DAMAGE=0`; GLX stays first and only an X11 system without a DRM
render node is drawn through EGL (`TEXT3_GL_API=glx` keeps GLX). Making
the window again through EGL after GLX had found llvmpipe was tried
first: glutin's EGL then failed to start in the same process and fell
back to GLX, so damage tracking stayed off (age 0). Same VM, release
builds of main 968b406 and the branch:

| Per key, Text³ CPU (Xvfb) | main | branch | branch, `TEXT3_GL_DAMAGE=0` | branch, `TEXT3_GL_API=glx` |
|---|---|---|---|---|
| Typing, 2000 lines | 87 (3) ms | 12 (7) ms | 41 (3) ms | 43 (3) ms |
| Typing, 10 MB | 95 (2) ms | 16 (6) ms | | |
| Page Down, 10 MB | 96 (3) ms | 30 (5) ms | | |

Without damage tracking a typed key still costs about half of main's,
from the unfilled editor area and the underline fix. First frame
(traced build, median): typing 1.2 ms, typing in 10 MB 4.0 ms, Page Down
10.5 ms. Tile hashing per frame: median 0.06 ms (typing, 1000 × 700),
0.26–0.28 ms (10 MB file); at 3840 × 2100 0.17 ms typing and 0.46 ms
Page Down (max 1.1 ms), where a typed key costs 12 ms CPU against 365 ms
on main (Xvfb 31 against 7 ms: EGL sends the whole 4K frame).

| Key to screen (median / p95) | main | branch | Mousepad | Kate |
|---|---|---|---|---|
| Typing, 2000 lines | 17.2 / 24.4 | **10.8 / 16.2** | 7.2 / 13.2 | 7.3 / 11.9 |
| Typing, 10 MB | 19.8 / 25.5 | **10.6 / 16.1** | 7.3 / 12.5 | 7.1 / 12.0 |
| Page Down, 10 MB | 21.1 / 30.3 | 19.3 / 25.6 | 8.8 / 15.0 | 9.7 / 15.1 |
| Start, window / RSS | 109 ms / 143 MiB | 104 ms / 145 MiB | 127 ms / 119 MiB | 248 ms / 116 MiB |

CI now runs `scripts/ci/damage-screens.sh` in the Linux workloads job: 15
captures of a scripted session with and without damage tracking under
Xvfb/llvmpipe, compared pixel for pixel (identical on the first run).
Xvfb's EGL always reports buffer age 1, so CI exercises only that age:
older back buffers (age 2 and more) and the invalidation after texture
writes (in this frame, in another viewport's or an immediate viewport's)
are covered by the unit tests in `text3_app::damage` only. The render-node
rule also leaves out systems that draw in software but expose a DRM
device: VMs with a 2D-only virtual GPU (virtio-gpu without virgl,
VirtualBox or VMware with 3D off) and VNC/RDP servers keep GLX and whole
frames. (Changed for X servers without a driver extension on 2027-01-01, #874,
below.)

**What a key still costs (2026-12-24, #874).** Headless, whole shell,
1000 × 700 px, no VM and no timing comparison: what `text3_app::damage`
answers for each frame after a warm-up.

| Frame | Typed key (2000 lines and 10 MB) | Page Down (10 MB) |
|---|---|---|
| press | line rows and status bar, about 6 % of the window; all of it when the font atlas wraps a row | the text area, about 70 % |
| frame after press, release, frame after release | nothing (one 32 px tile once) | nothing |

Each frame still runs `ui`, tessellates about 5 500 triangles and hashes
them (0.3 ms on the Mac), and eframe still presents the whole buffer,
also when nothing was drawn: without shared memory that is one whole-window
`XPutImage` for each of the three unchanged frames. Skipping that present
is not safe as it is: with a buffer age of 1 the pixels are already on
screen, but an uncovered window on X11 without a compositor asks for
exactly such an unchanged frame, and would stay blank. It needs the Expose
event passed from winit to eframe, and a VM run to show what it saves.
Page Down's cost is the rasterising of the text area itself.
Ranks in the 2026-12-23 run (typing 28.5 ms, Mousepad 22.7, gedit 14.4)
are unchanged by this.

## A block too large for a chunk, large Markdown (2026-12-07, #647)
A Markdown block larger than a chunk (32 KiB) with no place inside where
a block starts at the top level (a long list, table, quote or HTML
block, or a fence left open while typing) made the whole document keep
its syntax trees, about 80 MiB of heap per MiB of Markdown. Such a block
is now a chunk of its own: analysed as a document of its own, with the
line after it as every chunk is, and its trees kept; the rest of the
document stays in chunks without trees. An edit in it updates it from its
trees. Fenced blocks have their own kind of chunk (#716).

`chunked::tests::bench_typing_in_large_block`: 1 MiB of headings and
paragraphs, a 256 KiB list or table, 1 MiB more; 17 characters typed in
the middle of the block, or before it, each version analysed from the
one before. Release, Apple M5, the #728 head (bd245f74) and this change
in turns, load 5–15:

| Case | #728: median / slowest / heap held | this change |
|---|---|---|
| list, in the block | 124.1 / 222.9 ms / 183.0 MiB | **10.7** / 18.2 ms / **29.6 MiB** |
| list, before it | 131.4 / 236.7 ms / 184.0 MiB | 5.1 / 10.7 ms / 29.6 MiB |
| table, in the block | 107.3 / 228.8 ms / 178.7 MiB | **4.8** / 9.3 ms / **22.6 MiB** |
| table, before it | 99.5 / 218.6 ms / 177.7 MiB | 4.8 / 6.1 ms / 22.6 MiB |

The first analysis takes the same time (0.90–1.0 s). `bench_markdown_syntax_error`
is unchanged (6.1–6.2 ms a key; broken table settled in 1.3 s, heap then
12.2 MiB). `long_edit_fuzz`, 16 seeds of 3000 rounds (7, 0x2545f4914f6cdd1d,
0xdeadbeef, 0xae9940244c0ed75c, 1–3 and 9 random): every one of the 75 000
results per seed is in chunks (before, about a fifth kept whole-document
trees), equal to the whole document's analysis or flagged and equal once
settled.

## Big injected blocks: the fence path and the cap (2026-12-07, #693)
What #693 left after #715 (a large text highlights at most 32 KiB each
way of an edit) and #728 (a fenced block larger than a chunk is a chunk
of its own): typing a line of code with brackets
(`  if (alpha(beta) > 2) { gamma[delta] = { k: 1 }; }`, 52 keys) in the
middle of 1 MiB of JavaScript, plain or fenced in Markdown. Release,
Apple M5, the second of two runs of each build shown (main's first runs
were up to twice as slow in total; the other builds' within 30 %; the
plain small-function row one run each, except this change's); median /
p90 / slowest key, total for the 52 keys:

| Case | main | #715 | #728 | #715 + #728 | + this change |
|---|---|---|---|---|---|
| JS, one 1 MiB function | 27 / 152 / 264 ms, 3.0 s | 25 / 87 / 191 ms, 2.0 s | 22 / 148 / 255 ms, 2.7 s | 22 / 83 / 188 ms, 1.9 s | 22 / 86 / 193 ms, 1.9 s |
| JS, 1 MiB of small functions | 11 / 120 / 4037 ms, 17.6 s | – | – | 12 / 99 / 126 ms, 1.7 s | 10 / 95 / 123 ms, 1.6 s |
| Markdown, 1 MiB fence of small functions | 313 / 482 / 8309 ms, 34.8 s | 192 / 262 / 299 ms, 10.4 s | 11 / 120 / 4032 ms, 17.5 s | 11 / 123 / 3959 ms, 17.4 s | **10 / 95 / 123 ms, 1.6 s** |
| Markdown, 1 MiB fence of one function | 210 / 465 / 609 ms, 15.6 s | 207 / 257 / 376 ms, 11.4 s | 21 / 149 / 254 ms, 2.7 s | 22 / 147 / 255 ms, 2.7 s | **20 / 81 / 187 ms, 1.8 s** |

The four slow keys (`k: 1 ` after `{ gamma[delta] = {`) are not the
parse: JavaScript's error recovery makes the rest of the text a change,
and highlighting those 450 KB took 4 s per key. #715's cap stops that in
plain JavaScript, but #728's fence path highlighted the content's changes
without it. Now it takes the same cap, and a capped fence counts as
possibly different from an analysis from scratch until settled. Test:
`a_large_fence_is_highlighted_only_around_the_edit` (fails without the
cap).

## Typing on macOS: the status bar a refresh behind (2026-12-07, #737)
`scripts/bench/editors.py --only type` showed Text³'s typing runs on the
LG 60 Hz display in two states (run medians 17.7 against 24.5 and 27.6 ms
in #733). The state is the harness's noise floor, not presenting: before
the keys, editors.py takes the largest change between the window's idle
frames as noise and counts a key only when a frame differs from the
window before the key by more than that plus half of it (`noise +
max(48, noise / 2)` bytes). In Text³'s window the system title
bar (and the edge just below it) changes by ±1 in each channel about once
a second while nothing is drawn (ScreenCaptureKit, 6,300 pixels at 2x,
no frame from Text³): noise 8,632 bytes, against 270–310 for TextEdit.
In a run whose noise window catches that flicker the threshold rises above
the change of one typed character, and a key counts only when a later
frame adds to it. That later frame was the status bar: egui lays panels
out before the central area, so the bar was drawn before the editor took
the key, and Ln/Col (and the request for new counts) followed with the
next frame, which D44 holds for a refresh. Traced (#492 patch plus a mark
per frame): key frame 2–4 ms after the key is posted, the held frame
presented about 21 ms after it, then the key-up (posted with the key, but taken
only after the held frame: the UI thread sleeps through D44's wait), then
two or three frames for the counts.

Change: the bar's row is taken before the editor and its segments drawn
after it (`status_slot` and `status_fill` in shell.rs), so a key's frame
shows the text and the new caret position together. Same work per frame.

What this does and does not speed up: the typed character was drawn as
early on main, in the key's own frame 2–4 ms after the key was posted,
and its time from key to screen is unchanged. The real gain is that the
status bar no longer lags the text by a refresh. The editors.py numbers
below move mostly because the harness now counts a key at its first
frame (the bar changes with the character, so that frame's change passes
the raised threshold), where before it often waited for the bar's frame;
main's run without the noise (14.4 ms) shows what main measures when the
threshold is not raised. So the branch against TextEdit (16.3 against
16.7 ms) is not a typing win, and these numbers do not go into the
comparison table until the harness leaves the title bar out of its
noise floor (#750) and the comparison is run again.

editors.py, release builds of main (2bef74e) and the branch in the same
rounds (`--candidate`), TextEdit as reference, 5 runs × 40 keys each,
Apple M5, LG HDR 4K at 60 Hz, owner idle ≥ 3 min before each batch:

| `type` (2000-line file) | median | p95 | keys ≥ 25 ms | run medians |
|---|---|---|---|---|
| main | 20.7 ms | 41.2 ms | 83 of 200 | 14.4 (noise 0), 21.5, 27.2, 26.5, 25.0 |
| branch | **16.3 ms** | 28.2 ms | 17 of 200 | 16.5, 16.4, 18.4, 15.8, 13.9 |
| TextEdit | 16.7 ms | 22.5 ms | 1 of 200 | 16.8, 18.4, 16.0, 15.2, 15.9 |

| `type-10mb` (10 runs each) | median | p95 | keys ≥ 25 ms | run medians |
|---|---|---|---|---|
| main | 17.7 ms | 25.5 ms | 26 of 400 | 16.0, 19.2, 17.6, 15.1, 13.5 (noise 0), 18.4, 18.8, 18.6, 19.0, 18.9 |
| branch | 18.0 ms | 28.1 ms | 51 of 400 | 17.6, 18.8, 19.1, 14.0, 17.7, 14.8 (noise 0), 18.5, 17.9, 18.9, 19.1 |
| TextEdit | 17.4 ms | 24.3 ms | 13 of 400 | 15.0–18.5 |
| VS Code (5 runs) | 16.4 ms | 29.9 ms | 37 of 192 (8 missed) | 15.1–18.1 |

The 10 MB file has no word count in the status bar (over 8 MiB, counted
on demand), so only the column moves into the key's frame; its typing is
unchanged within run-to-run spread (the branch had more keys a refresh
late, 0–9 per run (median 5.5) against 0–6 (median 2.5), with the same
run medians; no cause found, accepted for now and tracked to win back in
#752,
and the frame's own work is the same: headless `pagedown_frame_times`,
typing `ui` p50 0.625–0.634 ms on main and 0.627–0.636 ms on the branch,
three alternating runs). Headless `workloads.py` typing (`type-1mb`,
`type-10mb`, `type-4mb-rs`, `type-50mb`, alternating) moved by up to
±25 % between batches of the same build, with frame times in the two
display states (8 or 16.7 ms), so it does not resolve a difference this
small.

What is left: the word and character counts still come a refresh after
the key (worked out off the UI thread, #512); counting them in the key's
frame needs an incremental count (only the edited lines, #749). The
title-bar flicker is the system's; the harness would measure every
editor alike if its noise floor left the title bar out (#750). A key
that arrives while the UI thread sleeps through D44's hold waits for it
(up to a refresh); a wait that input can end would remove that (#751;
not measured here: editors.py waits for a still window before each
key). The type-10mb tail: #752.

## Word and character counts in the key's frame (2026-12-07, #749)
After #748 the status bar's Ln/Col came with the key, but its word and
character counts were worked out by the background thread for every key
(a full count: 0.84 ms for a 60 KB file, 14.9 ms for 1 MB on an Apple
M5) and shown in the frame after, which D44 holds for a refresh. Now a
document's counts are updated in the key's frame from the last counts:
its counts are the sum of its lines', so the lines the edits since the
counted revision changed (`Document::edits_since`; from the line holding
the first edited character to the line holding the last, in whichever of
the two texts they reach further, so a CR joined to or split from an LF
is in them) are subtracted as they were and added as they are. The
limit is 4 KiB of such lines before and after the edit each (so at most
8 KiB read); a larger change, typing in a longer line, encodings whose
size does not add up part by part (ISO-2022-JP) and texts with a
character the encoding lacks are counted in the background as before.
Checked against a full count by unit tests, a property test (any edits,
several between two counts, every line break, CRLF joined and split,
combining marks, emoji, CJK) and a real document driven through the
counter (column edit, undo, redo, grouped undo, more edits than the log
keeps, a large paste, CRLF).

Headless (`typing_with_counts_frame_times`, release, 200 keys per file
typed at the start of its first line, the window left to settle between
keys, a busy thread holding the clock the same for every key; #748
against this change, three alternating runs). `ui` of the key's frame,
p50, lowest of the three runs (in brackets the three runs; single runs
still land in a slower clock state now and then):

| File | #748 | #749 |
|---|---|---|
| 60 KB, 30-byte lines | 0.086 (0.086–0.214) ms | 0.106 (0.106–0.293) ms |
| 1 MB, 30-byte lines | 0.149 (0.149–0.330) ms | 0.152 (0.152–0.405) ms |
| 60 KB, 2 KB lines | 0.281 (0.281–0.296) ms | 0.342 (0.342–0.850) ms |
| 55 KB, 3.8 KB lines | 0.384 (0.384–0.911) ms | 0.509 (0.509–1.205) ms |
| 54 KB, 8 KB lines | 0.323 (0.323–0.785) ms | 0.323 (0.323–0.344) ms |
| full count per key in the background | 0.68–0.84 ms (60 KB), 14.9 ms (1 MB) | only for the 8 KB lines |

So the key's frame grows by the count update and the new label's layout,
which before came in the following frame: +0.02 ms with short lines and
up to +0.13 ms (+33 %) with lines just under the 4 KiB limit, the worst
case; with longer lines it counts in the background as #748 did. In
return the background recount per key (0.7–0.8 ms for 60 KB, 15 ms for
1 MB) is gone wherever the key's frame counts. An earlier version
counted up to 16 KiB and one more line each side: the review measured
+0.31 ms at 5 KB lines, hence the 4 KiB limit.

editors.py (`--only type`, #748 and this change as release bundles in the
same rounds, TextEdit as reference, 5 runs × 40 keys, Apple M5, LG HDR 4K
at 60 Hz, owner idle ≥ 3 min, alone on the Mac under the shared GUI
benchmark lock; measured before the review changes above, which leave
this file's 30-byte lines counted in the key's frame as before). Two
earlier attempts were discarded: one overlapped QA's #750 run (both typed
into windows at once), and one was stopped by its own watchdog when
QA's runner started during it.

| `type` | median | p95 | keys ≥ 25 ms | run medians |
|---|---|---|---|---|
| #748 | 16.3 ms | 22.4 ms | 8 of 200 | 15.9 (noise 0), 16.9, 16.4, 15.1, 15.0 |
| #749 | 15.7 ms | 20.3 ms | 1 of 200 | 15.3, 16.5, 16.1, 16.5, 14.4 |
| TextEdit | 16.5 ms | 20.3 ms | 0 of 200 | 16.8, 14.6, 16.5, 17.1, 13.0 |

As for #748, this is not faster typing: the character is drawn in the
key's frame either way. With the counts in that frame too, the frame
changes enough to pass the threshold the title-bar noise raises (#750),
so the harness's late keys fall from 8 to 1 of 200. Not for the
comparison table until #750 changes the method and the comparison is run
again.

## Typing in a 10 MB file: the line-ending scan in the key's frame (2026-12-07, #752)
#748 drew the status bar after the editor. On the 10 MB file of
`editors.py --only type-10mb` that left more keys a refresh late (26 → 51
of 400, p95 25.5 → 28.1 ms) with the frame's own work unchanged headless
when keys come every frame. The cause is the status bar's line-ending
style: it was found by scanning the whole text whenever the revision
changed (about 0.5 ms for 10 MB on an Apple M5 at full clock, more at a
low one). Before #748 the bar was drawn before the editor took the key,
so that scan ran in the frame after the key's; since #748 it runs in the
key's own frame, before it is presented.

Change: the editor keeps how many LF, CRLF and CR breaks the text has
(`LineEndingCounts`) with the text they were counted in, and after an
edit counts only the lines it changed again (`stats::changed_lines` from
`Document::edits_since`, as for the word count, #749), up to 64 KiB of
them; a larger change counts the whole text once, and the counts of a
file are taken while it is read. A property test checks the counts and the style against a
full scan after random edits with every kind of break.

Headless (`typing_with_counts_frame_times`, release, 200 keys typed at
the start of the first line, the window left to settle between keys, a
busy thread holding the clock; #749 against this change, three
alternating runs), `ui` of the key's frame, p50 (the three runs):

| File | #749 | #752 |
|---|---|---|
| 10 MB, 30-byte lines | 0.582, 1.653, 1.577 ms | 0.169, 0.555, 0.460 ms |
| 1 MB, 30-byte lines | 0.136, 0.418, 0.422 ms | 0.127, 0.308, 0.311 ms |
| 60 KB, 30-byte lines | 0.087, 0.283, 0.296 ms | 0.122, 0.278, 0.285 ms |

(The runs came in two clock states, the first fast and the other two
about three times slower, in both builds alike.) Files of long lines are
unchanged within run-to-run spread. In the 60 KB file the first run was
slower on #752 (0.087 → 0.122 ms); the other two were the same within
0.01 ms.

Counting the breaks of a whole text (`LineEndingCounts::of`, counting
'\n' 64 bytes at a time) takes 0.54–0.57 ms for 10 MB and 5.6 ms for 109 MB,
against 0.39–0.40 and 4.1–4.3 ms for the scan it replaces (#762 review, release,
Apple M5). The count is now taken while a file is read, so the first
edit after opening counts only its lines; a text not read from a file,
a change over 64 KiB and an edit older than the document's log count
the whole text once, about 1.4 times the old scan. Opening adds the
difference: about 1.4 ms per 100 MB.

editors.py (`--only type-10mb`, #749 and this change as release bundles
in the same rounds, TextEdit as reference, 5 runs × 40 keys, Apple M5,
LG HDR 4K at 60 Hz, owner idle ≥ 3 min, under the shared GUI lock; one
earlier attempt was stopped by its own watchdog when another agent's
waiting runner restarted and was discarded):

| `type-10mb` | median | p95 | keys ≥ 25 ms | run medians |
|---|---|---|---|---|
| #749 | 18.6 ms | 27.4 ms | 23 of 200 | 17.8, 18.7, 18.4, 17.2 (noise 0), 20.0 |
| #752 | 17.6 ms | 26.4 ms | 18 of 200 | 16.0, 19.0, 17.8, 18.4, 17.3 |
| TextEdit | 17.4 ms | 24.7 ms | 8 of 200 | 17.1, 17.8, 16.8, 18.0, 18.2 |

The key's frame is shorter, but on screen the difference is within the
spread of five runs (late keys per run 1–7 against 1–5). Main before
#748 had 26 of 400 (two batches). One batch only: GUI runs were paused
for QA's #750 table run; a second batch would tell more.
## Markdown preview after opening: fewer measuring frames (2026-12-07, #766)
After a Markdown file opens in Split, the preview measures the heights
of the blocks below the view for the scroll bar, 3 ms a frame, asking
for the next frame at once: at 2 MiB (55 529 blocks) 115–133 frames over
1.2–1.4 s, each drawn and presented with nothing new on screen but the
scroll bar. Frames without input that draw the same model as the frame
before now measure for 8 ms (`IDLE_MEASURE_BUDGET`); frames with input,
and the first frame of a new model, keep 3 ms.

`preview_open_times` (release, Apple M5, 3 alternating runs, each size
in a fresh harness), after the preview is shown, until the window asks
for no frame right away; frames paced as in the app (no input: one per
8.3 ms at most). CPU is the UI thread's (`ThreadCpuClock`): the bench
used to count frame pacing's sleep as frame time.

| Size | main: frames, CPU, idle after | #766 |
|---|---|---|
| 64 KiB | 5, 8–9 ms, 50–54 ms | 3–4, 1–5 ms, 29–37 ms |
| 256 KiB | 16–17, 43–50 ms, 169–183 ms | 6–7, 33–44 ms, 47–53 ms |
| 1 MiB | 58–63, 183–205 ms, 623–664 ms | 23–31, 176–234 ms, 190–263 ms |
| 2 MiB | 115–133, 369–445 ms, 1.23–1.39 s | 45–55, 362–450 ms, 0.38–0.47 s |

The measuring work is the same (about 7 µs a block); it takes about a
third of the frames and the window is idle about three times sooner.
Cost: those frames take up to 9 ms of the UI thread instead of 4 ms, so
a key pressed in the first half second after opening a large document
waits up to 8 ms; the frames while the parse is still running are
measured the same way (slowest 9.3–11 ms against 4.2–5.0 ms on main).
The preview is drawn by the same code (only when blocks out of view are
measured changes), and it is shown at the same time (88–92 ms after
opening 2 MiB on both).

The opening frame: 2.1–4.5 ms of CPU from the second document on in a
process, 7–13 ms for the first (one-off costs). The 13–15 ms in #766
were the bench's wall time, which included frame pacing's sleep of up to
8.3 ms (its frames carried no input). The one-off part is left.

## Markdown preview: parsing only what an edit touched (2026-12-13, #765)
After an edit the Markdown worker parsed the whole document again, so
the preview showed the edit 25–55 ms after the key at 1–2 MiB. Now it
parses again only the top-level blocks around the edit
(`text3_markdown::reparse`) and keeps the rest of the model, its block
hashes and the preview's known heights. A link reference definition,
front matter the edit may touch, or over 500 000 table cells still mean
a whole parse.

`preview_frame_times` (release, Apple M5, `TEXT3_PREVIEW_BENCH="1 MiB"`
and `"2 MiB"`), main = 3cd889b, one alternating main/branch run each
(load average 3.6–4.0), p50 (p95):

| Frame | 1 MiB main → branch | 2 MiB main → branch |
|---|---|---|
| Keystroke until the preview shows it | 24.67 (25.67) → 2.38 (2.64) ms | 51.52 (55.19) → 4.12 (4.81) ms |
| Frame that shows it | 1.41 (1.44) → 0.29 (0.33) ms | 2.82 (2.94) → 0.46 (0.75) ms |
| Typing a character | 0.69 (0.81) → 0.85 (1.05) ms | 1.08 (1.55) → 1.26 (1.72) ms |

Pointer, wheel, resize, jump and opening rows are unchanged within
noise. The typing row types a character every frame (about 1 ms apart):
on main a new model came in every 25–50 frames, now every few
frames, and each new model costs its frame about 0.2–0.3 ms (the
preview's block positions, about 55 000 blocks at 2 MiB). The slowest
typing frame at 2 MiB was 6.14 ms on main and 1.89 ms on the branch. A
first run of the branch was 1.49 / 2.91 ms in the typing row: the
background measuring loop looked at the clock for each known block,
which after an edit near the top was every block below it; it now
passes known blocks without that.

## Page Down against VS Code: why #311's target is not met (2026-12-22)
The last macOS editor comparison
(bench/results/2026-12-06-editors-macos.json, main 998952d, which already
had #338, #491 and #651) has Text³ at 19.3 / 27.6 ms median / p95 and VS
Code at 9.4 / 15.7 ms (13 of 90 keys without a visible response, left out
as for every editor; see the #750 note on an early small change).

Text³'s own frame is a small part of that. One run of
`pagedown_frame_times` on main 63103bc (Apple M5, release, load average
4.7 just after it, so no p95 is quoted): Page Down `ui` + tessellation
p50 0.43 ms, of which the discarded first pass is about 0.14 ms. In a
real window Text³'s own work was about 1.3 ms (traced build, 2026-12-01,
#311 comments). Removing all of it would not close a gap of about 10 ms.

The rest is event delivery and present to screen. Present variants were
tried on 2026-12-01 on the ProMotion display and none was adopted (#311
comments). D44 changed the path afterwards: since 2026-12-04 macOS holds
the frame after an input frame one display refresh (see "macOS key to
screen in the window", #492, above). The 2026-12-06 comparison includes
that change and ran on a 60 Hz display, so it is not directly comparable
with the 12-01 trace.

## Typing in a Git-tracked file with change marks (2026-12-24, #466)
Headless frame times (`tracked_file_typing_frame_times` in
crates/text3-app/src/shell/frame_bench.rs; `cargo test -p text3-app
--release --bin text3 tracked_file_typing_frame_times -- --ignored
--nocapture`), Apple M5, one run each: a 10 000-line `.txt` file in a Git
work tree written by the test (one line added against `HEAD`, so one mark
shows), 1000 × 700 pt at 2 px per point; 10 bursts of 20 characters, one
per frame, each followed by a 320 ms pause and 8 frames 2 ms apart.

| | marks on | marks off |
|---|---|---|
| Typing frame, `ui` p50 / p95 | 0.405 / 0.762 ms | 0.417 / 0.692 ms |
| 8 frames after each pause, p50 / p95 | 7.25 / 8.17 ms | 7.04 / 8.08 ms |
| Frame the new marks arrive in, p50 / p95 | 0.716 / 1.383 ms | — |
| Worker: rope to text and line diff (off the UI thread), p50 | 1.89 ms | — |

The frames after a pause cost the same with marks off: that is spell
checking of the `.txt` file in batches, not the marks. Marks arrive about
300 ms after the last key and never block typing. Untracked path, main
`2dbb8297` against the branch, `pagedown_frame_times` on the 10 MB file
(outside any repository, marks on: the worker starts and finds no work
tree), one run each: typing `ui` p50 0.207 → 0.212 ms, p95 0.236 → 0.239
ms; Page Down `ui` p50 0.351 → 0.350 ms. Start-up was not measured (no GUI
runs for this change): nothing is added to the first frame, the worker
starts from the second frame and only for a shown tab with a file
(test `crlf_checkout_marks_only_the_edited_line`).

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

## Extended editor workloads (#783)

`scripts/bench/editors.py` adds the following opt-in selections (also included
in its default full set). They use the existing alternating editor order,
fresh scratch profiles, window geometry and external observation method.
Measured on the Windows PC on 2026-12-28 and on macOS on 2026-12-31
(docs/PERFORMANCE.md); not yet on Linux.

- `open-long-line`: open exactly 5 MiB of valid, minified, single-line JSON.
  The `long-json-v1` generator writes our own ASCII payload; no downloaded
  fixture. Window and CPU-ready times and memory use the existing open method.
- `type-long-line-end`: Ctrl+End / Cmd+Down before 40 `m` keys.
  `scroll-long-line-end`: the same position before 30 Page Up keys. Both use
  the #750 content-area observation, median/p95 and missed-key accounting.
  Each editor keeps its default wrapping. An unwrapped single line may not
  scroll vertically; no visible response remains a missed key, never a zero
  latency. The end shortcut is sent but caret position is not semantically
  verified; the shared screen observer measures visible response only.
- `find-100mb`: generated log, caret at start, Ctrl/Cmd+F, 300 ms to show the
  find bar, Ctrl/Cmd+A to replace its query, type `timeout`, then Enter. Timing
  starts immediately before Find. `find_quiet_ms` ends when the existing
  one-second CPU-quiet rule is observed after query submission, bounded by
  180 s. This is an **activity proxy**, including query entry and the quiet
  observation; it does not prove that the find bar opened, a match was shown
  or counting finished. `find_first_match_ms` and `find_count_ms` are null with
  explicit unavailable reasons on every current backend: there is no shared
  semantic observer. Repaint timing is not substituted for either metric.
- `idle-60s`: open the 10 MiB log, wait for CPU-ready, prepare/focus the window,
  wait `--settle` (default 5 s), then take process CPU counters before and after
  60 s without input. `idle_elapsed_s` records the actual interval, including
  foreground-check and counter-read overhead. CPU seconds
  sum user and system time, across the same detected editor processes at both
  endpoints. Linux uses `/proc/PID/stat` and Windows GetProcessTimes; macOS
  uses the existing helper's proc_pid_rusage. PID/start identities catch
  process replacement. Failed reads, empty/changed process sets or decreasing
  counters yield unavailable, not zero. Short-lived children between samples
  are excluded; endpoint accounting is not whole-lifetime process accounting.
  All backends check foreground focus before input and during idle once per
  second; brief focus changes between checks may not be detected.
  macOS also records **interrupt wakeups** (`ri_interrupt_wkups`) over that
  interval. This is not all scheduler wakeups or a power measurement.
  Linux/Windows wakeups are explicitly unavailable: context switches and CPU
  time are never labelled wakeups.

Raw records, summaries and conditional report tables retain unavailable
reasons and failures. Only measured values get numeric cells; new rows do not
alter the historical scoreboard or its rankings. Old result files and
`report.py --check` remain valid. Before an authorized GUI run, inspect the
plan without starting editors or accessing a display:

```sh
python3 scripts/bench/editors.py --dry-run --only open-long-line type-long-line-end scroll-long-line-end find-100mb idle-60s
python3 -m unittest discover -s scripts/bench -p 'test_*.py'
```

## Owner's Windows PC, 0.2.7 (2026-12-28)
The same PC and method as "Owner's Windows PC, nightly 5e02d73" above; nightly
9dd473e (0.2.7). Memory is now read 5 s after the window instead of 1 s. All
rows: docs/PERFORMANCE.md; raw data
bench/results/2026-12-28-editors-windows-pc.json. Against 2026-12-04, Text³:

| Test | 5e02d73 (0.2.4) | 9dd473e (0.2.7) |
|---|---|---|
| Start, 2000 lines: window | 321 / 333 ms | 293 / 617 ms (the first run is the slow one) |
| Open 10 MB: ready | 368 ms | 287 ms |
| Open 100 MB: ready | 877 ms | 309 ms (1st of 5; Notepad++ 623 ms) |
| Typing, 2000 lines | 15.7 ms | 15.4 ms |
| Executable | 44.1 MiB | 31.0 MiB |

Limits of this run: Notepad++ failed "find" (another window took the keyboard),
and some long-line and 10 MB typing runs of the other editors failed; the page
counts them.

**Working set by module** (#327; `scripts/bench/windows-details.ps1`, one start
each, 10 s after it, MiB):

| | Total | Private, not image | DLLs and exe | Graphics driver DLL |
|---|---|---|---|---|
| OpenGL (default), empty window | 84.2 | 45.9 | 36.5 | 10.5 (atio6axx) |
| OpenGL, 2000-line file | 113.2 | 68.7 | 42.2 | 10.5 |
| Direct3D 12, empty window | 174.9 | 131.9 | 41.1 | 7.4 (amdxc64) |
| Direct3D 12, 2000-line file | 183.4 | 134.3 | 46.7 | 7.4 |

OpenGL stays the lighter renderer (D36). With the default renderer the small
file adds 29 MiB, 23 of them private, and with the file Windows' spell checker
(MsSpellCheckingFacility.dll) is loaded; whether it accounts for the 23 MiB is
not measured yet.

**Start-up split** (#663; same script, 12 starts through Start-Process, median
(lowest–highest), ms): process created after 8 (7–76); from there to `main()`
196 (184–202); `main()` to the first frame 170 (163–178). The time before
`main()` is the longest part. In the Windows 11 Arm VM, with Defender's
real-time protection on, the first runs of the same script showed 16–21 ms there.

**What the time before `main()` is** (`scripts/bench/windows-premain.ps1`, two
rounds of 10 runs on the same PC, medians of round 2, ms):

| Program (all but the last unsigned) | Size | Whole run | Creating the process (last run) |
|---|---|---|---|
| `text3 --version` | 31.0 MiB | 250.8 | 138.6 |
| the same, as Explorer starts it | 31.0 MiB | 251.7 | 141.1 |
| the same, copied outside Temp | 31.0 MiB | 249.3 | 138.2 |
| a .NET program that prints one letter | 0.0 MiB | 67.2 | 17.3 |
| that program with 31 MiB of random bytes added | 31.0 MiB | 225.5 | 178.0 |
| Windows' whoami.exe (signed) | 0.1 MiB | 39.0 | 10.6 |

Adding bytes that are never run costs a tiny program about 160 ms, on every
start, not only the first. So the time follows the size of the file, not what
Text³ does. The PC has third-party antivirus software registered as active and
Defender off; in the Windows 11 Arm VM with Defender on, creating the process
took 2–4 ms for the same sizes. The likely cause is therefore that the
antivirus reads the whole file at each start, at roughly 5 ms per MiB. Not
separated: which product does it, and whether a signed file would be spared.
Processor time inside `text3 --version` was about 50 ms.

## macOS: the wait after an input frame (#1183, 2026-12-31)
Apple M5, macOS 27.2.1, external 60 Hz display, release builds of main 2e83dbe0
and of the change, measured in turns.

The wait of D44 (up to a refresh, #751's version) never slept: AppKit was asked
to wait in a run-loop mode without a source, returned at once and called again.
Per Page Down in a 140,000-line log (40 keys, 50 / 300 ms between them;
`proc_pid_rusage`; graphics power is not in these numbers):

| | Processor time | Instructions | Energy of the process |
|---|---|---|---|
| main | 42 / 38 ms | 812 / 536 M | 119 / 58 mJ |
| change | 30 / 25 ms | 43 / 35 M | 8.4 / 5.6 mJ |

main varies: other rounds the same morning gave 21 to 115 mJ.

**Sleeping for the whole wait was slower to the screen.** Typing in a 2000-line
file (`editors.py --only type`, 80 to 120 keys a round). The delay has two
humps, about 14 and 24 ms, so the median jumps between rounds and the mean is
compared. main had a mean of 16.5 to 21.1 ms in 14 rounds; sleeping for the
whole wait 23.6 ms. With a busy process on another core the sleeping build took
18.2 ms, so the time is lost in macOS's power saving after the frame is
presented, not in Text³. A time-constraint policy for the main thread,
`NSActivityLatencyCritical` and the task's latency tier did not help (22.0 to
23.1 ms). Staying awake for the first 7 ms of every wait did: 17.1 ms (main
17.9 in the same round); 10 ms gave 16.2 ms for twice the energy, 2 ms 22.7.
Only the first wait after a key gave 20.6 and 21.0 ms (main 19.2 and 20.4).
These trial builds, but for the first and the last, also left out identical
frames (#650).

The change stays awake for the first 7 ms of each wait within 100 ms of a key,
click or scroll, in a light loop that looks into the event queue every
millisecond, and sleeps for the rest. Final build, three rounds of 80 keys,
with the display in its faster state: mean 12.3, 12.4 and 12.5 ms against
main's 12.0, 11.9 and 11.9, so typing is about 0.4 ms slower there. Input still
ends the wait: of 39 waits during fast typing 23 ended early, most of them
within 0.1 ms.

At 120 Hz the wait is 8.3 ms, so most of it is spent awake; not measured.

## Damage-limited frames with a GPU the display does not share (2027-01-01, #874)
Damage-limited frames ("Damage-limited frames without a GPU" above) were used
only without a DRM render node. On the owner's Linux server (Ubuntu 26.04
x86-64, AMD Opteron X3418 with a Radeon R6, 4 cores, 7 GB, Mesa 26.2.4) the node
exists, but Xvfb does not share it: Mesa draws in software, GLX gave no buffer
age and every frame was drawn whole. Text³ now asks the X server for a driver
extension (DRI3, DRI2, NV-GLX) when there is a node, and without one makes the
window through EGL. The server's own VNC desktop (TigerVNC 1.15) has DRI3, draws
on the GPU and keeps GLX.

One release build (12481f6e), the old behaviour forced with
`TEXT3_GL_API=glx`; `editors.py`, two alternating rounds under Xvfb 1280 × 900
with openbox, nothing else running. Key to screen, median / p95:

| | New rule | GLX, as before | Mousepad |
|---|---|---|---|
| Typing, 2000 lines (80 keys) | 39.6 / 51.3 ms | 49.3 / 56.6 ms | 27.7 / 34.5 ms |
| Typing, 10 MB (80 keys) | 45.3 / 55.1 ms | 54.1 / 65.7 ms | 27.8 / 34.6 ms |
| Page Down, 10 MB (60 keys) | 60.6 / 70.7 ms | 59.2 / 73.1 ms | 34.6 / 47.3 ms |

Page Down redraws the whole text area either way. `scripts/ci/damage-screens.sh`
on the same machine: 15 captures identical to whole frames. Memory 8 s after the
start was the same both ways (141 and 142 MiB RSS, one run each). Asking the X
server costs a start about 1 ms there (0.9 to 1.0 ms in seven of eight calls on
the VNC desktop, 9.9 ms in the first, cold one). Not tested:
xrdp, older VNC servers, and virtual machines with a 2D display device.

## Linux display on the graphics chip (2027-01-02, #1284)
The Linux table of docs/PERFORMANCE.md is measured under Xvfb, which does not
share the computer's graphics chip. This is the same server, build (CI's package
of 5684dd63) and method on a TigerVNC 1.15 display (1280 × 900, openbox) that
does (radeonsi on a Radeon R6). Nothing else was running, 1-minute load at most
2.5. "On the processor" is the same build with `TEXT3_RENDERER=cpu`, measured in
the same rounds; it is not what Text³ does by default on such a display.

| | Text³ | On the processor | Mousepad | Geany | Kate | gedit | GNOME Text Editor |
|---|---|---|---|---|---|---|---|
| Start-up, window | 268 ms | 138 ms | 573 ms | 570 ms | 894 ms | 765 ms | 708 ms |
| Memory, small file | 186 MiB | 102 MiB | 135 MiB | 104 MiB | 68.7 MiB | 171 MiB | 294 MiB |
| 10 MB, ready | 447 ms | 315 ms | 6.3 s | 825 ms | 1.7 s | 13.0 s | 34.0 s |
| Typing | 48.9 ms | 27.1 ms | 26.5 ms | 27.7 ms | 26.7 ms | 29.4 ms | 45.5 ms |
| Typing, 10 MB | 47.0 ms | 27.5 ms | 26.4 ms | 27.8 ms | 32.4 ms | 32.2 ms | 45.4 ms |
| Page Down, 10 MB | 55.8 ms | 33.8 ms | 46.0 ms | 33.7 ms | 42.1 ms | 52.6 ms | 58.7 ms |

Medians; 120 keys for typing and 90 for Page Down, all seen. Text³ as it is:
first in start-up and 10 MB, fifth of six in memory with a small file and in
Page Down, last in typing. Whether it should draw on the processor there too is
#1299.

Whole windows on the processor, before and after only the changed parts are
drawn (#1299), 2027-01-02: median frame of 80 steps in a 10 MB file, two runs
each in turn, Xtigervnc on the same computer, load below 2. Before is the build
5684dd63. After is this change built without link-time optimization, which can
only count against it.

| Window | Step | Before | After |
|---|---|---|---|
| 3840×2160 | Scroll | 38.0 and 41.2 ms | 18.9 and 18.9 ms |
| 3840×2160 | Page Down | 43.4 and 45.7 ms | 25.1 and 26.0 ms |
| 1280×900 | Scroll | 10.9 and 10.9 ms | 10.1 and 10.2 ms |
| 1280×900 | Page Down | 11.5 and 11.4 ms | 10.9 and 10.8 ms |

Drawing with OpenGL in software, which gets the same changed parts, stays as it
was: 54 and 53 ms for a scroll at 3840×2160, 20 ms at 1280×900. This is not a
monitor: what reaches a screen was not measured with this change.

A viewer has to be connected: without one TigerVNC hardly updates its picture,
and both editors that draw on the chip (Text³ and GNOME Text Editor) missed every
key. `scripts/bench/rfb_viewer.py <socket>` is such a viewer on the same computer,
connected for every editor alike; the server listens on a socket file only. The
run without it is in `bench/results/set-aside/`. A VNC display is not a desktop
with a screen: what reaches a monitor was not measured.

Raw data: `bench/results/linux-gpu/2027-01-02-editors-linux-server-gpu.json`
("Text³ candidate" is the processor drawing).

## Linux on a real 4K screen (2027-01-02, #1301, #1299)
The same server, build and `editors.py` workloads as above, on the computer's own
monitor: Xorg 21.1.22, 3840 × 2160 at 60 Hz, openbox, 96 dpi for every program,
windows of 1000 × 700 for the keys. One command started everything; keys are
synthetic and nobody touched the computer. 1-minute load at most 2.1. "On the
processor" is `TEXT3_RENDERER=cpu`, not what Text³ does by default here.

| | Text³ | On the processor | Mousepad | Geany | Kate | gedit | GNOME Text Editor |
|---|---|---|---|---|---|---|---|
| Start-up, window | 257 ms | 146 ms | 574 ms | 595 ms | 904 ms | 796 ms | 710 ms |
| Memory, small file | 186 MiB | 103 MiB | 136 MiB | 104 MiB | 79.1 MiB | 171 MiB | 294 MiB |
| 10 MB, ready | 413 ms | 329 ms | 6.5 s | 796 ms | 1.8 s | 13.0 s | 35.0 s |
| Typing | 48.3 ms | 35.7 ms | 35.4 ms | 36.0 ms | 36.0 ms | 41.8 ms | 54.5 ms |
| Typing, 10 MB | 42.0 ms | 35.8 ms | 35.9 ms | 37.1 ms | 39.5 ms | 47.2 ms | 49.9 ms |
| Page Down, 10 MB | 49.2 ms | 37.8 ms | 41.1 ms | 41.8 ms | 50.2 ms | 53.7 ms | 57.7 ms |

Medians; 120 keys for typing and 90 for Page Down, all seen. Text³ as it is:
first, fifth, first, fifth, fourth and third of six. The times end when the X
server has the new picture, not when the monitor shows it.

Text³ alone in a window of the whole screen, `TEXT3_BENCH=scroll` and `pagedown`,
300 steps of a screenful in a 10 MB file, three rounds in turn:

| | On the graphics chip | On the processor |
|---|---|---|
| Scroll, per frame, median | 16.7 ms | 41 ms |
| Page Down, per frame, median | 18.9 ms | 43 ms |
| Processor time, whole run | 4.2 and 6.1 s | 21 and 22 s |

So the processor was better in an ordinary window and clearly worse when a whole
4K window changed. #1313 then made the drawing of large windows faster.

Raw data: `bench/results/linux-gpu/2027-01-02-editors-linux-server-monitor.json`
and `2027-01-02-text3-full-4k-window*`.

### The same after #1313, and the new default (2027-01-02, #1299)
The same screen, method and command with the build of 8cb6b4f9, 1-minute load at
most 2.0. "On the graphics chip" is what that build did by default, "Text³" is
`TEXT3_RENDERER=cpu`, which this run made the default under X11 (D71).

| | Text³ | On the graphics chip | Mousepad | Geany | Kate | gedit | GNOME Text Editor |
|---|---|---|---|---|---|---|---|
| Start-up, window | 139 ms | 262 ms | 570 ms | 587 ms | 908 ms | 793 ms | 706 ms |
| Memory, small file | 103.9 MiB | 186.8 MiB | 136.0 MiB | 104.4 MiB | 79.2 MiB | 171.5 MiB | 294.3 MiB |
| 10 MB, ready | 313 ms | 422 ms | 6.6 s | 848 ms | 1.7 s | 13.2 s | 34.9 s |
| Typing | 35.8 ms | 46.3 ms | 35.9 ms | 37.0 ms | 36.4 ms | 39.9 ms | 51.3 ms |
| Typing, 10 MB | 36.0 ms | 50.2 ms | 36.1 ms | 37.0 ms | 45.3 ms | 47.0 ms | 50.1 ms |
| Page Down, 10 MB | 37.8 ms | 50.0 ms | 42.9 ms | 41.9 ms | 50.2 ms | 53.8 ms | 56.2 ms |

Medians; 120 keys for typing and 90 for Page Down, all seen. Text³ is first in
every row but memory, where Kate is. In typing it is level with Mousepad: 0.1 ms
is less than runs differ (in the run above Mousepad was 0.3 ms ahead).

Text³ alone in a window of the whole screen, three rounds in turn:

| | On the graphics chip | On the processor |
|---|---|---|
| Scroll, per frame, median | 16.7 ms | 21.4 ms |
| Page Down, per frame, median | 18.5 ms | 24.0 ms |
| Processor time, whole run | 4.3 and 6.0 s | 9.7 and 10.4 s |
| Peak memory | 144 MiB | 90 MiB |

This is the cost of the new default: with a whole 4K window changing, 42 to 47
frames a second instead of 54 to 60 on this slow processor, for twice the
processor time. `TEXT3_RENDERER=glow` brings the graphics chip back.

Nothing waits for the monitor when the processor draws, so animations now keep to
its refresh rate; a key or a click never waits. The new build without link-time
optimization on a TigerVNC display (59.96 Hz), 120 steps of a 10 MB file, two
runs; "free" is `TEXT3_FRAME_PACE=0`, which shows what a frame costs:

| Window | Step | Free | Kept to the rate |
|---|---|---|---|
| 1280×900 | Scroll | 9.8 and 9.7 ms | 16.9 ms |
| 1280×900 | Page Down | 10.3 and 10.3 ms | 16.9 ms |
| 2560×1440 | Scroll | 12.9 and 13.1 ms | 16.9 ms |
| 2560×1440 | Page Down | 15.3 and 15.5 ms | 16.9 ms |
| 3840×2160 | Scroll | 18.1 and 19.1 ms | 18.7 and 18.3 ms |
| 3840×2160 | Page Down | 25.1 and 24.9 ms | 25.4 and 25.5 ms |

The tables from the real screen are of a build without this. Keys with and
without it, `editors.py` under Xvfb (1280×900), 8cb6b4f9 on the processor against
the new build, medians: typing 27.0 and 26.7 ms, typing in 10 MB 26.7 and 26.6 ms,
Page Down 27.4 and 27.2 ms, start-up 131 and 135 ms (the new build has no
link-time optimization). So keys do not wait.

Not measured: Wayland (the default of Ubuntu's desktop, where Text³ still draws
with OpenGL), other graphics drivers, screens faster than 60 Hz, battery use.

Raw data: `bench/results/linux-gpu/2027-01-02-editors-linux-server-monitor-2.json`
("Text³ candidate" is the processor drawing) and
`2027-01-02-text3-full-4k-window-2*`; `2027-01-02-text3-frame-pace.txt` for the
frame rate and the keys.
