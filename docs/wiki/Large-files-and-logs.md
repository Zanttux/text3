# Large files and logs

## The log viewer

The log viewer reads a file from disk as you scroll, without loading
all of it into memory, so it can open files of any size. It is
read-only: it never changes the file.

- **File › Open in Log Viewer…** opens any file there.
- Files of 256 MB or more open in the log viewer automatically, and
  Text³ says so in the status bar.

In the log viewer:

- Lines are coloured by level: error, warning, info and debug (words
  such as `ERROR`, `WARN`, `INFO` and `DEBUG`).
- Type in the filter field to show only the lines that contain that
  text. The `.*` button makes the filter a regular expression.
- **View › Follow Log** keeps showing the end of the file as other
  programs add lines to it, like `tail -f`.
- **Edit › Go To › Go to Line…** (Ctrl+L, Cmd+L on macOS) jumps to a line.
- The file is read in the background. Until it is done, Text³ shows
  how far it has got ("Reading… 40%"), and you can already scroll.
- Very long lines are cut after 16 KB in the view.

UTF-8 and the legacy encodings Text³ supports work in the log viewer
too.

## Large files in the editor

Files under 256 MB open in the editor as usual. Very long lines, such
as minified JavaScript or JSON on one line, stay responsive.

Some features have their own size limits:

| Feature | Limit |
|---|---|
| Markdown preview beside the text when a file opens | Documents up to about 256 KB of text |
| Markdown preview | Documents up to 2 MB |
| Local history | Files up to 10 MB are kept |
| CSV grid | The first 200,000 rows are shown |

To see a large file that is not a log, you can still use the log viewer:
it is read-only, but does not load the whole file into memory.
