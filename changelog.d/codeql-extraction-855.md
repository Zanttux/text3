### Changed
- The PDF export test no longer compiles its macOS wait out on other
  systems, so CodeQL should be able to read the whole file.

## Status
- #855: the four Rust files CodeQL extracts with errors are listed with
  causes in docs/TESTING.md. `print_pdf.rs` (ours) is changed and needs the
  next CodeQL run to confirm; three vendored files (eframe, winit) stay, so
  the banner stays. No query or path is excluded.
