### Markdown
- Mermaid pie charts are drawn in the Markdown preview: slices clockwise
  from the top in theme colours with thin separators, a legend with
  percentages (and values with `showData`) beside the chart or below it
  in a narrow preview, and a title. Screen readers hear a summary such
  as "Pie chart, Pets. Dogs 79% (386), Cats 17% (85), …".

## Status
- Mermaid `pie` (roadmap, more diagram types): `mermaid::pie` parser
  (title, showData, quoted rows, 50-slice cap, non-positive rows left out
  with a note; tests), `draw_pie` in preview.rs (fan meshes, colours from
  syntax colours at ≥3:1 tested on every bundled theme, legend beside or
  below, digit grouping from `number-thousand`), accessible summary
  messages. Screenshot-checked (dark). G1 designer review: approve with
  changes, all done.
