### Fixed
- Tabs now reach the next configured tab stop in the editor and comparison view, including wrapped and clipped text. Carets, selections, pointer positions, the minimap and printing use the same width (#1141).

## Status
- #1141: Configured tab-stop geometry is covered by headless core, view and print regressions. The G2 tab-indented frame target remains open in #1167; measured medians and method are in docs/performance/tab-width-1141.md. No UI strings or dependencies changed.
