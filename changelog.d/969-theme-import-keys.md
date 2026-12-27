### Added
- Import theme also takes the side bar, status bar, minimap, change mark,
  comparison and focus colours, and bold, italic and underlined tokens,
  from a VS Code or TextMate theme. A side bar or status bar colour that
  would make its text hard to read is left out, as is any other colour the
  import takes for panels.
## Status
- #969: the theme import writes the keys of #935 and the font styles of
  #936; keys the source does not have are not written.
