# Extension packages

An extension package adds syntax languages, colour themes and recipes
to Text³. It may also declare
[text commands](#text-commands-not-in-the-released-versions-yet), which the
released versions do not run yet. No code runs, nothing is downloaded, and
a package cannot read or change your files.

## Install

**Tools › Extensions › Install Extension from Folder…** or **Install
Extension from File…** (a `.zip` file) checks the package and then shows
its name, version, author, contents and SHA-256. Cancel is the default.
Nothing is installed before you choose **Install**, and installing is
local: nothing runs and nothing goes to the network.

In a `.zip`, `package.toml` is at the root (the package id is then the
file's name without `.zip` and without a browser's copy number such as
" (1)") or in one top folder (the folder's name). Only
`package.toml`, `languages/*.language`, `themes/*.theme`,
`recipes/*.t3recipe.json` and `code/commands.wasm` are installed. The whole package is refused if
anything in it could not be loaded, or if the source has a link, a device
or other special file, a path that is absolute or has `..` or a backslash,
a device name or a character Windows refuses in names (`: < > " | ? *`),
two names that differ only in the case of a to z, an installed file whose
name is not ASCII, anything else than `commands.wasm` in `code` (also
`Code`, in other letters), more than 256 entries or 8 MB (the module has
its own 4 MB on top), or, in a `.zip`, data
packed more than 100 to 1, encryption, a compression other than deflate,
ZIP64 or headers that disagree. In a folder, only its own entries and the
four folders above are looked at. The `.DS_Store` and `._` files macOS
leaves in `code` are ignored.

Installing the same id again shows both versions and both hashes, and
**Replace** removes the installed files. If Text³ stops half way, the old
package is in `<id>.text3-kept` and is loaded from there. The empty file
`extensions.lock` beside `extensions` keeps two installs apart; it stays.
Packages you copy into `extensions` yourself are not held to the rules for
names.

The SHA-256 is over the installed files in the order of their paths: for
each, the path (with `/`), a zero byte, the size as 8 bytes
little-endian, and the content.

## The folder

**Tools › Extensions › Open Extensions Folder** opens it, and creates it
if it does not exist. You can also copy a package folder there yourself.
To remove a package, use Settings › Extensions or delete its folder.

## Turn off or remove

**Settings › Extensions**, or **Tools › Extensions › Manage Extensions…**,
lists the packages with version, author, what each adds and the SHA-256.
Clear a package's check box to turn it off, or **Use extensions** to turn
all of them off. The files stay, and nothing in them is used; they are read
only for the SHA-256 on this page. Installing does not turn **Use
extensions** back on. If the theme you use is in a package that is off, the
built-in theme is shown until the package is on again.

**Remove…** asks first and moves the folder to the trash. A folder that is
no valid package is listed with the reason; Remove is offered when its
name is a valid package id.

## Layout

```
extensions/
  my-pack/
    package.toml
    languages/ruby-like.language
    themes/night.theme
    recipes/tidy.t3recipe.json
```

The names of the installed files must be ASCII (a package you copy in by
hand may use other letters). The folder name is the package id: lower-case letters, digits and "-",
at most 32 characters. The `.language` and `.theme` files are the same
files described in [[Make your own language]] and [[Make your own theme]].
The `.t3recipe.json` files are the same as in your own recipes folder
(**Tools › Recipes › Open Recipes Folder**).

## package.toml

```
format = 1
name = My pack
version = 1.0
description = Optional, up to 120 characters
author = Optional, up to 60 characters
```

`format`, `name` (1 to 40 characters) and `version` (up to 20) are
required. A value that is written must have a character that shows. Besides the keys of [text commands](#text-commands-not-usable-yet),
any other key is an error, so a manifest cannot name paths, addresses or
programs, or ask for a permission.

The file is a strict subset of TOML, not full TOML: one `key = value` per
line, `#` comment lines on their own line, a value as plain text or inside
one pair of double quotes. Tables, arrays, single quotes, backslash
escapes, a comment after a value and invisible or direction-changing
characters are errors, never read some other way.

## Text commands (not in the released versions yet)

**The released versions of Text³ do not run extension commands**: a package
that has them installs, the install dialog and Settings › Extensions show
their names and say that they are not available, and there is no way to
run one. The format may still change.

A build made with `cargo build -p text3-app --features extension-code` runs them, for
trying a module out. There the commands are in the command palette, as
`Extension “Package”: Command`. A command gets the selections, or the whole
document, as UTF-8, with the language (`text` when there is none; otherwise
its name in lower case), the line ending and the tab width. Its result
replaces what it was given in one undo step; for the whole document you see
a preview first. Esc or Cancel stops it. It has at most 10 seconds, 16 MB
of input and 32 MB of result, and after three limit hits in a row the
package is turned off.

```
format = 1
name = My pack
version = 1.0
api = 1
command.1 = Sort by date
command.2 = Remove accents
```

```
my-pack/
  package.toml
  code/commands.wasm
```

- `api = 1` is the only version. Another value is refused.
- `command.1` to `command.16` are the command names, in English, 1 to 40
  characters, without quotation marks of any kind (an apostrophe is
  fine). The number is what the module is given to say which command
  was chosen. Each number is used once; numbers may be left out.
- The code is one WebAssembly module, `code/commands.wasm`, at most 4 MB.
  Nothing else may be in `code`.
- `api`, the commands and the module come together: one without the others
  is refused.
- A command asks for no permission; there is none to ask.

The install checks only that the file starts as a WebAssembly module of
version 1 does. It is not parsed or run. When the folder is listed, only
its size and time are looked at; the SHA-256 covers it like the other files.

## A minimal package

Make a folder `my-first-pack` with these three files. The project's tests
install exactly this example, so it works as written.

`package.toml`:

```
format = 1
name = My first pack
version = 1.0
description = One language and one theme
```

`languages/recipe-notes.language`:

```
name = Recipe Notes
extensions = rnote
line_comment = #
string = " "
keywords = mix bake serve
```

`themes/kitchen.theme`:

```
name = Kitchen
dark = true
canvas = #1b2430
text = #dce3ea
keyword = #c792ea
```

Larger examples to copy are in
[examples/extensions](https://github.com/Zanttux/text3/tree/main/examples/extensions),
all tested with the app. They are not part of Text³ and nothing installs
them for you: [text3.app/extensions.html](https://text3.app/extensions.html)
has each one as a `.zip`.

| Package | What it adds |
|---|---|
| `server-config` | nginx, Apache and `.env` files |
| `api-and-cloud` | Protocol Buffers, GraphQL and Terraform files |
| `log-files` | `.log` files: levels, times and quoted text |
| `list-tools` | four recipes for lists and one for JSON in a URL |
| `style-sheets` | Sass (`.scss`, `.sass`) and Less files |
| `ledger-themes` | a light and a dark theme |

With `server-config`, files with other names, such as `sites-available/default`, stay plain until
you pick the language with **Tools › Choose Syntax Language…**.

To test a package, install it with **Install Extension from Folder…**:

1. The dialog appears only if every file in the package is valid. If not,
   the status bar says which file is wrong and why.
2. Check that the counts in the dialog match your files.
3. Open a file of your language, and choose your theme in Settings ›
   Appearance.
4. After a change, install the folder again and choose **Replace**.

To share it, zip the folder and publish the SHA-256 beside the file: the
install dialog shows the same number.

## Share an extension

There are two ways to get yours on
[text3.app/extensions.html](https://text3.app/extensions.html):

- Fill in the
  [Share an extension](https://github.com/Zanttux/text3/issues/new?template=share-extension.yml)
  form on GitHub.
- Or open a pull request that adds the folder to `examples/extensions`.

A maintainer looks at every extension before it is added, and removes one if
its author asks. Besides the rules on this page, it must have:

- a `name` no other extension has, a `version`, `description` and `author`,
  and a comment line `# licence: CC0-1.0` (or `CC-BY-4.0` or
  `MPL-2.0`) in `package.toml`
- file names of a-z, 0-9 and single hyphens, and no other files
- themes that follow the rules in [[Make your own theme]], section "Share a
  theme"

Send only what you made yourself. Word lists, colours or recipes copied from
another app or project are not added, whatever their licence.

## Where it shows

- Themes: Settings › Appearance lists "Night (my-pack)", with the folder
  name, after your own themes.
- Languages: they join Choose Syntax Language and the status bar menu. A
  bundled language or one of your own `.language` files with the same
  name wins; the package's is not loaded and the language menu says so.
  A package language cannot take file types a bundled language handles
  (`rs`, `package.json`): it is skipped and reported.
- Recipes: the command palette and **Tools › Recipes › Run Recipe…** list
  "Tidy (my-pack)" with your own recipes. One runs only when you pick it,
  and one Undo reverts it. If you change a package while Text³ is open,
  its recipes are read again the next time the list opens.

## Limits

At most 32 packages, 64 files per package, 4 KB for `package.toml` and
4 MB of recipe files in all, 64 KB per file. The module of text commands
is counted apart: one file of at most 4 MB. Folders are read two levels deep and symbolic links are
never followed. Anything over a limit is skipped and reported as
"package: reason" in the language menu or under Open Themes Folder; other
packages still load. At most 32 lines are shown, then "and N more".

## Cost

When there is no `extensions` folder, Text³ makes one folder check at
start and nothing else. An install removes what an interrupted one left in
`extensions-staging`, beside `extensions`. When there is, the folder is read in the
background; it is read again when the language menu or Settings ›
Appearance or the recipe list opens and a file changed. Nothing watches the folder.
