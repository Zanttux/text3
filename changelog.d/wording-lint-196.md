### Wording
- Interface text follows one style (#196): curly quotes and apostrophes,
  "Compare with Tab…" next to "Compare with File…", no space before the
  percent sign, no repository path in Settings. CI checks the English
  strings for these rules and menu items for Title Case.

## Status
- UI wording lint (#196): en-US check in text3-i18n tests (straight
  quotes outside placeables, shortcut and path text, space before %) and
  a Title Case test over every menu label; en-US fixed. Parentheses in
  "LF (Unix/macOS)" kept (descriptive, approved in #188). Other locales'
  quotes are left to their own typography.
