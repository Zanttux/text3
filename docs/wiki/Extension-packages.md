# Extension packages

An extension package adds syntax languages, colour themes and recipes
to Text³ by copying a folder. A package is only
data: no code runs, nothing is downloaded, and a package cannot read or
change your files.

Open the folder with **Tools › Open Extensions Folder**. It is created if
it does not exist. To remove a package, delete its folder.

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
required. Any other key is an error, so a manifest cannot name paths,
addresses or commands.

The file is a strict subset of TOML, not full TOML: one `key = value` per
line, `#` comment lines on their own line, a value as plain text or inside
one pair of double quotes. Tables, arrays, single quotes, backslash
escapes, a comment after a value and invisible or direction-changing
characters are errors, never read some other way.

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
4 MB of recipe files in all, 64 KB per file. Folders are read two levels deep and symbolic links are
never followed. Anything over a limit is skipped and reported as
"package: reason" in the language menu or under Open Themes Folder; other
packages still load. At most 32 lines are shown, then "and N more".

## Cost

When there is no `extensions` folder, Text³ makes one folder check at
start and nothing else. When there is, the folder is read in the
background; it is read again when the language menu or Settings ›
Appearance or the recipe list opens and a file changed. Nothing watches the folder.
