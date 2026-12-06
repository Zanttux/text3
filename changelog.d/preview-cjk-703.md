### Fixed
- Markdown preview and its print: Korean beside Japanese or Chinese text (and simplified Chinese in a Japanese interface) is drawn with a font that has it, in its own width, instead of as boxes or squeezed.

## Status
- CJK faces per script (#703): a CJK interface installs the other CJK languages' faces after its own (Japanese, Korean, Chinese; `shell::cjk_more`), so egui takes Hangul from the Korean face and simplified Chinese from the Chinese one. Markdown print adds a Korean or Chinese face beside the document's main one when it needs them, and draws each CJK run with the face egui took its characters from (`CjkFaces`, asked per face). Text after inline code was checked to stay on the line's baseline (on screen and on paper; `text_after_inline_code_keeps_the_baseline`): the drop seen in #702's first pages came from runs drawn in a face egui had not measured them with, fixed there.
