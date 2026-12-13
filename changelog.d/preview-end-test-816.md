### Fixed
- Nothing user-visible: a preview test no longer fails now and then on a busy machine.

## Status
- Fixes #816: `view_at_the_end_stays_at_the_end_while_measuring` flaked on macOS CI. Cause: the test wheeled the preview with a huge delta and compared the last text while blocks were measured, but egui's wheel momentum keeps pushing the view to the end it finds in each frame for some frames, and with heights that have half a pixel in them (tops of 62000.5) where the pushed end falls against the carried one depends on how many blocks each frame measured, which was wall-clock time. The test now waits for the wheel to come to rest, measures a fixed count of blocks a frame (test hook `MEASURE_PER_FRAME`, not compiled in the product) for four counts, and keeps the exact "moved while measuring" check; the final end check allows the one pixel the half-pixel content height can leave. Without the wait, 5 blocks a frame fails every time (before: 8 of 500 runs failed under load).
