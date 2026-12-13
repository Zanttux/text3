### Changed
- After a large Markdown file opens in Split, the preview finishes measuring its blocks for the scroll bar in fewer frames, so the window goes idle sooner.

## Status
- Markdown preview after opening (#766): frames without input that draw the same model as the frame before now measure blocks below the view for up to 8 ms (`IDLE_MEASURE_BUDGET`) instead of 3 ms; frames with input, and the frame that first draws a new model, keep 3 ms. After opening 2 MiB: 115–133 measuring frames over 1.2–1.4 s → 45–55 frames over 0.4–0.5 s, the same measuring CPU (`preview_open_times`, which now reports the UI thread's CPU time instead of wall time that counted frame pacing's sleep). A key pressed in that time waits up to 8 ms instead of 3 ms. The opening frame is 2–4 ms of CPU (7–13 ms for the first document in a process); the issue's 13–15 ms were wall time including pacing.
