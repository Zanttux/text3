### Performance
- Large files open faster: the content check made while a file is read (it tells later whether another program changed the file) takes less than half the time. In a headless test on an Apple M5, a 100 MB file is open in 63 ms instead of 114 ms (part of #312).

## Status
- #312, third slice: FNV-1a, the longest part of the load, is computed in eight lanes on one thread with the same value (`text3-io/src/fnv.rs`), so fingerprints and recovery snapshots stay valid. Headless on Apple M5, medians of 64 runs per build: open 100 MB 113.5 → 62.7 ms, ready 140.7 → 90.2 ms; 10 MB open 21.1 → 14.1 ms; 1 MB 4.0 → 3.7 ms (docs/BENCHMARKS.md). No new crate, setting, thread or string. Not measured on Windows: #312 stays open until `scripts/bench/run-windows.ps1 -Only open-10mb,open-100mb` is run on the owner's PC.
