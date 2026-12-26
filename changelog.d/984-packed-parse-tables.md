### Performance
- The Text³ download is about 8.4 MB smaller: the C++, TypeScript, TSX, Ruby and PHP grammars' tables are stored compressed and unpacked the first time a file of that language is opened (0.5 to 1.6 ms). Other languages and plain text are not affected.

## Status
- #984 (step 2 of ADR 0009 option b): C++, TypeScript, TSX, Ruby and PHP parse tables packed; one list entry per grammar in `text3-language/build.rs`. macOS arm64 binary 35.77 → 27.42 MB, clean release build +1.8 s. Tables stay resident once loaded (2 to 3.5 MB per language used).
