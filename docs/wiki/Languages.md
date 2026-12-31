# Languages

This page covers two things: the language of Text³'s menus and windows,
and the programming and data languages Text³ highlights.

## Interface languages

Text³'s menus, windows and messages are available in 26 languages:

| Language | Status |
|---|---|
| English | The reference language |
| Finnish (Suomi) | Draft, waiting for review by a native speaker |
| Czech, Danish, German, Greek, Spanish, French, Hungarian, Indonesian, Italian, Japanese, Korean, Norwegian Bokmål, Dutch, Polish, Portuguese (Brazil), Portuguese (Portugal), Romanian, Russian, Swedish, Turkish, Ukrainian, Vietnamese, Chinese (Simplified), Chinese (Traditional) | Machine translations, waiting for review by native speakers |

Corrections are very welcome: see
[[Contributing and translating]].

Right-to-left languages, such as Arabic, Hebrew, Persian and Urdu, are
not available yet, because right-to-left text editing has not been
verified.

### Choose the interface language

Text³ follows your system's language. To choose another one, use
**Settings › General › Language** and restart Text³. If a message is
missing in your language, it is shown in English.

To start Text³ once in another language, set the environment variable
`TEXT3_LOCALE`, for example `TEXT3_LOCALE=de-DE text3` in a Linux or
macOS terminal. It takes precedence over the setting.

On macOS you can also use the system's own way of testing a language,
which Xcode uses too:
`open -n /Applications/Text³.app --args -AppleLanguages "(fi)"`. It
takes precedence over `TEXT3_LOCALE` and the setting for that run and
changes neither. Other Cocoa options of this form (`-AppleLocale fi_FI`,
`-NSDocumentRevisionsDebugMode YES`) are left to macOS. The language
applies when Text³ starts its window: `--help` and messages about an
unknown option use the usual order (`TEXT3_LOCALE`, the setting, the
system).

## Syntax highlighting

Text³ highlights these 40 languages:

Batch, C, C#, C++, CMake, CSS, Dart, Diff, Dockerfile, Elixir, Go, Groovy,
Haskell, HTML, INI, Java, JavaScript, JSON, Kotlin, Lua, Makefile,
Markdown, Objective-C, Perl, PHP, PowerShell, Python, R, Ruby, Rust,
Scala, Shell, SQL, Swift, TOML, TSX, TypeScript, XML, YAML and Zig.

Text³ chooses the language from the file name (for example `.py`,
`Makefile` or `Dockerfile`), or, when the name says nothing, from the
first line: a `#!` line such as `#!/usr/bin/env python3`, an XML
declaration or an HTML doctype. Files it does not recognise are plain
text. For a language Text³ does not know, you can write your own
language file: see [[Make your own language]]. Your languages are
chosen before the built-in ones.

Vue files (`.vue`) are highlighted as HTML, including the JavaScript or
TypeScript in `<script>` and the CSS in `<style>`. Vue's own syntax has no
special support: what is in `{{ }}` and in attributes such as `:class`
is not coloured as code, and a `<` in `{{ }}` can be read as a tag.
Styles in Sass or Less are read as CSS, so parts of them can lose their
colours, for example after an apostrophe in a `//` comment.

To choose another language for a tab, click the language in the status
bar. **Detect automatically** goes back to Text³'s own choice.

Languages inside other languages are highlighted too: JavaScript and
CSS in HTML, HTML in PHP, and code blocks in Markdown (by the language
named after the opening ` ``` `).

### What each language supports

- **Toggle Line Comment** (**Edit › Lines › Toggle Line Comment**) uses the
  language's line comment, such as `//`, `#`, `--`, `;` or `REM`. CSS,
  Diff, HTML, JSON, Markdown and XML have no line comments.
- **Folding** (**View › Folding**) follows the language's syntax tree
  where there is one, and the indentation otherwise.
- Symbols for **Edit › Go To › Go to Anything…** (`@name`) come from the syntax
  tree. Dart, Dockerfile, Elixir, Groovy, Haskell, Kotlin, Objective-C, Perl,
  PowerShell, R, Scala, SQL, Swift and Zig use a lighter highlighter that
  has no syntax tree, so they have no symbols and no languages inside
  them. Their folding follows braces.
