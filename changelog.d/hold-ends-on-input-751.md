### Changed
- macOS: a key, click or scroll that comes while the window waits to draw the frame after an input is handled at once instead of up to one display refresh later.

## Status
- #751: D44's wait before the frame after an input frame (`shell/pacing.rs`) is no longer a plain sleep on the UI thread. `text3_platform::wait_for_input` waits in AppKit's event queue (`nextEventMatchingMask:untilDate:inMode:dequeue:NO`, in a run-loop mode of its own so no other run-loop work runs meanwhile) and ends as soon as a key, mouse button or scroll arrives; the event stays queued for winit. Without input the wait lasts as long as before (one refresh), so the frame-count and power benefit of D44 and the idle wake-ups are unchanged. Windows and other systems keep the plain sleep (MIN_FRAME pacing). Measurements in the PR.
