### Fixed
- After changing the spelling language, right-clicking a misspelled word
  shows suggestions in the new language instead of the old one's.

## Status
- #560: `Shell::spell_engine_changed` clears `spell.cache`, `spell.lines`
  and `spell.suggest` (the right-click menu's suggestions for one word)
  wherever the engine changes: an engine arriving from the background
  loader, the macOS/Windows engine made for a new language, and
  `set_spell_engine` (tests). Test `suggestions_follow_a_language_change`
  covers a direct change and a background arrival (fails without the
  fix).
