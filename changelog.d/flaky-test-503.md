### Changed
- CI: the spelling check's test no longer fails now and then on a busy machine; it waits until every line it checks is done. What it checks is unchanged.

## Status
- Flaky test fixed (#503), test code only. `misspellings_next_error_and_ignore` drives `spell_view` frame after frame (at most 10 000) until every line it covers is checked, since a frame's 4 ms engine time is wall-clock and can run out under load, leaving words for the next frame. With 5 ms injected before each engine check, the old test failed 10/10 and the new one passed 10/10.
