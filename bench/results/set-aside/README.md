# Runs set aside

Raw results of editor-comparison runs that were measured but not used for
docs/PERFORMANCE.md, kept so that nothing measured is hidden (#734).
`scripts/bench/report.py` reads only `bench/results/*.json`, not this
folder. Each was set aside under a rule fixed before its results were
read: a workload counts only while the machine running it stayed below a
1-minute load average of 10 (macOS: the Mac at the end of the workload;
Linux VM: the Mac hosting the VM, sampled every 30 s during the workload).

| File | What | Why set aside |
|---|---|---|
| 2026-12-06-editors-macos-start-1.json | macOS `start` workload, first attempt | Load 3.4 at its start, 20.0 at its end (other builds on the Mac). Repeated; the same ranks. |
| 2026-12-06-editors-linux-vm-run1.json | Linux VM, all workloads, first run (19:26–20:05 EET) | The host's load reached 29 during `start` and 50 during the key workloads (sampled every 30 s; this run did not yet record each workload's times). Whole set run again. |
| 2026-12-06-editors-linux-vm-run2.json | Linux VM, all workloads, second run | Kept whole. Its `open-100mb` (host load up to 31) and `type` (host load median 24, up to 34) were repeated alone; its other four workloads are in 2026-12-06-editors-linux-vm.json. |

Text³'s ranks in the set-aside Linux runs, for comparison with the used
result (start, memory with a small file, open 10 MB, open 100 MB, memory
100 MB, typing, typing 10 MB, Page Down 10 MB): run 1: 2, 5, 3, 1, 1, 6,
7, 6 of 8; run 2: 1, 5, 2, 1, 1, 6, 7, 7 of 8.
