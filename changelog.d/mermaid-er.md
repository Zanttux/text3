### Markdown
- Mermaid entity relationship diagrams are drawn in the Markdown preview:
  entities with a type, name and key table, relationships in crow's-foot
  notation (solid for identifying, dashed for non-identifying) and their
  labels.

## Status
- Mermaid `erDiagram` (roadmap, more diagram types): `mermaid::er`
  parser (entities, aliases, attribute blocks with PK/FK/UK, the eight
  cardinality ends, `--`/`..`, direction; caps as class diagrams; tests),
  built as a `ClassDiagram` so the class layout places it; `draw_er`
  (3-column attribute table, `er_end` crow's feet with the maximum at the
  box and the minimum outside, canvas-filled circles, labels on the
  canvas colour); summary message. Screenshot-checked (dark). G1 designer
  review: approve with changes; not done: a straight final segment of at
  least 20 px before the box (the shared layout routes edges).
