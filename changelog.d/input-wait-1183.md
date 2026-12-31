### Fixed
- macOS: Text³ uses less processor time while you type and scroll; a short wait after each key kept the processor busy (#1183).

## Status
- #1183: `text3_platform::wait_for_input` (#751) asked AppKit to wait in a run-loop mode without a source, where it cannot sleep, and spun for up to a refresh after each input. It now looks into the event queue every millisecond and sleeps in between, but stays awake for the first 7 ms of a wait within 100 ms of an input (sleeping at once cost about 5 ms of key latency). Energy per Page Down 58–119 → 6–8 mJ, typing about 0.4 ms slower to the screen. Measurements: docs/BENCHMARKS.md.
