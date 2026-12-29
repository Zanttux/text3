### Fixed
- A large Markdown document without headings near a broken table (or another syntax error that reaches past its place) no longer uses one to two seconds of CPU after every typing pause: the colours are now checked from near the error, as in a document with headings.
- Typing in a very large code block of a Markdown document that also has a very long list or table after it could leave some colours wrong or missing after the pause.

## Status
- #577 (part): `Highlighter::tail` starts from a paragraph's chunk (outside block quotes) when no heading is before the error's chunk (no headings at all, or only a title in the first chunk), instead of giving up and analysing the whole document. `fence_update` now moves the large blocks after the edited fence (`bigs`), found by fuzzing the new path (`long_edit_fuzz`, `TEXT3_FUZZ_IN_PLACE=1`, seed 20261229, round 169): settling could start in the middle of a chunk and leave spans out. `errors_parsed_from_near_them_equal_the_whole_document` now runs every third round without headings. No UI strings, no new crates.
