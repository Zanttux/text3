### Performance
- CI: a syntax test about closing a tab during highlighting no longer fails now and then on a slow machine.

## Status
- Flaky test fixed (#640), test code only. `closing_a_tab_stops_its_fresh_analysis` raced the worker: on a slow runner the 256 KiB from-scratch analysis could finish between the test seeing it start and closing the tab, so a result for the closed tab came (Windows CI, syntax.rs:919). Its analysis of the edit now holds until it is cancelled (60 s limit), so only closing the tab can end it, and the test waits for that instead of timing; the 100 ms sleep before "not analysed again" is replaced by a later tab-2 request as a barrier and a count of how often the edit's analysis started (must be 1). Both product mutations fail it (closing does not cancel: "analysis ended"; closing keeps the request: "analysed again"). 504/504 passes in 8 parallel loops with 6 CPU burners (load average up to 37).
