# Quality gates

## CodeQL Rust extraction diagnostics (#855)

Investigated 2026-12-23 with CodeQL 2.27.7, Rust query pack 0.1.48,
and the default setup's Linux `build-mode: none` analysis. Successful
analysis/upload and empty API `error`/`warning` fields do **not** mean
complete extraction. The configuration banner concerns partially extracted
files; security alerts and extractor diagnostics are separate results.

The [December 14 Rust job](https://github.com/Zanttux/text3/actions/runs/49361415020/job/151909260608)
reports three files with errors. The [December 21 Rust job](https://github.com/Zanttux/text3/actions/runs/50843654957/job/156922102020)
(commit `41a7c7ec62e455ff72f94745b7060b5c2d1db4de`) reports four after
vendoring winit. Locations below are from those jobs, not stable line
numbers for future revisions.

| File | Extractor diagnostic and disposition |
| --- | --- |
| `crates/text3-app/tests/print_pdf.rs:510:9` | Our code. Could not expand `$crate::panic::panic_2021` in an `assert!` under `#[cfg(target_os = "macos")]`, which the Linux extractor compiles out. The likely cause is the inactive code, so the test now uses `cfg!` inside the assertion (same behaviour on every platform). Not yet confirmed by a CodeQL run. |
| `vendor/eframe/src/epi.rs:638:9` | Reports that neither rendering backend is enabled. The extractor discovers the vendored manifest separately and reports no extra Cargo features. Text³'s application manifest enables `wgpu_no_default_features` and, on Linux/Windows, `glow`; this diagnostic concerns the extractor's feature context, not a missing backend in the application build. |
| `vendor/eframe/src/lib.rs:419:9` | Cannot expand `$crate::panic::panic_2021` in vendored code. This is a macro extraction limitation, not evidence that Text³ fails to compile. |
| `vendor/winit/build.rs:11:29, 15:22, 16:26, 20:29, 21:33` | Five `$crate::cfg_aliases` expansion failures: the expansion is an error node where an expression is expected. These are five diagnostics in **one** file, accounting for the increase from three files to four. |

The banner remains explained, **not cleared**: the three vendored files
still fail. Keep the default setup and security queries. An advanced setup
with `paths-ignore: [vendor]` might clear the banner once the print-test
diagnostic is gone, but it would stop scanning our patched dependencies, so
#855 does not do it. Do not remove assertions, disable queries or suppress
diagnostics to hide the banner.

[GitHub's Rust build documentation](https://docs.github.com/en/code-security/reference/code-scanning/codeql/build-options-for-compiled-languages)
describes macro/build-script processing through rust-analyzer without a full
application build. A successful Cargo check is therefore useful evidence of
valid code, but cannot prove complete CodeQL extraction. The exact upstream
implementation defect is not established by these diagnostics.

### Rechecking after an extractor update

Read the Rust job, rather than only its green conclusion:

```sh
gh run view 50843654957 --job 156922102020 --log > /tmp/text3-codeql-rust.log
rg 'WARN|extracted with errors' /tmp/text3-codeql-rust.log
```

Match distinct warned file paths to the reported file count; do not count
each macro warning as a separate file. Informational messages about an
unavailable semantic analyzer are separate from these four error-bearing
files. Compare against the same revision and record the CodeQL version.
After the print-test change, three files are expected. Revisit this section
if `print_pdf.rs` is still listed or the others disappear. Investigate any
new file or diagnostic; this is not an allow-list.

## Local and CI checks

Run locally and in CI:

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked

Unit: rope offsets, graphemes, undo/redo, transactions, encodings, newline preservation, parser and action errors. Property tests: random edits + undo restore original, coordinate round trips, unchanged file bytes. Integration: save/reopen, crash recovery, external conflict, disk full, permission denial, corrupt session, symlinks, concurrent instances. Fuzz parsers, decoding, recovery and transformations with bounded inputs. UI: keyboard, IME, screen reader, tabs, split, drag/drop, DPI, native dialogs. Security: malicious Markdown/XML/YAML, no outbound traffic in default use, dependency audit and license checks.

Disk-full drill: `crates/text3-app/tests/disk_full.rs` runs only when `TEXT3_FULL_DIR` names a directory on a small throwaway filesystem (it refuses to fill more than 512 MiB); otherwise it prints "skipped" and passes. It fills the filesystem itself, leaving 64 KiB free. CI runs it after the workspace tests on a 4 MiB tmpfs (Linux), a 2 MiB HFS+ disk image (macOS) and an 8 MiB NTFS VHD created with `diskpart` (Windows; runners are administrators). Locally on macOS:

    hdiutil create -size 2m -fs HFS+ -volname Text3Full -layout NONE full.dmg
    hdiutil attach -nobrowse -mountpoint ./full full.dmg
    TEXT3_FULL_DIR=$PWD/full cargo test -p text3-app --test disk_full --locked
    hdiutil detach ./full

On Linux: `sudo mount -t tmpfs -o size=4m tmpfs /mnt/text3-full` and `chown` it to yourself first.

Proposed performance budgets (not measurements): cold start p95 <= 500 ms, warm <= 250 ms, idle RSS <= 100 MiB, typing p95 <= 16 ms on documented reference machine; 100 MB file opens <= 2s where feasible; 10 GB read-only log mode bounded memory (P1). Record OS, CPU, RAM, disk, build, dataset, 20+ runs, cold/warm method, median/p95 and peak RSS. Do not claim targets met without evidence. Start-up and memory are measured with `scripts/measure-startup.py` (release build, scratch profile via TEXT3_CONFIG_DIR/TEXT3_RECOVERY_DIR, 20 runs per case; `--baseline <old binary>` alternates launches of two builds so both see the same machine load — use it for before/after, since absolute times move by tens of ms with background load). The app reports its own start-up marks when TEXT3_MEASURE_STARTUP=<file> is set (TEXT3_MEASURE_EXIT=1 exits after the first full frame; crates/text3-app/src/startprobe.rs); time before `main` comes from the launcher, peak RSS from `/usr/bin/time -l`, idle RSS from `ps` and (macOS) the footprint from `footprint`, read 30 s after the first frame on macOS (D45; the 5 s reading is kept beside it) and 5 s after it elsewhere (`--settle`); on macOS measure the D45 target on the bundled executable, `--binary "target/release/Text³.app/Contents/MacOS/text3"` (the bare binary decodes the Dock icon, about +2.7 MiB). "Cold-ish" on macOS = a fresh copy of the binary and an empty profile; the OS file cache cannot be dropped without root, so true cold start is not measured. Large-file workloads (open, log viewer index and filter, find, typing and scrolling latency, peak memory) are measured with `scripts/bench/workloads.py` (TEXT3_BENCH=<scenario> with TEXT3_BENCH_FILE and TEXT3_BENCH_OUT makes the release build run one scripted workload through its own UI code after the first frame and exit; crates/text3-app/src/benchprobe.rs); `--quick --check bench/budgets.json` is the CI version. Compare Notepad++ on same Windows hardware and tasks; no cross-platform apples-to-oranges comparisons.

### Large-file budgets in CI (#397)

`workloads.py --check` fails a job when a workload's median is over its limit in `bench/budgets.json`. Two rules keep that check about the code and not the runner, without raising a limit:

- **One uncounted warm-up launch.** The first launch of a freshly built binary in a job is a cold start: on GitHub's macOS runners (3-vCPU "Apple M1 (Virtual)") open-10mb run 1 was about 1 s slower in 148 of 236 jobs of 2026-12-01 to 2026-12-03, and runs 2 and 3 never were (Windows the same, #350). The warm-up (`--warmup`, default 1) launches open-10mb once (or the lightest chosen workload when open-10mb is not chosen); it is printed (`warm-up 1:`) and kept under `warmup` in the JSON, but not counted. A crashed warm-up fails the job. The cold first-launch cost itself is not a CI limit: `scripts/measure-startup.py` measures it (`empty-cold`, a fresh copy of the binary per run), and the CI warm-up times stay in the JSON artifacts.
- **Confirm a median near or over a limit.** The same macOS runners sometimes add one ~1 s stall to a single phase of a run (find bar, log index or filter, open): find_bar_ms in 5.3 % of runs, find_ms 3.7 %, log-200mb indexed_ms 2.4 %, at random run indexes (#397). With 3 runs the median fails when two of them stall. So a workload whose time median is above 85 % of a limit runs `--confirm` (default 4) more times, and the median of all 7 runs decides, either way (`confirm 1:` lines; `confirmed` in the JSON). Failing on stalls then takes four stalled runs out of seven, and a median of 3 just under a limit can still fail on 7. Only time medians are confirmed: peak memory, a limit on a p95 (`metric@p95`, more runs only raise it), a run that does not reach the editor (#311), a missing metric and a crashed run fail at once, and a workload failing for one of these is not measured again.

Detection of a real slowdown, simulated from the M1 runs since #393 (each metric's warm runs scaled so their median sits at k times the limit, 20,000 draws; scaling also scales the stalls): at k = 1.0 the new rule fails 42–56 % of jobs against 48–57 % with a plain median of 3 (find_ms 44.4 vs 49.4 %, find_bar_ms 47.4 vs 50.8 %, indexed_ms 43.5 vs 49.6 %, filter_ms 46.6 vs 50.4 %, open-10mb shown_ms 46.2 vs 50.4 %); at k = 1.1 it is at or above the median of 3 for every limited time metric (find_ms 69.2 vs 67.6 %, find_bar_ms 78.8 vs 71.8 %, indexed_ms 64.6 vs 63.8 %, filter_ms 76.7 vs 72.2 %, open-10mb shown_ms 74.2 vs 71.1 %, open-100mb 82.5 vs 75.9 %, typing and scrolling 62.4–85.2 vs 61.8–78.6 %); at 1.25 and 1.5 it is higher for all (86.7–99.0 % and 97.5–100 %).

Evidence (#397): the logs of all 255 macOS workloads jobs of 2026-12-01 to 2026-12-03 (236 on M1 runners, 19 on 5-vCPU "Apple M2 Pro (Virtual)" ones; every attempt read by job ID). 10 failed (3.9 %), all from stalls or the cold first launch, none from a code change. Re-sampling the recorded warm runs, the job failure rate is 3.1 % with the old rule (close to the recorded 3.9 %), 1.6 % with the warm-up alone and 0.02 % with warm-up and confirmation; when each job is re-sampled only from its own runs (as if a slow runner stayed slow, which over-states the old rate at 12.1 %), 7.1 %. Each of the 10 recorded failures replayed with 4 confirmation runs drawn from the recorded runs fails again in at most 2 % of draws. Cost: one launch per job (about 2 s), plus 4 launches of a workload in about 2.6 % of healthy jobs (15 % in the per-job model). Unit tests: `python3 -m unittest discover -s scripts/bench -p 'test_*.py'`.

UI-thread CPU time (#524, report only, no limit): the typing, scrolling and Page Down workloads also write `ui_cpu_ms_p50/p95/max`, the CPU time the UI thread used in the same span as `ui_ms` (input hook to the end of `ui`), and `ui_cpu_clock_mhz`, the rate of the clock it was read with. A `ui_ms` well above `ui_cpu_ms` was waiting or preempted, not working (#343). macOS and Linux read `clock_gettime(CLOCK_THREAD_CPUTIME_ID)` (nanoseconds, so 1000 MHz); Windows reads `QueryThreadCycleTime` and converts cycles with a rate measured on the UI thread just before the stepped frames (five 5 ms busy spins against `Instant`, the highest rate kept, since a preempted spin counts fewer cycles). On ARM64 that counter follows the core clock, so on a machine whose CPU frequency changes during the run the Windows values are approximate. `GetThreadTimes` would charge whole 15.6 ms clock ticks, too coarse per frame. The clock is set up only in a `TEXT3_BENCH` run, after the settle frames (crates/text3-platform/src/thread_cpu.rs).

Typing with the syntax tree built (#600, report only, no limit): `type-4mb-rs-highlighted` opens the same 4 MB generated .rs file as `type-4mb-rs` and types the same characters (100 in `--quick`, 200 in the full set), but only once the file's syntax highlighting has finished (`TEXT3_BENCH_HIGHLIGHTED=1`: the driver waits until the active tab shows the result of the latest highlighting request at its current revision, i.e. the syntax tree exists, as after a pause in typing). In `type-4mb-rs` each keystroke cancels the first full parse, so that workload measures a file without a tree. The variant writes `highlighted_ms` (from the open until typing can start: the settle frames, the word index and the finished highlighting, read one frame after the result landed, so an upper bound on the highlighting time) besides the usual typing times and peak memory. It has no entry in `bench/budgets.json`: `workloads.py --check` prints its medians as `info` lines and never fails on them (a run whose keys never reached the editor or whose word list never opened still fails, as for every workload), and no confirmation runs are made for it; a crashed or timed-out run still fails the job like any other. A limit for it is a separate decision (#600).

Key-to-screen on macOS (#492 trace method, limit found in #674): the traced build (`docs/performance/present-latency-492.patch`) takes "on screen" from `-[MTLDrawable presentedTime]`, and `scripts/bench/present_trace.py` joins inputs with it. After about 0.8–1 s without a frame from the window, macOS shows the next drawables (the first ~15–25 ms of frames) **without frame timing**: `presentedTime` is 0 although the drawable reached the screen (ScreenCaptureKit sees its pixels) and the presented handler is still called. So `presentedTime` 0 does not mean "not shown", and the first key after a pause has no `presentedTime`; walking on to the next timed drawable (the key-up frame) reads 80–100 ms. The tool gives each drawable a status: *timed*, *untimed* (presentedTime 0, handler within 100 ms and before the next present: shown, time = handler call), *notime* (handler only with a later frame: replaced, or released late) or *lost*, and reports timed and untimed inputs separately. The two are different clocks and must not be pooled: on an Apple M5 the handler of an untimed drawable runs about 3 ms before ScreenCaptureKit's `displayTime`, while `presentedTime` is about 12 ms (LG 60 Hz) or 9.5 ms (ProMotion) after it, so untimed values read about 12–15 ms low. There is no better in-process clock for those frames (CVDisplayLink only gives the vsync grid); for keys after a pause, measure with ScreenCaptureKit (`displayTime` of the first changed frame) and compare only with other ScreenCaptureKit numbers. In the #492 Text³ traces, keys 300 ms apart were all timed (0 untimed of 675), but the probe saw some untimed first frames at 100–700 ms gaps too, so read the `untimed` count of every run. Data: docs/BENCHMARKS.md, "presentedTime after idle". Unit tests: `scripts/bench/test_present_trace.py`.

Release gate: all P0 acceptance tests, no known data-loss/security blockers, signed artifacts where available, dependency inventory, manual smoke on supported OS, recovery drill, accessibility report, human approval. CI should run fmt/clippy/test on Windows/macOS/Linux; platform packaging smoke tests and reproducible build documentation. Never mark skipped tests as passed.

### Syntax stress tests and fuzzing (#577, #642, #647)

Run these in release mode; each case takes minutes.

- **Incremental highlighting equals a fresh analysis**, for every Tree-sitter grammar (Markdown also in tiny chunks):
  `cargo test --release -p text3-language --lib -- --ignored stress --nocapture`
- **Markdown in chunks equals the whole document**, under random edits. Each run is reproducible from a seed and a number of rounds (25 edits per round):
  `TEXT3_FUZZ_SEED=0x2545f4914f6cdd1d TEXT3_FUZZ_ROUNDS=3000 cargo test --release -p text3-language --lib long_edit_fuzz -- --ignored --nocapture`
  It prints how many results were in chunks, how many of those had syntax errors, how many were to be settled and how many of those were settled in parts (only the large blocks that may differ, or the text from near a syntax error on, #577), and how many kept full trees. With `TEXT3_FUZZ_FROM_SETTLED=1`, every other edit goes on from the result settled in parts, as the syntax worker does; with `TEXT3_FUZZ_IN_PLACE=1`, from the result after settling it in place freed its large blocks' trees and was cancelled or discarded (a settling a newer request interrupted). The default tests (`edit_fuzz_in_tiny_chunks`, `edit_fuzz_from_results_settled_in_parts`, `edit_fuzz_after_settling_cancelled_in_place`) run 60 rounds of one seed each. `errors_parsed_from_near_them_equal_the_whole_document` does the same in documents long enough that a syntax error is parsed only from near it on (#577), every third round without headings (or with a title only), with the same two variables (decimal seed). Cite a long run only together with its seed and number of rounds.

Give each worktree its own target directory (the default `target/`). A target shared across worktrees can run a stale test binary, because cargo decides what to rebuild by file times.

## Linux: hiding the window on an outside quit (#616, #656)

Automated: `wayland_window_is_unmapped` (text3-platform) maps a
toplevel, calls `hide_window` and checks that the compositor reports it
unmapped (weston: `wl_surface.leave`; mutter: a new initial
`xdg_surface.configure` after an empty commit). CI runs it on headless
weston and mutter in the "Wayland window export and hide" step
(`TEXT3_REQUIRE_WAYLAND=1`); `x11_window_is_unmapped` runs under Xvfb
(`TEXT3_REQUIRE_X11=1`). The app itself is tested under Xvfb:
`sigterm_keeps_unsaved_text_and_the_session` (text3-app) types text,
sends SIGTERM and starts again. None is a real desktop. By hand, once per
release on a real GNOME (Mutter) and a KDE Plasma (KWin) Wayland session:

1. Start Text³ from a terminal, type into an untitled tab and into a
   saved file without saving.
2. `kill -TERM <pid>`: the window disappears at once (no frozen frame),
   the process exits 0 within a few seconds.
3. Start again: both texts come back unsaved, the session is restored.
4. Repeat with logging out of the desktop instead of `kill`.
5. Steps 1–4 run with the default renderer (OpenGL, glow); repeat them
   with `TEXT3_RENDERER=wgpu` (Vulkan) and under XWayland
   (`env -u WAYLAND_DISPLAY text3`).

Record the desktop, its version, the GPU driver and the result in the
issue.

## Linux machine (#1215)

The owner's Ubuntu server, for tests and measurements on real hardware.
`scripts/bench/linux_machine.py` runs them; it never installs anything or
uses sudo. Ubuntu 22.04 or later, x86-64 or ARM64 (our packages need
glibc 2.35).

The owner prepares:
- SSH access with a key; no GitHub credentials, tokens or signing keys on
  the machine;
- the `sudo apt-get install` line that `check` prints (also kept in
  `target/linux-machine/apt.txt`), and `rustup` where that line cannot
  add it (before 24.04: https://rustup.rs);
- optional, for the comparison: Sublime Text and VS Code from their own
  `.deb` packages (not snaps);
- with a GPU, its driver and an Xorg session on the machine's console
  (`startx /usr/bin/openbox-session`, monitor or dummy plug connected;
  not Wayland), left running and unused. Without it only software drawing
  is measured.

From the Mac, on the commit to test (`user@machine` is the owner's):

```sh
git archive --format=tar.gz --add-virtual-file=.source-commit:$(git rev-parse --short HEAD) -o /tmp/src.tgz HEAD
scp /tmp/src.tgz user@machine:
ssh user@machine 'mkdir -p text3 && tar xzf src.tgz -C text3 && cd text3 &&
  python3 scripts/bench/linux_machine.py check'
# after the apt line: everything, in a tmux session that outlives SSH
ssh user@machine 'cd text3 && tmux new -d -s t3 "python3 scripts/bench/linux_machine.py all --release v0.2.7 2>&1 | tee -a run.log"'
ssh user@machine 'tail -n 20 text3/run.log'    # progress; or: ssh -t ... tmux attach -t t3
scp -r user@machine:text3/target/linux-machine/publish /tmp/linux-run
```

`all` runs these steps in order; each runs alone too, also after a failure:

| Step | What it does |
|---|---|
| `info` | processor, memory, disks, graphics and driver, kernel, Ubuntu, display, CPU governor, load; the busiest programs only in `processes.txt`, which is not published |
| `check` | missing packages, tools and editors, and the apt line |
| `test` | workspace tests, `check.sh --full`, script tests, `--features extension-code`, CI's Linux steps that need no root |
| `package` | the `.tar.xz` and `.deb`, size budget, both unpacked and started (open, type, save, quit) |
| `measure` | the editor comparison; main against `--release` (tag or `text3` binary); `extension-code` on against off |
| `summary` | what passed, failed or was skipped, and the `publish/` folder without host and user names |

A step that is running holds a lock, so tests and measurements never
overlap. `measure` waits for a 1-minute load below 5 before each workload
and sets one aside that ends at 10 or more (docs/BENCHMARKS.md); running
`measure` again does the missing and set-aside workloads only, for the same
commit, release and `--runs`. Nothing else heavy should run meanwhile.
Each drawing mode (`software`, `gpu`) has its own folder; to make a table
result, copy its `comparison/` folder to `bench/results/parts/<run>/` and
run `scripts/bench/compose.py` on its manifest. AppImage is not shipped,
and installing and removing the `.deb` need root: by hand.

## Virtual machines (#206)

Linux and Windows are tested on the Mac in UTM virtual machines, besides
the hosted CI runners. Everything lives outside the repository in
`~/VMs/text3/` on the maintainer's Mac: the images, the cloud-init seed
and a VM-only SSH key (`id_ed25519`, used for nothing else; never commit
it). No GitHub credentials go into a VM: the source is copied in with
`git archive`.

**Text3 Ubuntu 24.04** (aarch64, 4 cores, 8 GB, 40 GB disk)
- Disk: the official Ubuntu 24.04 ARM64 cloud image
  (cloud-images.ubuntu.com, SHA-256 checked), resized to 40 GB.
- Set up by cloud-init from `seed.iso` (NoCloud, volume `cidata`,
  attached as a fixed virtio drive: a USB drive is not found): user
  `text3` with the SSH key, Xvfb, Xfce, build tools, Rust.
- Network: UTM *emulated* (NAT) with host 127.0.0.1:2222 → guest 22.
  UTM's *shared* network gave the guest no DHCP lease on this Mac.
- Console: the VM's serial port (`ptty`; its device is in UTM's
  `serial ports` property).

```sh
K=~/VMs/text3/id_ed25519
git archive --format=tar.gz -o /tmp/src.tgz HEAD
scp -P 2222 -i $K /tmp/src.tgz text3@127.0.0.1:
ssh -p 2222 -i $K text3@127.0.0.1 'mkdir -p text3 && tar xzf src.tgz -C text3 &&
  cd text3 && cargo build --release --locked -p text3-app &&
  xvfb-run -a python3 scripts/bench/workloads.py --no-build \
    --binary target/release/text3 --json /tmp/w.json --check bench/budgets.json'
```

**Text3 Windows 11** (aarch64, 4 cores, 8 GB, 64 GB disk, TPM, UEFI)
- Installer: the official Windows 11 ARM64 ISO from microsoft.com (26H2,
  English, SHA-256 checked against Microsoft's list). The owner accepted
  the Windows license for this VM on 2026-11-28. Unactivated (Microsoft's
  generic Pro install key), local account `text3` without a password.
- Unattended: `~/VMs/text3/winseed.iso` holds `autounattend.xml`,
  `setup.ps1`, UTM's guest tools (network and display drivers) and the
  VM key. At first boot press a key for "boot from CD" (a missed prompt
  ends in the UEFI shell: restart the VM).
- Network: emulated (NAT), host 127.0.0.1:2223 → guest 22 (OpenSSH,
  PowerShell as the shell).
- Build: open-source toolchain only (no Visual Studio license): Rust
  `aarch64-pc-windows-gnullvm` host toolchain plus llvm-mingw (ucrt,
  aarch64) in `C:\llvm-mingw-*`; Python embeddable zip in `C:\python`.
- GUI runs need the desktop session, not SSH: run them as a scheduled
  task (`schtasks /create ... /ru text3 /it /rl highest`, then `/run`),
  writing results under `%USERPROFILE%`.
- Signing out (`shutdown /l`, #603) leaves the VM at the sign-in screen:
  the account signs in automatically only at boot. Restart it over SSH
  (`shutdown /r /t 0`) to get the desktop session back.
- Memory is slow in this VM (touching 400 MB takes about 280 ms), which
  dominates opening large files; compare Windows VM numbers with each
  other, not with the Mac.
- Renderers: since 2026-12-02 (#341, #353) the VM has OpenGL through
  Microsoft's OpenCL/OpenGL Compatibility Pack (GLOn12, Store package
  `Microsoft.D3DMappingLayers`, 1.2608.3.0), so Text³'s default glow
  renderer starts there. It is OpenGL mapped onto Direct3D 12, still on
  the WARP software adapter: the VM has no GPU driver either way. Before
  that the VM had only OpenGL 1.1, glow failed and Text³ restarted into
  wgpu on Direct3D 12 WARP (#268). `scripts/bench/workloads.py` sets
  `TEXT3_RENDERER=wgpu` on Windows unless it is set, so its VM results
  are wgpu/WARP before and after; `scripts/bench/editors.py` uses Text³'s
  default, which is glow since 2026-12-02. State the renderer with every
  VM result (workloads.py prints it as `renderer:`). The pack stays
  installed: it is the default path of a PC with an OpenGL driver, and
  `TEXT3_RENDERER=wgpu` gives the old path. To remove it:
  `Get-AppxPackage Microsoft.D3DMappingLayers | Remove-AppxPackage`.
  In the VM glow paints 11.7–13.0 ms slower per frame than wgpu and peaks
  higher in memory (docs/BENCHMARKS.md, 2026-12-03, #353).

### Microsoft Store package hand check (#407, 2026-12-03)

Before the first Store submission (#406), on the Windows 11 VM (26H2,
build 26300, arm64, 1024×768 at 100 %).

- Package: `text3-msix-arm64` from Package run 47044982417 on main
  (`dade5b8`, Release 0.2.4), `text3-0.2.4-windows-aarch64.msix`,
  SHA-256
  `e9e707427671972bc88250ac8e692146efd94806c0461547f31fa0a127e24167`,
  the same as its `.sha256` file and as computed in the VM. Placeholder identity
  (`Text3.LocalTest.Placeholder`, family `…_fzvj4eynfd0tp`).
- Signing: the CI package is unsigned, and the VM has no Windows SDK, so
  `signtool.exe` came from Microsoft's `Microsoft.Windows.SDK.BuildTools`
  10.0.28000.3231 NuGet package (SHA-512 checked against nuget.org,
  Authenticode valid). It is used under the Windows SDK licence, only in
  the VM and only for test signing; it is never shipped or committed. A
  copy of the package was signed with a throwaway certificate as
  `make-msix.py --test-sign` does; the private key was deleted and the
  `.cer` was trusted in Local Machine › Trusted People only for the test.
  Afterwards remove it (elevated PowerShell):
  `Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Subject -eq 'CN=Text3-Local-Test-Placeholder' | Remove-Item`
- `Add-AppxPackage` over SSH fails with 0x80070005 (access denied); run
  it, like the GUI steps, as a scheduled task in the desktop session.
  Screenshots were taken there with `Graphics.CopyFromScreen`. Delete
  the task when done: `schtasks /delete /tn <name> /f`.

| Check | Result |
|---|---|
| Install | Pass: installs under `WindowsApps`, Start menu entry "Text³" |
| Open with | Pass: Text³ is offered for .txt, .md, .json, .rs, .html, .csv, .log, .py (shell `SHAssocEnumHandlers`, name "Text³") |
| `text3 FILE` | Pass: the `text3.exe` alias in `%LOCALAPPDATA%\Microsoft\WindowsApps` opens the file; title "a.txt — Text³" |
| Show in Explorer | Pass: Explorer opens the folder with the file selected |
| Spell check | Pass: misspellings underlined, suggestions shown; Add to Dictionary writes `LocalState\settings\dictionary.txt`. The context menu is too narrow (#413, all builds) |
| Settings and recovery | Pass: `settings`, `recent`, `session`, `recovery`, `History` all under `Packages\<family>\LocalState`; nothing written to `%APPDATA%\text3` (an earlier build's file there kept its date) or redirected `LocalCache\Roaming`; hot exit kept an untitled tab and the next start restored it |
| No update check, no default-app offer | Pass: first start shows no setup dialog (the non-store build shows "Set Up Text³" with the update question on the same VM); no Check for Updates in Help or the command palette; no TCP or UDP sockets owned by the process (one `Get-NetTCPConnection`/`Get-NetUDPEndpoint` snapshot about 3 s after the first window appeared, idle with one file open; not monitored over a longer time) |
| Title bar colours | Pass: light title bar with the light theme, dark with the dark theme at start. Live switching was not checked: changing the registry and broadcasting `ImmersiveColorSet` did not switch the non-store build either, so the method, not the build, is in doubt |
| Uninstall | Pass: `Remove-AppxPackage` removes the package folder with LocalState, the alias, the Open with entries and the install folder |

Not checked: x64 package, a Store-signed package with the real Partner
Center identity, drag and drop onto the window, printing.

### Microsoft Store screenshots (#408)

`scripts/screenshots/shoot.py` drives macOS only; the Store images come
from the Windows 11 VM instead, with the same sample documents. Ten
scenes in the order of `store/msstore/<language>/captions.txt`,
1920×1080 PNG, display scaling 100 %, window maximised, nothing edited
afterwards: `01-editor` (light theme, a project folder in the sidebar,
minimap, change marks against a Git commit), `02-markdown` (split view
with a Mermaid flowchart), `03-folder` (Find in Folder), `04-csv`,
`05-compare` (`text3 --diff` of two drafts of the release notes),
`06-log` (log viewer filtered to the `auth` service, so every level
shows in its colour), `07-palette`, `08-find` (find and replace, regular
expression on), `09-split` (two Rust files, light theme) and
`10-contrast` (high-contrast theme).

1. Build: the `text3-msix-arm64` artifact of the Package run on main
   for the release (or the release asset); check its SHA-256 against the
   `.sha256` file on the Mac and again in the VM (`Get-FileHash`). Copy
   the `.msix` in as `pkg.zip` and `Expand-Archive` it: the screenshots
   use the store build's `text3.exe` from the package, started directly
   with a scratch config (`TEXT3_CONFIG_DIR`, `TEXT3_RECOVERY_DIR`), so
   no test certificate or install is needed.
2. Display: the VM starts at 1024×768. Set 1920×1080 in the desktop
   session (Settings › System › Display, or `ChangeDisplaySettings` from
   a scheduled task); `EnumDisplaySettings` lists it with UTM's VirtIO
   GPU driver. Check that scaling is 100 % (96 DPI).
3. Scenes, on the Mac:

   ```sh
   python3 scripts/screenshots/windows-scenes.py /tmp/shots 'C:\Users\text3\Documents\text3-shots'
   ```

   copy `/tmp/shots` to that folder (a tarball and `tar xzf` in the VM
   keeps the empty recovery folders) and `shoot-windows.ps1` next to it.
4. Shoot, as a scheduled task in the desktop session (keys and window
   capture do not work over SSH):

   ```powershell
   powershell -ExecutionPolicy Bypass -File shoot-windows.ps1 -Exe ...\app\text3.exe `
       -Root C:\Users\text3\Documents\text3-shots [-Scene 04-csv]
   ```

   Output: `<Root>\out\<scene>.png`. The script maximises the window with
   the taskbar on auto-hide (restored afterwards) and captures the window
   itself with `PrintWindow`, not the screen: the unactivated VM draws an
   "Activate Windows" notice over the screen, which a screen copy would
   include. `PrintWindow` sometimes returns a black image on this VM,
   mostly after the first capture in a process: the script runs each
   scene in a PowerShell process of its own, retries a blank capture and
   then the scene (up to four times), and never saves a black image. A
   scene that still fails is named at the end ("failed: …"); run it again
   with `-Scene`. Delete the task afterwards
   (`schtasks /delete /tn <name> /f`) and set the display back if wanted.
   If a run is cut off before the end, the taskbar may stay on auto-hide:
   turn it back in Settings › Personalization › Taskbar › Taskbar
   behaviors › "Automatically hide the taskbar".
   The split scene gives the second pane focus once (F6, Shift+F6): a
   restored split highlights only the focused pane until then.
5. Look at every image: right scene, 1920×1080, no personal data, no
   previous product name (D32), no dialogs or tool tips.

The en-US set is kept in `store/msstore/en-US/screenshots/` (like
`store/mas/en-US/`). First taken 2026-12-03 from v0.2.4
(`text3-0.2.4-windows-aarch64.msix`, Package run 47044982417, SHA-256
`e9e70742…24167`) on Windows 11 26H2 arm64 in UTM.
Retaken 2026-12-23 from v0.2.6 (`text3-0.2.6-windows-aarch64.msix`,
Package run 51404458128 on main e0cb3cdf, SHA-256 `44ff1100…cff1bd`, checked
on the Mac and in the VM): the window now has the T³ icon (#736). The
VM display follows the UTM window size (1920×909 at first), so set 1920×1080
again with `ChangeDisplaySettings` from a scheduled task. The script finds
the window by process id and title (`MainWindowHandle` named an auxiliary
window that `PrintWindow` captured black); `6-log` sometimes catches the
palette before the Open dialog: run it again with `-Scene 06-log`.
Retaken 2026-12-29 from v0.2.7, the Store package submitted on 2026-12-28
(`text3-0.2.7-windows-aarch64.msix`, SHA-256 `14fff8f0…d828ca`, checked on
the Mac and in the VM), now ten scenes (#1076).

**Trailer (#1076).** 56 s, 1920×1080, hard cuts, a 120 px caption band
under a 1920×960 window. The app's text is English in every language; the
band and the end card come from `store/msstore/<language>/trailer.txt`.

1. In the VM, as in step 4: `shoot-windows.ps1 … -Scene trailer`. It saves
   one image per state in `<Root>\out\trailer` with its time in
   `<scene>.txt`. It takes about 6 minutes.
2. Copy the `trailer.txt` files (one folder per language) and
   `assets/brand/text3-lockup.svg` as `lockup.png`, 900 px wide
   (`resvg -w 900`), to a folder in the VM and run there
   `trailer-captions.ps1 -Texts <folder> -Out <folder>`. It works over SSH.
3. On the Mac: `python3 scripts/screenshots/trailer.py out/trailer bands DIR`
   (needs `ffmpeg`). It writes `DIR/<language>.mp4`.
4. Look at the images and at one whole video. The videos are not kept in
   the repository; the thumbnail is `screenshots/02-markdown.png`.

### Extended editor-comparison harness (#783)

Headless validation (no editor launch or desktop input):

```sh
python3 scripts/bench/editors.py --dry-run --only open-long-line type-long-line-end scroll-long-line-end find-100mb idle-60s
python3 -m unittest discover -s scripts/bench -p 'test_*.py'
python3 scripts/bench/report.py --check
```

The tests generate our own single-line JSON, use synthetic process counters
and mocked input to check end positioning, find command/query order, CPU and
interrupt-wakeup deltas, process churn, missing counters, zero versus
unavailable, summary precision, method validation and conditional reports.
On macOS the existing Swift helper self-test compiles and compares synthetic
images only. None of these checks supplies benchmark measurements. Desktop
runs still require the owner's session authorization. Workload definitions,
find's explicitly unavailable semantic results and idle accounting limits:
[Extended editor workloads](BENCHMARKS.md#extended-editor-workloads-783).
