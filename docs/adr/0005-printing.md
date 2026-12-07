# ADR 0005: Printing through each system's own print API

- Date: 2026-12-04
- Status: the four owner decisions below are Confirmed (owner,
  2026-12-04, #468); the per-platform routes and slices are Accepted (PM,
  this ADR). Both are recorded as D46. The macOS route was proven in a
  spike; the Windows and Linux routes are not yet run and are marked as
  such.
- Issue: #468 (G1 design:
  https://github.com/Zanttux/text3/issues/468#issuecomment-7402812404).

## Context
Text³ cannot print (owner, 2026-12-04: "ohjelmassa ei ole ollenkaan
tulostus mahdollisuutta"). Notepad, Notepad++ and TextEdit all print
with a header and page numbers (PRODUCT.md gap 5). Text³ draws its
window with egui; nothing in egui or winit prints. The spike compared:

- **A. Pages to a PDF, then to the system.** Text³ writes a PDF (font
  embedding, subsetting and CJK fallback done by Text³) and gives it to
  PDFKit (macOS), the XDG Print portal (Linux) and, on Windows, to
  Windows.Data.Pdf with Direct2D (Windows cannot print a PDF without a
  renderer).
- **B. Each system's own print API.** Text³ lays the pages out, and the
  system's print operation asks it to draw each page with the system's
  drawing API (AppKit, Direct2D or GDI, Cairo).

## Owner decisions (2026-12-04)
1. Printing uses each operating system's own print API and print dialog
   (B). Not "render a PDF and hand it over".
2. **Export as PDF…** is a separate command and its own slice.
3. **Mod+P prints** and Go to Anything moves to **Mod+T** (Cmd on
   macOS, Ctrl elsewhere; the key from the G1 addendum on #468). PM
   decision: the keys move per platform only when Print exists there.
   Slice 1 is macOS only (Cmd+P prints, Cmd+T is Go to Anything); Windows
   and Linux keep Ctrl+P for Go to Anything until their print slice
   lands. The one-time "Go to Anything moved" notice and the Notepad++
   import mapping of IDM_FILE_PRINT (41010) apply only where Print
   exists.
4. Markdown prints its **source** in the first version.

## Decision
### Shared, UI-independent layout
- `text3_core::print` (pure, tested): `paginate` splits lines into
  printed rows by the same word-boundary rule as the editor's Word Wrap
  (`text3_core::wrap`), with tabs at tab stops, then into pages, keeping
  only where each page starts; only the
  first row of a line carries its number; `cells` splits a row into
  runs of one-column characters and single wide characters, each placed
  at its column (a fallback font does not keep the editor font's
  advance, so CJK is placed glyph by glyph).
- `text3_app::print` builds a `PrintSource` from a document snapshot:
  rows with Light-theme syntax colours on white (or black with Syntax
  colors off), line numbers, header (file name, date) and footer
  (`print-page-of`).
- `text3_platform::print` (audited shims, ADR 0003) is the only place
  that touches a print API. Its safe API: `print(job, destination,
  done)`. The backend measures the font (advance of "0", line height)
  and the paper the user chose, turns them into columns and rows, calls
  `source.layout(cols, rows, options, selection_only)`, and draws
  `source.rows(page)` as
  the system asks for each page. When the user picks another paper size
  the system asks again and the layout is redone: pages always fit the
  chosen paper. The row height is the same on every system (#677):
  `text3_core::print::row_height`, the font's own `hhea` line height
  rounded up to a whole point, so a document breaks into the same pages
  on macOS, Linux and Windows; only a font without data (one the system
  supplies by name) falls back to the system's line height, rounded the
  same way (`whole_points`). The data's row is used only when the
  drawn font is that data: on Linux a bundled family that is also
  installed system-wide is drawn from the installed copy (fontconfig
  lists it by name), so the row is Pango's line height rounded up to a
  whole point instead; it can differ from the other systems' if the
  installed copy's metrics differ.

### macOS: NSPrintOperation with a paginating NSView (proven in the spike)
- `Text3PrintView` (an `NSView` subclass defined with `objc2`) answers
  `knowsPageRange:` (layout for the current `NSPrintInfo` paper and
  margins), `rectForPage:` and `drawRect:` (white page, header, rows
  drawn as `NSAttributedString`s at their columns). AppKit substitutes
  fonts for missing characters and embeds font subsets in its PDFs.
- The three Text³ options (Line numbers, Syntax colors, Header and
  footer) go in the print panel's accessory view: an `NSViewController`
  that adopts `NSPrintPanelAccessorizing` (`addAccessoryController:`,
  macOS 10.5+), whose summary items appear in the panel and whose key
  paths refresh the panel's preview. The panel observes those key paths
  with KVO, so they must be KVO-compliant properties: the controller
  uses its inherited `representedObject` and sets it on every toggle.
  Selection uses the panel's own `NSPrintPanelShowsPrintSelection`.
- The panel runs as a sheet on the editor window
  (`runOperationModalForWindow:delegate:didRunSelector:contextInfo:`)
  so the window keeps drawing; the spike used `runOperation`. While a
  sheet is open a second Print is refused, and the job works on its own
  snapshot, so closing or editing the tab cannot change what prints.
- Threads: the operation runs with `setCanSpawnSeparateThread:YES`, so
  spooling a long document does not block the editor; the page source is
  `Send` and draws only from its own snapshot (rope clone, spans,
  options), never from main-thread state. If AppKit's view drawing off
  the main thread proves unreliable, the fallback is the main thread with
  AppKit's progress panel and a page-count threshold above which Text³
  warns first.
- Mac App Store build: add `com.apple.security.print` to
  `packaging/macos/store.entitlements` (sandboxed apps cannot print
  without it).
- Bindings: `objc2-app-kit` 0.3.2, already in the tree through winit;
  only more of its features are enabled.

### Windows: the modern print dialog with Direct2D pages
- **Chosen API:** `Windows.Graphics.Printing.PrintManager` for the
  editor's HWND (`IPrintManagerInterop::ShowPrintUIForWindowAsync`),
  the dialog Windows Notepad uses. The three options are custom toggle
  options (`PrintTaskOptionDetails::CreateToggleOption`), shown inside
  the dialog with a live preview. The document source is the WinRT
  `IPrintDocumentSource` that `PrintTask` takes, implemented together
  with the Win32 `IPrintDocumentPageSource`. Classic `PrintDlgEx` could hold them
  only in a custom dialog template (lower part of its General page,
  `PD_ENABLEPRINTTEMPLATE`) or an extra property sheet tab
  (`lphPropertyPages`), in the old dialog style without preview; G1 chose
  the modern dialog.
- Pages are drawn with Direct2D and DirectWrite (system font fallback
  for CJK): Text³ implements `IPrintDocumentPageSource` and
  `IPrintPreviewPageCollection` (windows-rs `#[implement]`), draws the
  preview into the DXGI preview target and the job into an
  `ID2D1PrintControl`, which sends vector XPS to the driver. `Paginate`
  is called again when the user changes paper or orientation.
- Present on every Windows 10/11 edition, x64 and ARM64 alike (Direct2D,
  DirectWrite, the print spooler and PrintManager are OS components).
- **Selection goes back to G1 in slice 2:** PrintManager has no
  "Selection" choice. The options are a custom "All / Selection" list
  option, no selection printing on Windows, or the classic dialog.
- Threads: `Paginate` and `MakePage` run on the print system's worker
  threads, with a multithreaded Direct2D factory and a `Send + Sync`
  page source.
- Bindings: `windows` 0.62, already a dependency of text3-platform;
  more features (Graphics_Printing, Graphics_Printing_OptionDetails,
  Win32_System_WinRT_Printing, Win32_Graphics_Direct2D,
  Win32_Graphics_DirectWrite, Win32_Graphics_Direct3D11,
  Win32_Graphics_Dxgi, Win32_Storage_Xps_Printing). Its macro crates
  `windows-implement` and `windows-interface` are already locked.
- **Not run yet.** The risk is that the modern dialog's toggle options
  or activation fail for an unpackaged desktop app; slice 2 first proves
  it on the Windows 11 ARM VM, both as the unpackaged exe (Inno Setup,
  portable zip) and as the MSIX. Windows 10 stays untested (no Windows 10
  machine or VM) and is reported as such. Fallback if it
  fails: classic `PrintDlgEx` + GDI (`StartDoc`/`ExtTextOutW`), whose
  code is in the spike branch and passes clippy for Windows; the
  options would then be a property sheet tab, which goes back to G1
  first.

### Linux: GtkPrintOperation, loaded only when printing
- `GtkPrintOperation` is the platform's print API and dialog (GNOME and
  most other desktops). The three options are its custom tab (`create-custom-widget`,
  titled `app-name`); selection uses `support-selection`/`has-selection`.
  Pages are drawn with Pango on the operation's Cairo context, which
  gives fontconfig fallback for CJK.
- GTK is **not linked**. Text³ loads GTK 3 (`libgtk-3.so.0`) with
  `dlopen` from `libc` the first time the user prints and calls the few
  functions it needs (print operation, check buttons, a box, signals,
  Pango layout). Start-up, memory and the package's dependencies stay as
  they are; the deb recommends `libgtk-3-0` (as built in slice 4 below;
  the plan was GTK 4 first through `libloading`).
- Rejected: the gtk-rs bindings (gtk4-rs, or gtk3-rs, whose RustSec
  "unmaintained" advisory RUSTSEC-2024-0415 was withdrawn on 2026-08-14
  when development resumed; MIT). They link GTK, GLib, Pango and Cairo
  when the program is loaded, which costs every start (dynamic loading
  and relocation of the libraries before the first frame) and makes GTK a
  hard package dependency on KDE and minimal desktops, and they add a
  large crate tree for about 30 C functions. The XDG Print portal alone
  shows the desktop's dialog without GTK, but it takes a finished
  document (PDF or PostScript), so it is option A again, and it cannot
  host the three options.
- Without GTK 3: Print… explains that printing needs GTK. A
  fallback through the XDG Print portal with a PDF that Text³ writes
  would reverse owner decision 1, so it needs an owner decision, not
  only G1.
- **Slice 4 as built (#538, 2026-12-06):** GTK 3 only (`libgtk-3.so.0`;
  it draws with Cairo and brings up no GL); a system with only GTK 4 has
  no Print… yet. The library is opened with `dlopen` from `libc`, already
  a dependency of text3-platform, instead of `libloading` (no new direct
  crate); `dlsym` on GTK's handle also finds GLib, GObject, Pango and Cairo.
  `available()` is a run-time check on Linux: whether a `libgtk-3.so.0`
  of this build's architecture (ELF class and machine checked) is in the
  loader's usual folders (a few `stat` calls and one 20-byte read,
  nothing loaded), so Ctrl+P prints and Go to Anything moves to Ctrl+T
  only where GTK 3 is installed. A `text3-gtk` thread, started at the
  first print, runs `gtk_main` for the rest of the process's life (AT-SPI,
  display events and dconf are serviced between prints); work reaches it
  with `g_idle_add`: the dialog (`gtk_print_operation_run`), an export,
  or the save dialog (a `GtkFileChooserDialog` with the options as
  choices and a PDF filter), whose choice the frame loop polls, so the
  editor keeps drawing while it is open. The thread takes the user's
  locale for itself (`uselocale` with LC_CTYPE, LC_MESSAGES, LC_PAPER and
  LC_MEASUREMENT), so GTK's dialogs are translated and the default paper
  follows the locale, without changing the process's locale (threads GTK
  and GLib start themselves, such as print backends' workers, keep the
  process's C locale); the program name is `text3`. On X11 both dialogs are transient for the Text³ window
  (`gdk_x11_window_foreign_new_for_display` with the window's XID); on
  Wayland the Text³ toplevel is exported once with xdg-foreign v1 on the
  window library's connection (Quit waits until that export is done)
  and the dialogs are parented with
  `gdk_wayland_window_set_transient_for_exported` (#637; GTK 3 imports
  only v1, so on KWin and weston they stay unparented). The Xlib error handler is put back after
  `gtk_init` (read by swapping in a no-op handler for a moment).
  `GTK_MODULES` is not cleared (changing the environment from a thread
  is unsafe), so such modules can load at the first print. A running job
  sets `making()` from `begin-print` until it ends; `cancel()` (Esc during
  an export) stops it at the next page. Exported PDFs get the document name as Title through
  `cairo_pdf_surface_set_metadata` (Cairo 1.16+). Fonts (#636): a
  job's font that fontconfig does not list (Hack, the bundled families)
  is copied into an anonymous in-memory file (`memfd_create`) and added
  as an application font (`FcConfigAppFontAddFile` on
  `/proc/self/fd/N`, fontconfig found with `dlopen(RTLD_NOLOAD)`) on the
  GTK thread before the job's first layout, once per font, and the
  thread's Pango font map is told (`pango_fc_font_map_config_changed`).
  Print layouts turn off Pango's rounded glyph positions (1.44+), which
  rounded advances to whole points. Prints use the editor's font and
  paginate as on macOS (seven shipped fonts checked by print_pdf). A font
  that cannot be registered (no memfd or `/proc`) is remembered and
  logged once; that job and later ones print in the system's monospaced
  font. Limits: if fontconfig reloads its configuration while a job is
  running (fonts installed meanwhile), application fonts are dropped and
  that job may fall back; the next job adds them again. A font of the
  same family installed on the system may be chosen instead of Text³'s
  copy (fontconfig prefers the newer version). Measured on the Ubuntu
  24.04 VM (Xvfb): resident memory 129 MB before and 165 MB after the
  first print dialog (+36 MB, GTK 3 stays loaded; PM decision on #635:
  accepted, nothing is loaded before the first print). #638 broke it
  down (126.6 → 160.2 MB): 27 MB are shared, clean library pages and
  6.4 MB private heap and thread stacks; `malloc_trim` after each GTK
  task gives 1.2 MB back (0.3–0.8 ms with a 100 MB file open). A print helper process or the print portal
  (which needs a PDF writer in Text³) would win back about 5 MB of
  private memory at the cost of a process and GTK start per print:
  rejected, GTK stays in-process. The deb recommends
  `libgtk-3-0`.
- Risks noted before slice 4:
  - GTK and GLib stay loaded after the first print (a library cannot be
    unloaded safely once GLib has started its threads). Measure idle
    memory after one print with GTK 4 and with GTK 3, and consider GTK 3
    first: it draws with Cairo and does not bring up GL or Vulkan.
  - Call `gtk_disable_setlocale()` before `gtk_init`, so GTK does not
    change the process locale.
  - GTK installs X11 error handlers; they must not replace winit's
    handling.
  - `GTK_MODULES` and app-menu modules (for example appmenu-gtk-module)
    load into Text³'s process; clear them before `gtk_init`.
  - A dedicated GTK thread for the rest of the process's life, which runs
    the GLib main loop (Wayland compositors ping the dialog's surface and
    mark it unresponsive otherwise); GTK is only ever called there.
  - The dialog is not transient for the Text³ window (winit does not
    hand out an exportable surface handle). Solved in #637 by exporting
    winit's surface on its own connection (xdg-foreign).

### Export as PDF (separate slice)
Each platform already writes PDF through the print path above, so the
first choice adds no crate:
- macOS: the same `NSPrintOperation` with `NSPrintSaveJob` and
  `NSPrintJobSavingURL` (exactly what the spike does), from an
  `NSSavePanel` with the options as its accessory view. The spike's PDF
  embeds font subsets (Menlo, Hiragino Sans, PingFang SC, Apple SD Gothic
  Neo) and PDFKit extracts its text, CJK included.
- Windows: the built-in "Microsoft Print to PDF" printer with an output
  file; the save dialog's options through `IFileDialogCustomize`. Risk:
  that printer is an optional Windows feature and can be removed.
  Amended in #612 (2026-12-04): the pages go through GDI with the file as
  the job's output (`DOCINFO.lpszOutput`), not the Direct2D job: the
  Direct2D/XPS route hands the PDF back through `XpsPrint`'s output
  stream, which stopped copying a 24,576-page job at a MiB boundary
  (spooler reported success), and took 2.7 times as long on the VM. The
  print dialog keeps Direct2D (its preview needs it). Amended in #668
  (2026-12-06): GDI's own text output does not join emoji ZWJ sequences
  (👨‍👩‍👧 came out as three people spilling into the next cell), and
  "Microsoft Print to PDF" ignores clipping, so the GDI pages draw an
  emoji cell (a sequence, or one emoji character) as DirectWrite shapes
  it, by glyph index in the face DirectWrite chose (GDI's own description
  of it, `ConvertFontFaceToLOGFONT`; plain text when GDI selects another
  face); CJK keeps GDI's text. Both routes shrink a wide cell whose glyph
  is wider than its two columns, on its baseline. Copying and searching
  emoji in the exported PDF (pdftotext, checked on the VM) is as before
  #668: ❤️ comes out, characters beyond U+FFFF (👍🏽, the family) did not
  before either; the Direct2D PDF gives ❤️ and 👍🏽 but not the family.
- Linux: `GtkPrintOperation` with `GTK_PRINT_OPERATION_ACTION_EXPORT`
  and `export-filename` (Cairo's PDF surface), same drawing code; the
  save dialog's options as GtkFileChooser (or portal FileChooser)
  choices.
- Unverified: whether the PDFs from Microsoft Print to PDF and from GTK's
  export carry the file name as Title metadata and text that extracts
  correctly (G1 asks for both). If not, a small post-pass on the PDF or
  the Rust writer below is needed.
- Where a platform has no such path (Windows without Microsoft Print to
  PDF, Linux without GTK), the alternative is a PDF writer in Rust:
  `krilla` 0.8.2 (MIT OR Apache-2.0; pulls pdf-writer, subsetter,
  skrifa/read-fonts/write-fonts at other versions than the tree's,
  tiny-skia-path, xmp-writer, all MIT/Apache-2.0) measured at **+0.92 MB**
  in a stand-alone release binary (fat LTO, opt-level z, stripped;
  286 KB → 1,203 KB), with a correctly embedded, subsetted CID TrueType
  font with ToUnicode. It also needs its own fallback-font search for
  CJK. Adding it is a G5 decision in that slice, not part of this ADR.

### Start-up and size
- Nothing runs or loads before the user prints: no settings read, no
  class registered (objc2 registers `Text3PrintView` at its first use),
  no library loaded (GTK 3 by `dlopen` at print time), no D3D/D2D
  device until the Windows dialog opens.
- macOS spike, release build (D39 profile) against its merge base
  b49ff73 on main: binary 40,741,952 → 40,775,456 bytes (**+33.5 KB,
  +0.08 %**; `__text` +24 KB). This is the macOS backend, the layout and
  the source; the accessory view will add a little. Printing the 653-line
  file took 0.07 s for the whole process when warm (0.78 s on the first
  run of the new binary, the system's first-launch check).
- No new crate on any platform for printing.

### Big documents
Layout is linear in the text. `paginate` on 100 MB of log lines at 80
columns: 1.87 M rows, 31,153 pages in 0.12 s (release, Apple M5; the
spike laid out `&str` lines). The spike keeps every row (32 bytes each,
about 60 MB for 100 MB); slice 1 stores only each page's first row and
wraps a page's lines again when it is drawn. The snapshot (a rope clone) and the syntax spans are prepared
off the UI thread before the dialog opens ("Preparing … for printing"
after 300 ms, G1; no "…" since the #604/#605 ruling on progress messages); each page's rows are produced only when the system
draws that page. Syntax colours follow the highlighting limit
(`MAX_BYTES`, 8 MB, in `crates/text3-app/src/syntax.rs`): larger files
print black.

### Markdown preview (#532, slice 1: macOS)
G1 design: https://github.com/Zanttux/text3/issues/532#issuecomment-7448796766;
PM decision 2026-12-06: the Markdown choice starts on what the tab shows
(Source → Source, Preview and Split → Preview) and is not kept.
- **The choice.** A Markdown tab (a `.md`/`.markdown` file the preview
  shows, at most `MAX_PREVIEW_BYTES`) gets "Markdown: Source / Preview"
  in the print panel's accessory (a pop-up above the check boxes; it is a
  key path, so the panel's preview follows it; Line numbers is disabled
  with Preview) and in Export as PDF's save panel (the same accessory).
  `PrintOptions::preview` carries it; the shell drops it before saving
  the options. With Preview, "Selection only" is ignored (a selection is
  source text).
- **Drawn pages.** `PrintSource` gained `lay_out_drawn(width, height,
  options)`, `items(page)` and `fonts()`: the platform gives the text
  area in points (the page less the header and footer rows) and draws a
  page's items: text runs on a baseline (font index, size, colour, bold
  as a stroked outline and italic as a slant, both keeping the measured
  advances), rectangles, paths, images (RGBA) and links (PDF link
  annotations on macOS). Header and footer are drawn as for the source.
- **Layout reuses the preview.** `shell::mdprint` draws each block with
  the preview's own code (`preview::print_block`, a print mode in its
  `Style`) into an egui context that never reaches a screen (Light
  theme, 11 pt, at the text width, 2 pixels per point), and turns the
  painted shapes into items: text is measured by egui with the editor's
  fonts, and the platform draws each word at egui's position with the
  same font data (macOS: the file through Core Graphics, the default
  instance of a variable font as egui reads it); a word the platform
  draws wider is narrowed to the measured width. Print mode: code wraps,
  links print "text (address)" with the address muted and smaller,
  tables fit the width (wrap, then scale to ≥ 60 %, then cut with "…"),
  image notes are boxed. The parsed blocks are the preview's when they are
  current; images are decoded again on the job's thread with the
  preview's folder rules and limits (the preview's cache holds only GPU
  textures); remote images are never fetched. A CJK font is added for a
  document with CJK text when the interface has none.
- **Pages.** Blocks become units with "bands" (lines and marks a break
  may not cut): a heading never ends a page (kept with two lines of what
  follows, chained through a table's header); text breaks between lines
  with two on each side; a code block never inside a wrapped line;
  images and diagrams never break and are drawn smaller when taller than
  a page; tables break between rows and repeat their header row.
  Pages keep only where each part of a unit goes; items are made when a
  page is drawn.
- **Measured (G2, release, Apple M5):** the generated 1 MiB `1mb.md`
  lays out to 1,745 A4 pages in 0.44–0.55 s on the job's thread (0.40 s
  again for another paper width); drawing every page into a PDF 8.1 s.
  Binary +114 KB (+0.28 %). No new crate.
- **Linux (slice 2a):** the GTK print dialog's Text³ tab gets
  "Markdown:" with two radio buttons, Source and Preview, above the check
  boxes (Line numbers insensitive with Preview), and Export as PDF's file
  chooser a "Markdown:" combo (`gtk_file_chooser_add_choice` with two
  options). The items are drawn with Cairo and Pango on the print
  context (`print/gtk/drawn.rs`): each run's face is given to fontconfig
  as for source prints (looked up when a run first uses it, so a job
  without CJK never hashes its CJK faces), Pango substitutes fonts for
  characters a face lacks, bold is the layout's path filled and stroked
  (4 % of the size, as on macOS), italic a slant matrix, and a run Pango
  draws wider than measured is narrowed; images go through an ARGB32
  image surface Cairo owns; links are Cairo link tags (PDF link
  annotations, Cairo 1.16 and later, only on a PDF target). Each page is
  clipped to its text area. The dialog's Selection range does not apply
  with Preview (GTK reads `support-selection` only when the dialog
  opens, so it stays offered; the whole document is drawn).
- **Windows (slice 2b):** the modern print dialog gets a "Markdown"
  item list (Source, Preview) before Text³'s toggles; choosing it
  repaginates and redraws the live preview (Line numbers stays shown and
  has no effect with Preview, as designed). The classic `PrintDlgEx`
  fallback gets a "Text³" property page with the same two radio buttons
  (a dialog template made in memory: there is no resource file). Export
  as PDF's save dialog gets a "Markdown:" group with a combo box
  (`IFileDialogCustomize`). The print dialog draws the items with
  Direct2D and DirectWrite (`print/win/drawn.rs`): each font's data is a
  DirectWrite collection of its own, read in place (an owner object holds
  the shared bytes, nothing is copied), bold is the face's glyph outlines
  stroked over them (4 % of the size, more for a face lighter than 400,
  as #713 asks for Linux; colour emoji are not stroked), italic a slant
  matrix, colour emoji and system fallback from DirectWrite, images as
  Direct2D bitmaps made once per image for a document, clipped to the
  text area. Export as PDF draws them with GDI into "Microsoft
  Print to PDF" (#612): the same faces through `ConvertFontFaceToLOGFONT`
  (a private memory font only when GDI does not have the face), world
  transforms in twentieths of a point, emoji runs by glyph index as
  DirectWrite shapes them (#668), bold stroked the same way as on the
  Direct2D route (a path of the glyphs stroked with a round geometric
  pen; not GDI's bold face or simulation, so both routes print bold
  alike), translucent colours blended onto white, and, since that printer
  ignores clipping (#623), items outside the text area left out
  (rectangles cut to it). Links are not kept: neither route writes PDF
  links on Windows. Measured on the Windows 11 ARM VM (#714): a 1 MiB
  Markdown document lays out in 0.69–0.74 s (1,862 pages); printing it
  to PDF through Direct2D (the print dialog's route) took about 88 s and
  gave 37.9 MB, through GDI (Export as PDF) about 28 s and 5.1 MB. The
  Direct2D route was not profiled; it makes a DirectWrite text layout
  for every run (and an outline geometry for every bold one), the first
  thing to cache if it needs to be faster.
- **Not tagged:** no system path writes a tagged (accessible) PDF; none
  is claimed.

### Privacy and security (G6)
Printing sends nothing over the network itself. The system print dialogs
may discover network printers (Bonjour/IPP on macOS, the Windows print
spooler, CUPS/Avahi on Linux) and send the job to the printer the user
picks; that is the operating system's doing and only when the user
prints. Slice 1 adds a line saying so to the privacy notes
(docs/PRIVACY.md or the README privacy section).

## Evidence (spike, branch `spike/468-print-native`, not merged)
- `TEXT3_SPIKE_PRINT='<file>|<out.pdf>[|letter]' text3` prints a file
  through the real `NSPrintOperation` + `Text3PrintView` into a PDF with
  no panels (`NSPrintSaveJob`), on this Mac without a GUI session.
- 653-line Rust file with a 250-column line, CJK (Japanese, Chinese,
  Korean), tabs and accents, Menlo 10 pt with line numbers: A4 (default
  paper) gives 14 pages, US Letter 15 (`pdfinfo`: 595 × 842 and 612 × 792
  pt): layout follows the paper. Header "sample.rs … Page 14 of 14";
  wrapped rows indented past the gutter; CJK and Hangul drawn from
  fallback fonts at their columns (checked in a rendered page).
- `pdffonts`: Menlo, Hiragino Sans W3, PingFang SC and Apple SD Gothic Neo
  embedded as subsets; PDFKit's text of line 651 matches the source
  (poppler drops some CJK characters: Hiragino's CID subset has no
  ToUnicode map; this only matters for copying text out of an exported
  PDF).
- Windows GDI fallback backend compiles and passes clippy
  (`--target x86_64-pc-windows-msvc`); not run.
- Unit tests for `paginate`, `cells` and `gutter_width` (5), and an
  ignored 100 MB pagination probe.

## Slices
1. **macOS printing.** `text3_core::print` and `text3_app::print`;
   File › Print… with Cmd+P (Go to Anything to Cmd+T, keymap tests,
   Notepad++ import mapping, the one-time notice); `Text3PrintView` on
   its own thread; print
   panel accessory with the three options (kept in settings); selection;
   sheet; Light colours with the 4.5:1 test; MAS print entitlement; all
   26 locales; a macOS test that prints a document to a PDF file with no
   panels and checks its pages. Windows and Linux: the menu item is
   hidden until their slice lands.
2. **Windows printing.** Modern print dialog + Direct2D/DirectWrite with
   the three toggle options, proven first on the Windows 11 ARM VM as
   the unpackaged exe and as the MSIX (and x64 in the CI build); Ctrl+P
   moves to Print there; selection back to G1; fallback decision if the
   dialog fails.
3. **Export as PDF…** on macOS and Windows through the print paths above;
   save dialogs with the options; PDF text and font checks in tests.
4. **Linux printing and export** with GtkPrintOperation loaded at print
   time on its own GTK thread; Ctrl+P moves to Print there; the no-GTK
   case is an owner decision.

## Consequences
- Each platform prints with its own dialog, preview, printers, paper
  sizes, "Save as PDF" and accessibility; Text³ adds no window of its
  own.
- Three small drawing backends (AppKit, Direct2D, Pango/Cairo) share one
  layout. Output differs slightly by platform (fonts, fallback), as it
  does for the editor itself.
- More audited `unsafe` in text3-platform, most of it on Windows (COM)
  and Linux (GTK 3 through `dlopen`).

## Reversal
Remove File › Print… and `text3_platform::print`; the layout module has no
other users. If the native route fails on a platform, option A for that
platform needs the PDF writer from the Export as PDF slice and an owner
decision (it reverses decision 1).
