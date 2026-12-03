### Changed
- CI: the Markdown preview's repaint test no longer fails now and then on a slow machine; it waits for the background parse to finish before checking. What it checks is unchanged.

## Status
- Flaky test fixed (#506), test code only. `background_parse_leaves_no_repaint_loop` installs the shell's Markdown worker itself with a wake that also counts, and waits for that wake before checking for quiet frames: the worker sends its result before it wakes the UI, so a late wake (20–50 ms after the send on a loaded machine) landed after the quiet check and read as "repainting again". It now also asserts the worker woke exactly once. With a delay injected between send and wake, the old test failed 10/10 at 20 and 50 ms and the new one passed at 0–800 ms.
