### Fixed
- The Markdown preview measures its blocks again only when its own window's fonts change, not when fonts are installed in another window (#816).

## Status
- #816: the font install count that keys preview block heights was process-wide, so a parallel test installing fonts in its own context made the preview measure everything again mid-test and moved the view at the end. It is now kept per egui context; a regression test installs fonts in another context while the preview measures. Written for Text³ from the issue, without external code.
