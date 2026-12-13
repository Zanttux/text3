### Performance
- Markdown preview: typing in a large document costs less per frame again. The preview's block positions are moved by the edit instead of being made again for every block.

## Status
- Preview layout `tops` follow an edit (fixes #812): when a new model arrives from an incremental reparse (#811) and nothing else changed the layout, the tops around the edit are recomputed and the later ones shifted by the height difference, instead of an O(n) rebuild with a lookup per block. Any other change (width, size, measured heights, unsettled images) still rebuilds. A test compares the spliced tops with rebuilt ones over 800 random edits. `record` and a found height also shift the later tops instead of marking them for a rebuild, and the kept block after a new model is found from the edit, not by comparing all hashes.
