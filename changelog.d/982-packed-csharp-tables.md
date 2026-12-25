### Performance
- The Text³ download is about 6.7 MB smaller: the C# grammar's tables are stored compressed and unpacked the first time a C# file is opened (about 2.5 ms). Other languages and plain text are not affected.

## Status
- #982 (step 1 of ADR 0009 option b): C# parse tables packed in `text3-language` (build.rs finds the grammar through `cargo metadata`, harness built for the host, deflated with miniz_oxide). macOS arm64 binary 42.53 → 35.77 MB; first-use inflate 2.5 ms warm. Tables stay resident once loaded (up to about 7 MB after the first C# file, all tables are written; not released: tree-sitter trees point at the language). Next: C++, TypeScript/TSX, Ruby, PHP.
