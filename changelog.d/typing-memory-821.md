### Changed
- Typing in a large Markdown document uses less memory: about 25 MiB less after typing in 2 MiB on macOS.

## Status
- Typing memory (#821, part): per keystroke in 2 MiB of Markdown, the syntax worker no longer builds a new list of the document's spans (spliced in place, `Highlighter::analyze_from`, 7 MiB a key), copies the text exactly once (`text3_core::rope_text`, was 7 MiB through doubling), makes the line index and chunk lists at their size at once, and the source view no longer copies its wrapped rows (3 MiB a key). Headless `outline_memory` (outline closed): RSS after typing 20 characters 107 → 79–83 MiB against 63–65 MiB after opening; per-key peak above live 13 → 6 MiB. What is left (~15 MiB, reached within 5 keys and flat after): freed allocations macOS keeps from the remaining per-key buffers (char spans for the window 3.6 MiB, text 2 MiB, folds); Tree-sitter's own allocations are not part of it (measured in a separate zone).
