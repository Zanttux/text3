### Fixed
- The CI check for damage-limited frames makes sure the window is active before it types, and reruns a session whose setup failed, so a failed window activation no longer shows up as a pixel difference (#813).

## Status
- #813: scripts/ci/damage-screens.sh waits for the window manager, activates the window until it is the active one (setup failure exits 75, retried up to 3 times) and never retries or skips a pixel comparison.
