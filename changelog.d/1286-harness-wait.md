## Status
- #1286: no slow spelling after Page Down. The headless frame harness counted the wait for the display's rate (`shell/pacing.rs`) as the frame's work on macOS and Windows; it no longer waits. The frame after Page Down then takes under a millisecond on the owner's Mac.
