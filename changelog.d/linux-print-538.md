### Added
- Linux: File › Print… and File › Export as PDF… through the system's GTK print dialog and file chooser, with Line numbers, Syntax colors and Header and footer, and Selection when text is selected. Ctrl+P prints, and Go to Anything moves to Ctrl+T, as on Windows. This needs GTK 3, which most desktops have; without it the commands are not shown and Ctrl+P stays Go to Anything.

## Status
- #538 (print slice 4, ADR 0005): `text3_platform::print` on Linux uses `GtkPrintOperation` from GTK 3. GTK is opened with `dlopen` at the first print, not linked, and libc is the only binding (no new crate). It runs on a `text3-gtk` thread of its own.
  - **Pages:** Pango drawing on the operation's Cairo context, with the same `text3_core::print` layout, header and footer, margins and options as macOS and Windows.
  - **Dialog:** the options are a custom "Text³" tab of the print dialog. Selection uses GTK's own Selection range.
  - **Export as PDF:** `GTK_PRINT_OPERATION_ACTION_EXPORT`, into the existing partial-file flow, after a `GtkFileChooserDialog` whose choices hold the options. The PDF's Title is the document name (`cairo_pdf_surface_set_metadata`).
  - **Availability:** `print::available()` is now a run-time check on Linux. It looks for `libgtk-3.so.0` with a few `stat` calls and loads nothing. `menu::PRINTS`/`EXPORTS` became `menu::prints()`/`exports()`.
  - **Packaging and docs:** the deb recommends `libgtk-3-0`. The wiki's shortcut table now gives `Ctrl+P` for Print… and `Ctrl+T` for Go to Anything, and notes the Linux-without-GTK case.
  - **Ubuntu 24.04 VM (Xvfb):**
    - `print_pdf`: A4 10, Letter 10 and plain 9 pages (paper 595/612 pt). The export's text checks pass, CJK included, and its Title is "sample.rs".
    - Print dialog with the Text³ tab and the export save dialog run through the menus, with screenshots.
    - GTK is not loaded before the first print (`/proc/<pid>/maps`). Resident memory went from 129 to 165 MB after it.
    - The binary does not link GTK (`ldd`).
    - Release binary +65,536 bytes (45,474,024 → 45,539,560).
    - `measure-startup.py --baseline`, 10 alternating runs: empty window warm 56.2 → 57.3 ms and cold 49.2 → 49.5 ms (medians), idle RSS 119.2 → 119.3 MiB. 4 KB Rust 130.9 → 135.6 ms and 1 MB text 96.3 → 100.7 ms; the 1 MB text p95 fell from 131.6 to 110.4 ms, so these medians are within the runs' spread.
  - **Not done:** GTK 4-only systems; a real printer; Wayland; the dialog is not transient for the Text³ window.
