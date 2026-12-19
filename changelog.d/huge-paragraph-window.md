### Fixed
- Typing in a Markdown paragraph of 2 MiB (alone or inside a block quote) no longer parses all of it at every key: the inline text is parsed and coloured in a window around the cursor, and the rest is settled when typing pauses. A key went from about 1.1 s to about 0.36 s there; the rest is the block grammar. A paragraph that is one single huge line is still parsed whole (#760).

## Status
- Huge single paragraphs are parsed in a window around the edit; the block-grammar parse (about 0.17 s) is what is left of #760.
