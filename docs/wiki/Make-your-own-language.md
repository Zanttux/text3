# Make your own language

Text³ highlights 40 languages out of the box (see [[Languages]]). For
any other language you can write a small text file that tells Text³
which words are keywords, how comments and strings look and which files
use the language. You can write it in any text editor, Text³ included.

A language file colours keywords, types, constants, function names,
strings, comments and numbers, and can fold blocks. It cannot run code
and has no regular expressions: it only lists words and marks.
Word completion also suggests the words of its `keywords`, `types`,
`constants` and `functions` lists, and their new words once the file is
read again. With `case_sensitive = false` they follow what you type:
in capitals after two or more capitals, in lower case after two or more
lower-case letters, and otherwise as the file spells them.

## Quick start

1. Click the language name at the right of the status bar, then
   **Open Languages Folder** at the bottom of the menu. Text³ creates
   the folder if it does not exist yet and opens it in your file
   manager.
2. In that folder, create a file whose name ends in `.language`, for
   example `pascal.language`.
3. Copy the [complete example](#complete-example) below into it.
4. Open the file in Text³ and save it. The status bar says that the
   language loaded, or what is wrong and on which line.
5. Open a file with one of the language's extensions, for example
   `hello.pas`. It is highlighted with your language. Your language
   is also in the status bar's language menu and in
   **Tools › Choose Syntax Language…**, in the same list as the
   built-in ones.

Each time you save the language file from Text³, open files that use
it are highlighted again. If you edit the file in another program,
open the status bar's language menu or **Choose Syntax Language…**:
Text³ reads the folder again when a file has changed.

## Where the languages folder is

The languages folder is `languages` inside your settings folder, next
to the `themes` folder:

| System | Languages folder |
|---|---|
| Windows | `%APPDATA%\text3\languages` |
| macOS | `~/Library/Application Support/text3/languages` |
| Linux | `~/.config/text3/languages` (or `$XDG_CONFIG_HOME/text3/languages`) |
| Portable copy | `data\settings\languages` next to the program |

Hover over **Open Languages Folder** to see the exact path on your
computer. If you set `TEXT3_CONFIG_DIR`, the folder is `languages`
inside that folder. **Open Languages Folder** is also in the command
palette.

## File format

- One setting per line: `key = value`. Spaces around `=` are optional.
- A line that starts with `#` is a comment. Comments must be on their
  own line: `#` after a value is part of the value, because `#` is
  also a common comment marker in languages.
- Lists are separated by spaces: `keywords = if then else`.
- Each key may appear once, except `block_comment` and `string`, which
  you repeat for each kind.
- `name` is required. Every other key is optional.
- The file must be UTF-8 text and at most 64 KB (65,536 bytes).
- Text³ reads up to 50 `.language` files from the folder, in file name
  byte order. Files after the 50th are listed as not read.

| Key | Value | Meaning |
|---|---|---|
| `name` | text | The name in the language menu and the status bar: 1 to 32 characters, and not the name of a built-in language or another of your languages (case does not matter). Required. |
| `extensions` | list | File extensions without the dot, for example `pas pp`, each up to 16 bytes. Up to 32. Case does not matter. |
| `filenames` | list | Exact file names, for example `Jenkinsfile`, each up to 64 bytes. Up to 16. Case does not matter. |
| `case_sensitive` | `true` or `false` | Whether `IF` and `if` are different words. Default `true`. |
| `line_comment` | list | Markers that start a comment running to the end of the line, for example `//` or `--`. Up to 4. **Toggle Line Comment** uses the first one. |
| `line_comment_at` | `anywhere`, `space` or `start` | Where a line comment may start. `space`: first on a line or after a space, so `abc#123` is no comment. `start`: only with nothing but spaces before it. Default `anywhere`. |
| `block_comment` | `open close` | A comment that can span lines, for example `/* */`. Repeat the line for a second kind (up to 2). |
| `nested_comments` | `true` or `false` | Whether block comments can contain block comments. Default `false`. Not allowed with a block comment whose opening and closing marks are the same, such as `%% %%`. |
| `string` | `open close [backslash or doubled] [multiline]` | A string, for example `" " backslash`. `backslash` means `\"` does not end the string; `doubled` means `''` does not end it (as in SQL or Pascal); without either, the string ends at the first closing mark. `multiline` lets it span lines; otherwise it ends at the end of the line. Repeat the line for each kind (up to 4). |
| `keywords` | list | Words in the keyword colour. |
| `types` | list | Words in the type colour. |
| `constants` | list | Words in the number colour, such as `true` or `nil`. |
| `functions` | list | Words in the function colour, such as built-in functions. |
| `folds` | `braces`, `parens` or `none` | Fold blocks between `{ }` or `( )`. Default `none`. |
| `fold_open` | list | Words that open a foldable block, for example `begin`. Up to 16. Use it together with `fold_close`; it replaces `folds`. |
| `fold_close` | word | The one word that closes such a block, for example `end`. Fold words are coloured as keywords. |
| `word_chars` | list | Extra characters that may appear inside words, for example `- ? !` for Lisp-like names such as `null?`. Up to 8. |

Comment and string marks are 1 to 8 bytes without spaces (an ASCII
character is one byte; `ä` is two). A word in a list is 1 to 64 bytes:
letters, digits and `_` (plus the `word_chars`), and it does not start
with a digit. Letters outside
English, such as `ä` or `ж`, count as letters. Numbers (`42`, `0x1F`,
`2.5e-3`) are always coloured; there is nothing to set.

Colours come from your theme: see [[Make your own theme]] for the
`keyword`, `type`, `number`, `function`, `string` and `comment`
colours.

## Which language a file gets

Text³ chooses a file's language in this order:

1. A `filenames` entry in one of your language files.
2. An `extensions` entry in one of your language files.
3. The built-in languages' file names and extensions.
4. The first line of the file, such as `#!/usr/bin/env python3`.

So your files win over the built-in ones. For example, if you write a
MATLAB language with `extensions = m`, `.m` files are MATLAB instead of
Objective-C. Objective-C is still in the language menu, one click away.

If two of your files claim the same extension or file name, the file
whose name comes first in byte order wins (`B.language` before
`a.language`, since capital letters come first).

A language you choose by hand in the status bar or with
**Choose Syntax Language…** stays chosen for that tab. If you delete or rename that language, the tab goes back to
choosing automatically.

## Complete example

This language sets most keys. A test loads it with the same code Text³
uses, so it always works.

```ini
# Pascal: an example Text³ language.
# Save it as pascal.language in the languages folder.
name = Pascal
extensions = pas pp dpr lpr
filenames =
case_sensitive = false
line_comment = //
block_comment = { }
block_comment = (* *)
string = ' ' doubled
keywords = begin end if then else while do for to downto repeat until procedure function var const type program uses
types = integer real boolean char string
constants = true false nil
functions = writeln readln length
fold_open = begin case record try
fold_close = end
```

## When a language does not load

A file with a problem is skipped; your other languages and the built-in
ones still work. The problem is listed in warning colour under
**Open Languages Folder** in the status bar's language menu, and after
you save the file from Text³ it is also shown in the status bar. Errors
are never shown when Text³ starts.

| Message | What to fix |
|---|---|
| `pascal.language, line 7: expected key = value` | Line 7 has no `=`. Make it a `key = value` line, or start it with `#`. |
| `pascal.language, line 7: unknown key “keyword”` | Check the spelling against the table above. |
| `pascal.language, line 7: “string” has a value that is not allowed` | Check the value against the table: marks of 1 to 8 bytes, words that are one word, `true` or `false`. This message also appears when a key is given twice. |
| `pascal.language, line 7: “extensions” has more than 32 entries` | Remove entries down to the limit. |
| `pascal.language: the name is missing or already used by another language` | Add a `name = …` line, or choose a name that no built-in language and none of your other files uses. |
| `pascal.language is larger than 64 KB` | Make the file smaller, for example by removing rarely used words. |
| `pascal.language is not UTF-8 text` | Save the file as UTF-8, for example with **File › Encoding › Save with Encoding…** in Text³ (choose UTF-8). |
| `pascal.language was not read: only the first 50 language files are read` | Remove or merge files: only the first 50 by file name are read. |
| `pascal.language could not be read: …` | Check that the file is UTF-8 text and that you may read it. |

Also check that the file name ends in `.language` (not `.language.txt`;
some systems hide the last part of a file name).

## Share a language

A language is one small text file, so you can share it as it is. If
you base it on someone else's work, check its licence and credit its
author in a comment at the top of the file.
