### Performance
- Binary size: the cost of each Tree-sitter grammar in the release binary is now measured (all grammars 26.4 of 42.5 MB; C# alone 7.3 MB), with the options for shrinking it written up as a proposal.
## Status
- #333 (investigation): ADR 0009 proposes moving the least-used grammars (Zig, R, PowerShell first, 2.2 MB) to the table lexer and, as a later spike, deflating the tables in the binary (26.56 → 2.50 MB, 6.2 ms to inflate C#'s). Measurement script scripts/measure-grammar-size.py. No production behaviour changed.
