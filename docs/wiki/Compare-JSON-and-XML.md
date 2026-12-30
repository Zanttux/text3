# Compare, JSON and XML

## Compare two texts

**Tools › Compare** shows two texts side by side, with changed lines
marked and the changed characters inside them highlighted:

- **Tools › Compare › Compare with Tab…**: the current tab with
  another open tab.
- **Tools › Compare › Compare with Saved Version**: your unsaved
  changes against the file on disk.
- **Tools › Compare › Compare with Clipboard**: the current tab with the
  text on the clipboard.
- **Tools › Compare › Compare with File…**: the current tab with a file
  you choose.
- From a terminal: `text3 --diff LEFT RIGHT` opens two files side by
  side.

Both sides stay editable. Each change has buttons that copy it to the
left or to the right, and every copy can be undone.
**View › Ignore Whitespace in Comparison** hides changes that are only
spaces and tabs.

## JSON, XML and YAML tools

**Tools › Format & Validate** has:

| Command | What it does |
|---|---|
| Validate JSON | Checks the document and names the line and column of the first error. |
| Format JSON | Indents the document. Only the spaces between values change: numbers, keys and strings stay exactly as written, and duplicate keys are kept. |
| Minify JSON | Removes the spaces and line breaks between values. |
| Validate XML | Checks that the document is well-formed XML. |
| Format XML | Indents the document. |
| Validate YAML | Checks the document. |

Every change is one step that **Edit › Undo** reverts.

For XML, Text³ ignores DTDs and never expands entities, so a document
cannot make it load anything. YAML aliases are never expanded.

## Tree and grid views

**View › Structured View (CSV, JSON, XML, YAML)** shows a data file as
a table or a tree, by file name extension:

| Files | View |
|---|---|
| `.csv`, `.tsv`, `.tab` | A grid. You can choose the delimiter: comma, semicolon, tab or pipe. |
| `.json`, `.geojson` | A tree of objects and lists |
| `.xml` and XML formats such as `.svg`, `.xsd`, `.plist`, `.csproj` or `.resx` | A tree of elements, attributes and text |
| `.yaml`, `.yml` | A tree of keys and values |

You can edit through the view. The commands are:

- CSV: Edit Cell, Insert Row Below, Delete Row.
- JSON: Edit Value, Rename Key, Add After, Add Inside, Delete.
- XML: Edit Value, Edit Text, Rename, Add Attribute, Add Child, Add
  After, Delete.
- YAML: values and keys in block style.

Each edit changes only that part of the text. Comments, formatting and
the rest of the file stay exactly as they were, and every edit can be
undone. When a change cannot be made without touching other parts of
the file, Text³ refuses it and says why. In YAML, for example, flow
style (`[a, b]`), anchors (`&`), aliases (`*`), tags (`!`) and block
text (`|` or `>`) are shown but cannot be edited in the tree.

The CSV grid shows the first 200,000 rows. Read-only files can be
viewed but not edited in a grid or tree.

## Other text tools

In the **Tools** menu:

- **Tools › Sort & Clean Lines**: sort lines (ascending or
  descending, in natural order, or ignoring case), remove duplicate
  lines, trim trailing whitespace. Natural order reads numbers by their
  value (`file2` before `file10`) and ignores case. Letters are ordered
  by their Unicode number, so å, ä and ö come after z.
- **Tools › Convert Case**: upper case, lower case and six styles for
  names and headings: Title Case, camelCase, PascalCase, snake_case,
  kebab-case and CONSTANT_CASE. The styles work on every selection on its
  own, or on the word at the cursor when nothing is selected. A `-` can
  also be a minus, so select a kebab-case name before you change it.
  - Words are joined over spaces, `_` or `-`, one kind at a time, and
    split before a capital: `HTTPServer2` is `http_server2` and
    `totalPrice` is `total-price`. Digits stay with the word before them.
  - Everything else stays: line breaks, indentation, punctuation, and a
    `_` or `-` at the start or end, as in `--dry-run`.
  - Title Case makes all other letters small: NASA becomes Nasa.
- **Tools › Convert**: Base64 Encode and Decode, URL Encode and Decode,
  Convert Timestamp (UTC) and (Local), and Insert UUID. Each works on
  every selection on its own, or on the whole document when nothing is
  selected; Insert UUID puts a new random version 4 UUID at every caret or
  in place of every selection. It is one undo step, and if any selection
  cannot be converted nothing changes and the status bar says why. At most
  10 MB are converted at once.
  - Base64 uses the standard alphabet with padding; decoding accepts
    missing padding and line breaks inside the text, and keeps the white
    space around it. Text that decodes to something other than UTF-8 is
    refused. URL Encode escapes everything except letters, digits and
    `-` `.` `_` `~`; URL Decode only reads `%XX` escapes, so `+` stays `+`.
  - Convert Timestamp tells the direction from the text. Only digits (and
    an optional `-`) are a Unix time: up to 10 digits are seconds, 11 or
    more are milliseconds, so a millisecond time before 1970-04-26 or a
    seconds value from after the year 2286 reads the other way; years
    outside 0000 to 9999 are refused. The result is ISO 8601 with its
    zone written out (`Z` for UTC, `+02:00` for local time). Anything else
    is read as an ISO 8601 date and becomes Unix seconds, or milliseconds
    if it has a fraction; a date without an offset is read in the zone of
    the command you chose, and the status bar names that zone.
  - Local time uses the computer's own zone rules for the date converted.
    Windows applies the zone's current daylight saving rules to old dates
    too, so a past date there can be an hour off; if the system cannot
    give the offset, UTC is used.
- **Tools › Line Endings**: LF (Unix/macOS) or CRLF (Windows).
- **Tools › Indentation**: spaces or tabs, the tab width, and
  converting existing indentation.
