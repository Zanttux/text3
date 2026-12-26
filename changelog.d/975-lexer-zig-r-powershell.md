### Changed
- Zig, R and PowerShell are highlighted by the small built-in lexer instead
  of Tree-sitter grammars, which makes Text³ smaller to download. Colours
  cover keywords, strings (Zig `\\` lines, R raw strings, PowerShell
  here-strings), comments and numbers; folding follows braces. These three
  languages no longer list symbols in Go to Anything (`@name`).

## Status
- #975: Zig, R and PowerShell moved to the table lexer (D60, ADR 0009); the
  three grammar crates and their queries are gone. Binary size measured
  before and after in the PR. No UI strings, no new crates.
