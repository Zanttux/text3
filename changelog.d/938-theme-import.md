### Added
- Settings › Appearance › Import theme… converts a TextMate `.tmTheme` or a
  VS Code colour theme `.json` once into a normal `.theme` file in the themes
  folder. It never overwrites a file, and says how many colours it wrote and
  how many settings were not used.

## Status
- #938 (slice 6 of #932): the importer is a hand-written mapping on the XML
  and JSON readers Text³ already has (no new crate); input is capped at
  1 MiB, 32 nesting levels, no DTD subset or entities. It runs only on the
  click, so start-up and typing are untouched (G2: no measured path). Strings
  in all 26 locales. Real-world theme files were not tried (only hand-written
  samples); no GUI run.
