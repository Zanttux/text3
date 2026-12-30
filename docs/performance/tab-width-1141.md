# Tab width rendering, #1141 and #1167

Headless release frames on macOS arm64, 2026-12-31, `tab_width = 8`: the
ignored test `tab_indented_frame_times`, run in turn with the same test on
main (5c3acb49). No GUI or GPU timing was used. Medians of two runs each:

The first read of a 100 MB line takes 0.08 to 0.1 s, once.

| Case | Main | This change |
|---|---:|---:|
| 1 MB tab-indented file, Page Down | 0.149, 0.186 ms | 0.156, 0.157 ms |
| 1 MB tab-indented file, pointer move | 0.051, 0.062 ms | 0.053, 0.053 ms |
| 10 MB line with tabs, pointer move | 0.027, 0.027 ms | 0.028, 0.027 ms |
| 10 MB line with tabs, typing | 0.759, 0.770 ms | 0.787, 0.790 ms |

- A row keeps the layout egui made; its tabs are moved once and the result
  is kept while the row is in view (`tabstops.rs`). Changing the layout of
  every row in each frame cost 33 to 47 % more.
- The columns of a very long line are read once and follow the edits
  (`text3_core::columns`). Reading the line again at each key took 25 ms.
