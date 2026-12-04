### Performance
- CI: the Markdown preview's repaint test no longer fails now and then on a slow machine; it waits for the background parse to finish, plus one stricter check.

## Status
- Flaky test fixed (#506), test code only. `background_parse_leaves_no_repaint_loop` installs the shell's Markdown worker itself (after asserting none was started) with a wake that also counts, and waits for that wake (20 s limit) before checking for quiet frames: the worker sends its result before it wakes the UI, so a late wake landed after the quiet check and read as "repainting again" (2/200 on main under parallel load). It now also asserts the worker woke exactly once. Experiments not committed: with a delay injected between send and wake, the old test failed 5/5 at 20 and 50 ms and the new one passed at 0–800 ms.
