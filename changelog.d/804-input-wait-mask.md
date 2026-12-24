### Fixed
- On a Mac, trackpad gestures (pinch, swipe, rotate, smart zoom) now end the short pacing wait between frames at once, like typing, clicking and scrolling already did.
## Status
- #804: `text3_platform::wait_for_input` event mask extended with Magnify, Swipe, Rotate, SmartMagnify and Gesture; the unused bool return dropped. IME composition arrives as key events, already covered. macOS-only test checks the mask (a pure event-type-to-input mapping shared with the shell was not worth a second source of truth).
