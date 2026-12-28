## Status
- #1022: Developer ID and Mac App Store executables now compile in jobs
  without signing access. Separate jobs download those binaries, then sign,
  notarize or validate, and package them. Workflow regression tests guard
  the boundary; a nightly run after this change still needs verification.
