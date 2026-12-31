### Fixed
- The color under a color value stays below the text, so the digits are easier to read (#1180).

## Status
- #1180: found by looking at the running app on macOS. The strip reaches from the bottom of the row to the text's baseline, at least 3 points (4 in high contrast), with an outline of one pixel (1 point in high contrast). G1: reviewed, built as decided.
