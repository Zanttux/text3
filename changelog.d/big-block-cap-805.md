### Changed
- Large Markdown documents: typing in a long block inside a quote or list is highlighted only around the edit, as elsewhere in a large document, and a document that is one long loose numbered list opens about three times faster.

## Status
- Syntax follow-up to the #759 merge review (#805): a large block chunk's update is capped by the document's size, not the chunk's (`big_piece`), so a 32–256 KiB block that is not a column-0 fence keeps #767's cap. Places where a chunk cannot end are skipped with the block grammar's parse alone (`Probe`, `not_top`) once one is refused, instead of a full analysis per place; a 5 MB loose numbered list opened in 7.5 s, now 2.6 s (release, headless, A/B with main). New tests: `a_large_block_in_a_large_document_is_highlighted_only_around_the_edit`, `an_uncuttable_block_is_analysed_once`; new bench `bench_open_large_list`.
