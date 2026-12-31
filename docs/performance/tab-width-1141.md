# Tab width rendering, #1141 and #1167

Headless release frames on macOS arm64, 2026-12-31, `tab_width = 8`: the
ignored test `tab_indented_frame_times`, run in turn with the same test on
main. No GUI or GPU timing was used. Each number is the median of one run.

| Case | Main, 4 runs (ms) | This change, last 2 runs (ms) |
|---|---|---|
| 1 MB tab-indented file, Page Down | 0.164 0.151 0.153 0.152 | 0.162 0.153 |
| 1 MB tab-indented file, pointer move | 0.051 0.051 0.052 0.051 | 0.052 0.052 |
| 10 MB line with tabs, pointer move | 0.027 0.026 0.028 0.027 | 0.028 0.028 |
| 10 MB line with tabs, typing | 0.774 0.759 0.767 0.761 | 0.798 0.792 |
| 200 lines of 1 MB with tabs, Page Down | 0.239 0.243 0.220 0.243 | 0.654 0.657 |
| 200 lines of 1 MB with tabs, pointer move | 0.060 0.061 0.054 0.061 | 0.088 0.088 |

- Ordinary files with tabs cost the same within the spread of the runs,
  typing in a 10 MB line about 4 % more.
- A window full of lines over 4,096 characters, without word wrap, costs
  more than on main: their columns were taken for their characters before.
  The first 8,192 characters of each new line are read, whatever its length.
- A row keeps the layout egui made; its tabs are moved once and the result
  is kept while the row is in view (`tabstops.rs`), also in the comparison,
  which was not measured. Changing every row in each frame cost 33 to 47 %
  more.
- The columns of a very long line are read as far as they are needed and
  follow the edits (`text3_core::columns`). Reading a 10 MB line again at
  each key took 25 ms. Going to the end of a 100 MB line reads it once,
  0.08 to 0.1 s.
