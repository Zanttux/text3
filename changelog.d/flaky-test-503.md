### Performance
- CI: the spelling check's tests no longer fail now and then on a busy machine; what they check is unchanged.

## Status
- Flaky spelling tests fixed (#503), test code only. `spell_view` reads its per-frame engine time from a test-only `SpellState::budget` (4 ms `BUDGET` when unset, as in the app); the tests' `shell()` helper sets it to a day, so `misspellings_next_error_and_ignore`, `only_lines_new_in_view_are_read_again` and `the_word_being_typed_is_not_checked` no longer depend on wall-clock time under load. A new test, `the_engine_time_runs_out_and_the_next_frames_go_on`, keeps a short budget with a 2 ms-per-word engine and checks that a frame stops early, asks for another frame, and the next frame finishes. Experiments not committed: with 5 ms injected before each engine check, the old tests failed (`misspellings_next_error_and_ignore` 10/10) and the new ones pass.
