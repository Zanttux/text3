### Performance
- Spell check no longer reads the visible lines on every frame when no
  dictionary matches the document language, or when the dictionary could
  not be loaded.

## Status
- #332 no scan without a dictionary (2026-12-02): `spell_view` asks
  `spell_unavailable` before `spell_has_words`; once the language is known
  without asking the system (set in Settings, or the languages already
  listed), no matching dictionary or a failed engine for that language
  returns at once, so no line is read or cached. A failed engine for
  another language no longer skips the word check (an empty tab after a
  language switch loads nothing). `spell_language` borrows the language
  list instead of copying it. Tests: no dictionary reads no lines and
  keeps none; a failed language reads no lines; switching from a failed
  language waits for a word. G2: removes per-frame work only; no start-up
  or open path changed.
