## Large-selection undo (#1140)

Headless release benchmark on macOS arm64, 2026-12-30. The original text is
`"x\n"` repeated for each line; `lines::indent_lines` builds a single
transaction that inserts four spaces at each line start in descending order.
Timing includes applying the inverse
transaction and computing undo carets. One run per row; the 100,000-line
before run used the same example before the change. The 1,000,000-line
before run was stopped when it entered the known quadratic path.

| Workload | Before change | After change |
|---|---:|---:|
| Undo Indent, 100,000 lines | 1,389 ms | 13.5 ms |
| Undo Indent, 1,000,000 lines | — | 154 ms |

The mapping measurements compare `Transaction::map_pos` for each position
with `Document::map_since` on the same edited document in the after build:

| Workload | Individual mapping | Bulk mapping |
|---|---:|---:|
| 1,000 positions over 100,000 changes | 144 ms | 0.396 ms |
| 1,000 positions over 1,000,000 changes | 1,431 ms | 6.66 ms |

Both returned identical positions. Reproduce with
`cargo run --release --locked -p text3-core --example undo_large -- 1000000`.
No GUI run was made.
