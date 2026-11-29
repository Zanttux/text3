### Editing
- Spell check for prose (macOS and Linux): misspelled words in Markdown,
  plain text and untitled tabs get a wavy underline; code and data files
  are not checked, nor code, links and front matter inside Markdown.
  Right-click a word for suggestions, Add to Dictionary or Ignore in This
  Document (for this session). View › Check Spelling turns it on or off
  per tab; Edit › Spelling › Next and Previous Spelling Error (F7 and
  Shift+F7; Cmd+; and Cmd+Shift+; on macOS) move through the mistakes and
  read them out with suggestions. Settings › Editor › Spelling language.
  macOS uses its own spell checker; Linux uses installed Hunspell
  dictionaries (for example the hunspell-en-us package). Nothing is
  downloaded or bundled. Windows follows later.

## Status
- Spell check slice 1 (roadmap Should): `text3_app::spell` (word rules,
  Markdown skip ranges, personal dictionary `<config>/dictionary.txt`,
  language matching, engines: NSSpellChecker through text3-platform shims,
  Hunspell dictionaries via `spellbook` 0.4 (MPL-2.0, Linux only) loaded
  on a background thread; tests incl. a Linux engine test that skips
  without a dictionary), `shell/spelling.rs` (engine only after start-up
  and only for a checked visible tab, visible lines ± 20 checked with a
  4 ms budget per frame and a word cache, caret word hidden while typing,
  suggestions computed only while a menu is open, Next/Previous with a
  300 ms scan limit), wavy underline in `view.rs` (thicker in high
  contrast), Settings › Editor › Spelling language. Edit › Spelling is a
  submenu because Edit is at its 20-item cap (G1 asked for flat Edit
  items). G1 designer review: approve with changes; done: engines, F7 /
  Cmd+; shortcuts, strings, threading, underline, G2 (no engine until
  shown); Windows COM engine and the warm-start measurement with a
  Markdown file open are not done.
