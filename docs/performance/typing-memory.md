## Memory after typing in a large Markdown file (macOS, 2026-12-24)

Issue #821. Branch `perf/821-typing-rss` against main `317950b4`, both
release builds of the same tests, run alternately (main, branch, main, …)
in one session on the owner's Mac (Apple M-series, 10 cores, 24 GB).
`outline_memory` in `crates/text3-app/src/shell/preview_bench.rs`
(`TEXT3_OUTLINE_BENCH=0`: outline panel closed) opens 2 MiB of Markdown,
types 20 characters 150 ms apart and reads the process's resident size
(`ps`) before and after.

### Resident memory, after opening → after typing 20 characters

| Run set | main | branch |
|---|---|---|
| Idle machine, 8 alternating pairs (growth) | +8.4, +19.2, +9.3, +9.2, +9.3, +18.5, +11.2, +9.3 MiB (median +9.3) | +9.4, +9.4, +9.4, +9.0, +9.4, +7.9, +9.3, +9.4 MiB (median +9.4) |
| Eight busy loops (`yes`) on the other cores, 4 pairs | +15.3, +14.4, +14.9, +14.2 MiB | +8.6, +8.7, +9.4, +7.4 MiB |

Heap in use (`/usr/bin/heap`, all zones) is the same before and after on
both (24.1–24.2 MiB): the growth is freed memory that the allocator
keeps, not a leak.

What the branch changes: on main every key made the syntax worker build
and send a full copy of the document's colour spans (3.6 MiB as char
ranges), a fresh 2 MiB text copy, a line index (1.3 MiB), the fold list
three times (0.7 MiB each: list, sort buffer, the window's copy) and the
chunk lists (2 × 0.4 MiB). macOS keeps such freed blocks resident,
most likely in its per-core caches: the busier the machine, the more
stayed (+8 to +19 MiB). The branch sends only the changed spans
(`SpanPatch`), leaves out unchanged folds, and reuses the text, fold,
line-index and chunk-list buffers between keys (freed after 2 s idle).
Result: the growth no longer depends on how busy the machine is; it is
+7.4 to +9.4 MiB in every run.

Not reached by this branch (reached later, see 2026-12-26 below): the
issue's goal of about 10 % (+6.6 MiB). The remaining
+9 MiB is present on main's best runs too, so it does not come from the
per-key copies this branch removes. `malloc_zone_pressure_relief` was
tried and returned 0 bytes with no change in resident size, so it is not
used.

### Typing cost per key (syntax worker, `bench_one_char_edit`)

Five alternating runs each, median of the per-run medians, release. Each
variant asks as the window does (main: full spans; branch: patch against
the spans it holds).

| File | main edit / after a pause | branch edit / after a pause |
|---|---|---|
| Rust 1 MiB | 10.91 / 11.69 ms | 10.17 / 11.16 ms |
| JSON 512 KiB | 3.05 / 4.24 ms | 2.79 / 3.82 ms |
| Markdown 512 KiB | 4.83 / 5.09 ms | 4.57 / 4.84 ms |
| Markdown 2 MiB | 7.12 / 7.61 ms | 6.35 / 6.69 ms |
| HTML 512 KiB | 2.29 / 3.05 ms | 2.03 / 2.55 ms |
| PHP 512 KiB | 5.85 / 6.87 ms | 5.58 / 6.61 ms |

No CPU regression per key; every row is slightly faster.

## Second part: room in the text buffers (macOS, 2026-12-26)

Branch `auto/821` against main `3dc0f83a`, same test, method and Mac,
release builds run alternately. Other programs were running (load average
about 3 to 5 before the runs).

A trace of every allocation from 100 kB up during the 20 keys accounted
for the remaining +9 MiB:

- The worker's first two text copies (2 MiB each: the kept one and the
  next key's) were made at the text's exact size, so keys 2 and 3 each
  grew one into a new block. The branch makes them with 1/64 of room (32
  KiB, pages not touched until used), so typing grows neither.
- What stays: the second text copy (2.0 MiB), the second fold, line and
  chunk lists (2.2 MiB) and the window's new folds when a heading changes
  (0.7 MiB).

| Run set | main (growth) | branch (growth) |
|---|---|---|
| First 4 pairs | +9.4, +7.6, +7.7, +8.1 MiB | +4.5, +2.5, +3.7, +3.7 MiB |
| Next 8 pairs | +9.2, +9.1, +8.2, +8.1, +9.3, +9.0, +7.7, +8.6 MiB | +3.5, +3.9, +4.0, +4.5, +3.1, +4.8, +5.1, +4.4 MiB |
| Eight busy loops (`yes`), 4 pairs | +7.5, +7.1, +8.7, +7.0 MiB | +4.8, +4.7, +4.0, +4.7 MiB |

Resident memory after opening was 63.7–66.7 MiB on main and
63.5–66.8 MiB on the branch; after typing 72.6–74.2 and 68.2–70.4 MiB.
The largest growth on the branch is 8 % of the size after opening: the
issue's goal of about 10 % is met in every run.

Typing cost per key (`bench_one_char_edit`), five alternating runs each,
median of the per-run medians. Pairs 4 and 5 were disturbed by other load
on the Mac (up to 3x slower on both sides); they are included.

| File | main | branch |
|---|---|---|
| Rust 1 MiB | 13.37 ms | 11.28 ms |
| JSON 512 KiB | 3.49 ms | 3.26 ms |
| Markdown 512 KiB | 5.40 ms | 5.04 ms |
| Markdown 2 MiB | 7.06 ms | 7.12 ms |
| HTML 512 KiB | 2.96 ms | 3.03 ms |
| PHP 512 KiB | 7.14 ms | 6.79 ms |

No CPU regression per key: the differences are within the noise of these
runs.
