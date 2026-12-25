### Fixed
- macOS: shortcuts on a punctuation key, such as Indent and Outdent (Cmd+] and Cmd+[), now also work where that character needs Option: Cmd+Option+8 and 9 on a Finnish keyboard, Cmd+Option+5 and 6 on a German one. A shortcut that really uses Cmd+Option on that key, such as Replace, is not taken.
## Status
- #916: not yet hand-checked on a Finnish or German layout; the key is read from the key event's own characters. US keys are unchanged.
