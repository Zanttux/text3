### Changed
- Tree-sitter 0.27.3: the syntax tests no longer tolerate JavaScript's and
  TSX's comment placement or JavaScript's `<!--` line after an edit, which
  this version no longer reproduces; any such difference now fails them.

## Status
- #851: Dependabot's Tree-sitter 0.27.2 → 0.27.3 bump fixed three
  incremental-parse divergences upstream (JavaScript and Tsx comment
  placement, JavaScript `html_comment`), so `Quirk::JsCommentPlacement`
  and `Quirk::JsHtmlComment`, their tolerance and reproductions were
  dropped. Markdown emphasis and PowerShell/Diff node extent still
  reproduce and stay. Release stress test: JavaScript 0 (was 81) and Tsx 0
  trees unlike a fresh parse. JavaScript is still always settled; trusting
  it is a separate change.
