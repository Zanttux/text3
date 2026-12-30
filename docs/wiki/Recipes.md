# Recipes

A recipe is a named chain of Smart Actions that turns text into text, for
example "decode Base64, format the JSON, sort the lines". You make it once
and run it on any text.

A recipe is data, never code: it cannot run scripts, read files, use the
network or evaluate expressions. It is also not a macro. A macro replays
recorded keystrokes at the cursor; a recipe is a pure function of its input,
so you can preview it, repeat it and share it as a file.

## Run a recipe

- Open the command palette and type **Recipe:** and part of the name.
- Or choose **Tools › Recipes › Run Recipe…**.

The recipe runs on every selection on its own, or on the whole document
when nothing is selected, the same as **Tools › Convert**. It is all or
nothing: if one step fails on one selection, your text stays as it was and
the status bar says which step failed and why.

- A small selection (up to 1 MiB) is changed at once.
- The whole document, or more than 1 MiB of selected text, opens the same
  preview panel as Replace All: the changed lines, then **Apply Recipe** or
  Cancel.
- All steps and all cursors are one undo step.
- Line breaks a step adds (Format JSON) are the file's own line endings.
- Long runs happen in the background. After 300 ms a small window shows
  progress and a Cancel button (Esc also cancels). Cancelling leaves your
  text untouched.

Nothing is read until you open the palette or **Run Recipe…**, so recipes
cost nothing at start-up. There is no default shortcut; bind one in
**Settings › Keyboard shortcuts** if you want.

## Make or change a recipe

Choose **Tools › Recipes › New Recipe…** or **Tools › Recipes › Edit Recipe…**
(also in the command palette). In the Recipe Editor:

1. Type a name.
2. Click **Add Step…** and choose a step. It goes after the selected one.
3. Click **Save**.

- Put the steps in order with **Move Up** and **Move Down**, by dragging, or
  with Alt+Up and Alt+Down in the list. Delete removes the selected step.
- Steps with widths, such as Format JSON, show them under the list.
- The preview shows what the recipe makes of the selected text, or of the
  whole document: the first 20 lines, for a text of at most 64 KB. A step
  that cannot run is marked ⚠ and the preview says why. Your text is not
  changed.
- Cmd+S (Ctrl+S) saves and keeps the window open. Closing the window or
  quitting with unsaved changes asks first. When the system ends Text³ (you
  log out or shut down) or you quit it from the Dock, it cannot ask: changes
  you have not saved are lost.
- A new name for a recipe of yours keeps its file. The name must not be one
  that another recipe of yours has.
- An example or a recipe from an extension opens as a copy: Save puts it
  among your own.
- A recipe file that is not valid opens as text, so you can put it right.

## Example recipes

Five examples are built in. They are listed after your own recipes, marked
**(example)**, and run like any other recipe.

| Example | Steps |
|---|---|
| Tidy lines | Trim trailing spaces |
| Unique sorted lines | Trim trailing spaces, sort lines, remove duplicates |
| Decode Base64 to readable JSON | Base64 decode, indent JSON by 2 |
| Minify JSON for a URL | Minify JSON, percent-encode |
| Spaces and LF | Indentation to spaces (4), line endings to LF |

To change one, choose **Tools › Recipes › Copy Example Recipe…** (also in the
command palette). The copy is written to your recipes folder, never over an
existing file, and opens in a tab. It is your own recipe from then on.

To hide the examples from the palette and **Run Recipe…**, clear
**Settings › Editor › Show example recipes**. **Copy Example Recipe…** still lists them.

## Save what you just did

Use a few Tools actions, then choose
**Tools › Recipes › Save Last Actions as Recipe…** (also in the command
palette and on the toolbar). Type a name and press Return; Esc cancels. The note under the field lists the steps
that will be saved.

The steps are the unbroken run of actions on the current tab that led to
the text as it is now:

- Typing, pasting, reloading the file, running a recipe or using an action
  that is not in the table ends the run. The next action starts a new one.
- Undo removes the last step and Redo puts it back. Moving the cursor or
  changing the selection does not end the run.
- An action that changed nothing or failed is not a step. Title Case,
  camelCase and the other case styles are steps only when text was
  selected: on their own they change one word, a recipe the whole text.
- The run is kept in memory only, for each tab, until you quit.

| Menu action | Step |
|---|---|
| Format JSON | `json.format` with the indentation in Settings (`indent` at most 8, or `tabs`) |
| Minify JSON | `json.minify` |
| Sort Lines, Sort Lines Descending | `lines.sort` (`descending`) |
| Sort Lines in Natural Order | `lines.sort_natural` |
| Sort Lines Ignoring Case | `lines.sort_ignoring_case` |
| Remove Duplicate Lines | `lines.unique` |
| Trim Trailing Whitespace | `lines.trim_trailing` |
| Upper Case, Lower Case | `text.upper_case`, `text.lower_case` |
| Title Case, camelCase, PascalCase | `text.title_case`, `text.camel_case`, `text.pascal_case` |
| snake_case, kebab-case, CONSTANT_CASE | `text.snake_case`, `text.kebab_case`, `text.constant_case` |
| Base64 Encode, Base64 Decode | `convert.base64_encode`, `convert.base64_decode` |
| URL Encode, URL Decode | `convert.url_encode`, `convert.url_decode` |
| Convert Timestamp (UTC) | `convert.timestamp` |
| Convert Line Endings to LF, to CRLF | `lines.convert_newlines` |
| Convert Indentation to Spaces, to Tabs | `indent.convert` with the width and tab width used |

Convert Timestamp (Local), Insert UUID and Format XML are not saved,
because a recipe has to give the same result every time or has no step for
them. Selections are not stored: a recipe runs on whatever is selected when
you run it.

A recipe of yours with the same name is replaced. A file that is not a
valid recipe, or a recipe with another name, is never overwritten: the new
one gets a file name of its own. At most 32 actions fit in a recipe.

## Where recipes live

**Tools › Recipes › Open Recipes Folder** opens (and creates, if missing)
the `recipes` folder in Text³'s settings folder. Put one file per recipe
there, named `something.t3recipe.json`. At most 200 files are read.

## The file format

One UTF-8 JSON file, at most 64 KiB:

```json
{
  "version": 1,
  "name": "Decode and tidy",
  "steps": [
    { "id": "convert.base64_decode" },
    { "id": "json.format", "args": { "indent": 4 } },
    { "id": "lines.sort", "args": { "descending": true } }
  ]
}
```

- `version` is 1. A newer version is rejected.
- `name` is shown in the palette (1 to 100 characters; long names are cut
  in the middle).
- `steps` has 1 to 32 steps, run in order. Each has an `id` and, where the
  action takes any, `args`.

An unknown step id, an unknown or wrongly typed argument, too many steps or
a file that is too large rejects the whole recipe; nothing runs. A recipe
file that does not load is still listed, and choosing it says what is wrong.

## Step ids

| Id | What it does | Arguments |
|---|---|---|
| `convert.base64_encode` | Base64 encode | none |
| `convert.base64_decode` | Base64 decode | none |
| `convert.url_encode` | Percent-encode | none |
| `convert.url_decode` | Percent-decode | none |
| `convert.timestamp` | Unix time to ISO 8601 and back (UTC) | none |
| `json.format` | Indent JSON | `indent` 1 to 8, `tabs` true or false |
| `json.minify` | Remove spaces in JSON | none |
| `lines.sort` | Sort lines | `descending` true or false |
| `lines.unique` | Remove duplicate lines | none |
| `lines.remove_empty` | Remove lines that are empty or have only spaces and tabs | none |
| `lines.reverse` | Reverse the order of lines | none |
| `lines.trim_trailing` | Trim trailing spaces | none |
| `lines.convert_newlines` | Change line endings | `to`: `lf` or `crlf` (required) |
| `text.upper_case` | UPPER CASE | none |
| `text.lower_case` | lower case | none |
| `indent.convert` | Convert indentation | `to`: `tabs` or `spaces` (required), `indent`, `tab` 1 to 16 |
| `lines.sort_natural` | Sort lines with numbers by value, ignoring case | none |
| `lines.sort_ignoring_case` | Sort lines ignoring case | none |
| `text.title_case` | Total Price | none |
| `text.camel_case` | totalPrice | none |
| `text.pascal_case` | TotalPrice | none |
| `text.snake_case` | total_price | none |
| `text.kebab_case` | total-price | none |
| `text.constant_case` | TOTAL_PRICE | none |

The six case steps change every name in the text the recipe runs on; with
nothing selected that is the whole document, while the menu commands then
change only the word at the caret.

Ids are never renamed or reused. Generating a random UUID is not a step,
because a recipe has to give the same result every time.

## More examples

Make a string safe for a URL and back again is two recipes, one per direction:

```json
{"version":1,"name":"URL encode","steps":[{"id":"convert.url_encode"}]}
```
