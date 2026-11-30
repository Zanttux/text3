### Performance
- Typing in a spell-checked document no longer waits for the system's spell checker before the typed character is drawn: the word being typed is checked once the caret leaves it (it was never underlined while typing anyway).

## Status
- Spell check while typing (2026-11-30): found by the new macOS editor comparison, where typing in a 2000-line .txt file (spell-checked) was slower than in a 10 MB .log file (not checked). `spell_view` skips the word at the caret while typing; test `the_word_being_typed_is_not_checked`.
