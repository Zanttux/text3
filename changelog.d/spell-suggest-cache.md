### Fixed
- After changing the spelling language, right-clicking a misspelled word
  shows suggestions in the new language instead of the old one's.

## Status
- #560: `spell.suggest` (the right-click menu's suggestions for one word)
  is cleared with `spell.cache` and `spell.lines` when an engine loads for
  another language, in `set_spell_engine` and when Check Spelling is
  toggled. Test `suggestions_follow_a_language_change` (fails without the
  fix).
