# ADR 0005: Printing through each system's own print API

- Date: 2026-12-04
- Status: Accepted (owner decisions 2026-12-04 on #468, recorded by
  Claude as D46). The per-platform plan below is Claude's, from a macOS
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
3. **Cmd/Ctrl+P prints.** Go to Anything moves; the designer proposes
   its new key (G1 on #468).
4. Markdown prints its **source** in the first version.

## Decision
### Shared, UI-independent layout
- `text3_core::print` (pure, tested): `paginate` splits lines (tabs
  expanded) into printed rows with `text3_core::wrap::wrap_line`, the
  same word-boundary wrapping as the editor, then into pages; only the
  first row of a line carries its number; `cells` splits a row into
  runs of one-column characters and single wide characters, each placed
  at its column (a fallback font does not keep the editor font's
  advance, so CJK is placed glyph by glyph).
- `text3_app::print` builds a `PrintSource` from a document snapshot:
  rows with Light-theme syntax colours on white (or black with Syntax
  colors off), line numbers, header (file name, date) and footer
  (`print-page-of`).
- `text3_platform::print` (audited shims, ADR 0003) is the only place
  that touches a print API. Its safe API: `print(title, source, font,
  destination)`. The backend measures the font (advance of "0", line
  height) and the paper the user chose, turns them into columns and rows,
  calls `source.layout(cols, rows)`, and draws `source.rows(page)` as
  the system asks for each page. When the user picks another paper size
  the system asks again and the layout is redone: pages always fit the
  chosen paper.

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
  paths refresh the panel's preview. Selection uses the panel's own
  `NSPrintPanelShowsPrintSelection`.
- The panel runs as a sheet on the editor window
  (`runOperationModalForWindow:delegate:didRunSelector:contextInfo:`)
  so the window keeps drawing; the spike used `runOperation`.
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
  the dialog with a live preview. Classic `PrintDlgEx` could hold them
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
- Bindings: `windows` 0.62, already a dependency of text3-platform;
  more features (Graphics_Printing, Graphics_Printing_OptionDetails,
  Win32_System_WinRT_Printing, Win32_Graphics_Direct2D,
  Win32_Graphics_DirectWrite, Win32_Graphics_Direct3D11,
  Win32_Graphics_Dxgi, Win32_Storage_Xps_Printing). Its macro crates
  `windows-implement` and `windows-interface` are already locked.
- **Not run yet.** The risk is that the modern dialog's toggle options
  or activation fail for an unpackaged desktop app on some Windows 10
  build; slice 2 first proves it on the Windows 11 ARM VM. Fallback if it
  fails: classic `PrintDlgEx` + GDI (`StartDoc`/`ExtTextOutW`), whose
  code is in the spike branch and passes clippy for Windows; the
  options would then be a property sheet tab, which goes back to G1
  first.

### Linux: GtkPrintOperation, loaded only when printing
- `GtkPrintOperation` is the platform's print API and dialog (GNOME and
  most other desktops; it also goes through the XDG portal inside
  Flatpak). The three options are its custom tab (`create-custom-widget`,
  titled `app-name`); selection uses `support-selection`/`has-selection`.
  Pages are drawn with Pango on the operation's Cairo context, which
  gives fontconfig fallback for CJK.
- GTK is **not linked**. Text³ loads `libgtk-4.so.1` (else
  `libgtk-3.so.0`) with `libloading` (already in the tree through
  wgpu/ash) the first time the user prints and calls the few functions
  it needs (print operation, check buttons, a box, signals, Pango
  layout). Start-up, memory and the package's dependencies stay as they
  are; the deb gets `Recommends: libgtk-4-1 | libgtk-3-0`.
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
- Without GTK 3 or 4: Print… explains that printing needs GTK. Any
  other fallback (the portal with a PDF from the Export as PDF code)
  goes back to G1 first.
- **Not run yet.** Risks for slice 4: GTK's nested main loop next to
  winit's (the print operation runs on the thread that called
  `gtk_init`; the spike did not test whether that can be a thread other
  than winit's), and the dialog not being transient for the Text³ window.

### Export as PDF (separate slice)
Each platform already writes PDF through the print path above, so the
first choice adds no crate:
- macOS: the same `NSPrintOperation` with `NSPrintSaveJob` and
  `NSPrintJobSavingURL` (exactly what the spike does), from an
  `NSSavePanel` with the options as its accessory view. The spike's PDF
  embeds font subsets (Menlo, Hiragino Sans, PingFang SC, Apple SD Gothic
  Neo) and PDFKit extracts its text, CJK included.
- Windows: the same Direct2D job sent to the built-in "Microsoft Print to
  PDF" printer with an output file; the save dialog's options through
  `IFileDialogCustomize`. Risk: that printer is an optional Windows
  feature and can be removed.
- Linux: `GtkPrintOperation` with `GTK_PRINT_OPERATION_ACTION_EXPORT`
  and `export-filename` (Cairo's PDF surface), same drawing code.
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
  no library loaded (GTK by `libloading` at print time), no D3D/D2D
  device until the Windows dialog opens.
- macOS spike, release build (D39 profile) against main at the same
  commit (f441320): binary 40,741,952 → 40,775,456 bytes (**+33.5 KB,
  +0.08 %**; `__text` +24 KB). This is the macOS backend, the layout and
  the source; the accessory view will add a little. Printing the 653-line
  file took 0.07 s for the whole process when warm (0.78 s on the first
  run of the new binary, the system's first-launch check).
- No new crate on any platform for printing.

### Big documents
Layout is linear in the text. `paginate` on 100 MB of log lines at 80
columns: 1.87 M rows, 31,153 pages in 0.12 s (release, Apple M5). The
spike keeps every row (32 bytes each, about 60 MB for 100 MB); slice 1
stores only each page's first row and wraps a page's lines again when it
is drawn. The snapshot (a rope clone) and the syntax spans are prepared
off the UI thread before the dialog opens ("Preparing … for printing…"
after 300 ms, G1); each page's rows are produced only when the system
draws that page. Syntax colours follow the highlighting limit (8 MB,
D42): larger files print black.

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
   File › Print… with Cmd+P (Go to Anything to the designer's key, keymap
   tests, Notepad++ preset and import mapping); `Text3PrintView`; print
   panel accessory with the three options (kept in settings); selection;
   sheet; Light colours with the 4.5:1 test; MAS print entitlement; all
   26 locales; a macOS test that prints a document to a PDF file with no
   panels and checks its pages. Windows and Linux: the menu item is
   hidden until their slice lands.
2. **Windows printing.** Modern print dialog + Direct2D/DirectWrite with
   the three toggle options, proven first on the Windows 11 ARM VM (and
   x64 in CI build); fallback decision if it fails.
3. **Export as PDF…** on macOS and Windows through the print paths above;
   save dialogs with the options; PDF text and font checks in tests.
4. **Linux printing and export** with GtkPrintOperation loaded at print
   time; the no-GTK case back to G1.

## Consequences
- Each platform prints with its own dialog, preview, printers, paper
  sizes, "Save as PDF" and accessibility; Text³ adds no window of its
  own.
- Three small drawing backends (AppKit, Direct2D, Pango/Cairo) share one
  layout. Output differs slightly by platform (fonts, fallback), as it
  does for the editor itself.
- More audited `unsafe` in text3-platform, most of it on Windows (COM)
  and Linux (GTK through `libloading`).

## Reversal
Remove File › Print… and `text3_platform::print`; the layout module has no
other users. If the native route fails on a platform, option A for that
platform needs the PDF writer from the Export as PDF slice and an owner
decision (it reverses decision 1).
