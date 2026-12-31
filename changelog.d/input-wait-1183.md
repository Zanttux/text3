### Fixed
- macOS: Text³ uses less processor time while you type and scroll; a short wait after each key kept the processor busy (#1183).

## Status
- #1183: `text3_platform::wait_for_input` (#751) asked AppKit to wait in a run-loop mode without a source, where it cannot sleep, and spun for up to a refresh after each input. It now looks into the event queue every millisecond and sleeps in between, after 7 ms awake once per input (sleeping at once cost 9 ms of key latency). Energy per key 45–115 → 3–4 mJ, key latency unchanged. Measurements: docs/BENCHMARKS.md.
