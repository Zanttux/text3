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
  language switch loads nothing), and the macOS/Windows key-press guard no
  longer depends on `failed`, so a switch away from a failed language does
  not make the system checker in a typing frame. `spell_language` reuses
  `spell_languages` instead of copying the list. Tests: no dictionary
  reads no lines and keeps none after the first frame lists the languages
  (a test-only `system_langs` stands in for the system); a failed language
  reads no lines; the key-press guard after another language failed;
  switching from a failed language waits for a word. G2: removes per-frame
  work only; no start-up or open path changed.
