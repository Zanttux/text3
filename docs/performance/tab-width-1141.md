# Tab width rendering, #1141

Headless release frame benchmark on macOS arm64, 2026-12-30. A generated
1 MiB tab-indented Rust file was scrolled with 100 Page Down frames and
100 pointer frames. The same ignored test was run from an archive of
the pre-change `HEAD` and from this worktree, with `tab_width = 8` and
the same build target. No GUI or GPU timing was used.

| Revision | Page Down median | Page Down p95 | Pointer median | Pointer p95 |
|---|---:|---:|---:|---:|
| Before, run 1 | 0.153 ms | 0.179 ms | 0.051 ms | 0.055 ms |
| Before, run 2 | 0.155 ms | 0.196 ms | 0.052 ms | 0.057 ms |
| After | 0.206 ms | 0.258 ms | 0.075 ms | 0.098 ms |

The after run is 33–35% slower for Page Down and 44–47% slower for pointer
frames by median. The remaining work is to reduce the cost of building and
adjusting tabbed galleys per visible row, then repeat this benchmark.
