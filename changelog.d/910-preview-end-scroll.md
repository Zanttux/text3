### Fixed
- A very slow trackpad scroll up from the end of the Markdown preview now moves it, also while a long document is still being laid out.
## Status
- #910: a scroll up from the preview's end of less than the 1 pt end tolerance is no longer taken back: the end is not re-pinned until the view is at the very end again. Test at 0.5 pt a frame at 1.0, 1.5 and 2.0 px per pt.
