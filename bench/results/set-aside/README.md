# Runs set aside

Raw results of editor-comparison runs that were measured but not used for
docs/PERFORMANCE.md, kept so that nothing measured is hidden (#734).
`scripts/bench/report.py` reads only `bench/results/*.json`, not this
folder. The load rule is in docs/BENCHMARKS.md ("Editor comparison: when
a run counts"); it was written down during the 2026-12-06 run, as noted
below.

| File | What | Why set aside |
|---|---|---|
| 2026-12-06-editors-macos-start-1.json | macOS `start` workload, first attempt | Load 3.4 at its start, 20.0 at its end (other builds on the Mac). Set aside when it ended, before its numbers were read; repeated. Same ranks as the repeat. |
| 2026-12-07-macos-750-first/ (6 files, one per workload) | macOS, all workloads, first run with the content-area method of #756 (02:44–06:46 EET, commit 3d68a9b) | The method was found to count caret-blink and partial-redraw frames: TextEdit 6/118 (`type`) + 4/119 (`type-10mb`) and CotEditor 6/120 + 10/116 hits of 210–310 bytes 0.04–18 ms after the key; VS Code Page Down 79/83 hits of about 800 bytes. The limit rule of docs/BENCHMARKS.md (noise from the unmasked idle change of the content area) was written after reading this run; the whole set is run again with it. Its ranks are not published. The `start` and open workloads do not depend on the key method; they were run again with the rest so that one run is used. |
| 2026-12-31-macos-find-idle-1/ (2 files) | macOS `find-100mb` and `idle-60s`, first attempts | Load 105 when `find-100mb` ended, and so when `idle-60s` started. Repeated; their numbers had been read before. Same order of the editors as the repeats. |
| 2027-01-02-editors-linux-server-gpu-no-viewer.json | Linux server, five workloads on a TigerVNC display that uses the graphics chip | No viewer was connected, and the server then hardly updates its picture: both editors that draw on the chip (Text³ and GNOME Text Editor) missed all keys. Seen after reading it; the whole set was run again with a local viewer connected, the same for every editor (`../linux-gpu/`). Start and opening gave the same order for Text³ (first) in both. |
| 2026-12-06-editors-linux-vm-run1.json | Linux VM, all workloads, first run (19:26–20:05 EET) | The host's load reached 29 during `start` and 50 during the key workloads (`../parts/2026-12-06-linux-vm/host-load.log`; this run did not yet record each workload's times). Set aside after its start and open results had been read; the whole set was run again. |

The second Linux run is `../parts/2026-12-06-linux-vm/run2.json`: four of
its workloads are used; its `open-100mb` (host load up to 31) and `type`
(host load median 24, up to 34) were repeated alone
(`open-100mb-repeat.json`, `type-repeat.json` there).

Text³'s Linux ranks (start, memory with a small file, open 10 MB, open
100 MB, memory 100 MB, typing, typing 10 MB, Page Down 10 MB), set-aside
run 1 / run 2 as measured / used: 2/1/1, 5/5/5, 3/2/2, 1/1/1, 1/1/1,
6/6/7, 7/7/7, 6/7/7 of 8.
