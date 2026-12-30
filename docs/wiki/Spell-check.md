# Spell check

Text³ underlines misspelled words in prose. It uses the spell checker
of your operating system, so nothing is downloaded and nothing leaves
your computer.

## Turn it on or off

**View › Check Spelling** turns spell check on or off for the current
tab. It starts on for Markdown and plain text files (`.md`, `.markdown`,
`.mdown`, `.mkd`, `.txt`, `.text`) and for new untitled tabs, and off
for code and data files.

## Fix a word

Right-click an underlined word to see suggestions, or to choose:

- **Add to Dictionary**: the word is never marked again, in any file.
- **Ignore in This Document**: the word is not marked again in this
  tab.

**Edit › Go To › Next Spelling Error** and
**Edit › Go To › Previous Spelling Error** move to the next or
previous misspelled word (F7 and Shift+F7; Cmd+; and Cmd+Shift+; on
macOS) and read it out with its suggestions to screen readers.

Your added words are in `dictionary.txt` in your settings folder (see
[[Settings]]), one word per line. You can edit that file yourself.

## What is checked

Text³ skips words that are usually not mistakes: one-letter words,
words with digits, short words in capitals (acronyms such as `HTTP`),
words with capitals inside them (`camelCase`), and paths, web addresses
and e-mail addresses.

In Markdown, code blocks, inline code, front matter, HTML, and the
addresses of links and images are not checked.

## Language

Spell check uses your interface language and your system's languages, at
most three. A word is right when one of them knows it. To check in one
language only, choose it in **Settings › Editor › Spelling language**. The
list shows the languages your system can check.

## Spell checkers on each system

| System | Spell checker | To add a language |
|---|---|---|
| macOS | The macOS spell checker | Languages that macOS supports are available. |
| Windows | Windows' own spell checker | Add a language with spelling in Windows Settings › Time & language › Language & region. |
| Linux | Hunspell dictionaries installed on the system | Install a dictionary package, for example `hunspell-en-us` or `hunspell-de-de`. Text³ looks in `/usr/share/hunspell` and `/usr/share/myspell`. |

If no spell checker is available for the language, Text³ says so when
you turn spell check on.
