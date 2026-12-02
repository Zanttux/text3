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
  descending), remove duplicate lines, trim trailing whitespace.
- **Tools › Convert Case**: upper case, lower case.
- **Tools › Line Endings**: LF (Unix/macOS) or CRLF (Windows).
- **Tools › Indentation**: spaces or tabs, the tab width, and
  converting existing indentation.
