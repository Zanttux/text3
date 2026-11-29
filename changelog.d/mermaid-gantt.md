### Markdown
- Mermaid Gantt charts are drawn in the Markdown preview (dates as
  YYYY-MM-DD): a date axis, tasks grouped by section, bars that show
  progress (tinted, solid when active, hatched when done), a dashed red
  border for critical tasks, and diamonds for milestones. Tasks can start
  after others and last days or weeks. Excluded days are noted, not
  applied.

## Status
- Mermaid `gantt` (roadmap, more diagram types): `mermaid::gantt` parser
  (dateFormat YYYY-MM-DD only, sections, crit/active/done/milestone,
  ids and `after`, d/w durations or end dates, civil date maths without a
  dependency, 200 tasks / 10 years; inclusiveEndDates, hours, unknown
  ids → source; tests) and `draw_gantt` (tick step chosen from measured
  label widths: days, weeks, months, years; section bands and rules,
  names cut at 35 % with the full name on hover, opaque bar colours
  tested at 3:1 in every theme, hatching for done, dashed error border
  for crit, no today line); summary messages. Screenshot-checked (dark).
  G1 designer review: approve with changes, all done.
