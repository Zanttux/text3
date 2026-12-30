### Added
- Typing the `>` of an HTML or XML tag also puts in its closing tag after the caret: in HTML, XML, JavaScript (JSX), TSX and the HTML parts of PHP files. It follows Settings › Editor › **Close brackets and quotes automatically** (#1156).

## Status
- #1156: the tag is looked for up to 10,000 characters back and its pair up to 20,000 to each side, only when `>` is typed. More than 50 carets, and a macro being recorded, get no closing tag. In JSX a tag right after a word or `)` counts as a comparison. In TSX a name of one capital letter counts as a type, and a tag with a type argument (`<List<Item>`) is not closed. A script or PHP block that starts more than 20,000 characters earlier is not seen as code. Changing a tag's name does not change its pair. Vim's `.` repeats what was typed, without the closing tag, as with brackets.
