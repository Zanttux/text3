### Performance
- Smaller downloads and program file (macOS 46 → 41 MB), with the same features, languages and translations, and no slower.

## Status
- Binary size (2026-12-01, #310, D39): fat LTO, dependencies at opt-level "z" except the hot paths (kept at 3 with the application crate, whose level the whole-program pass uses), wgpu with one backend per platform (fallback checked at run time: Vulkan/lavapipe in the Linux VM, Direct3D 12/WARP in the Windows VM). Breakdown and every profile tried in docs/PERFORMANCE.md "Binary size" (`docs/performance/binary-size.md`, included by `scripts/bench/report.py`). Hot paths within ±2 % in a headless benchmark on the M5; budgets in bench/budgets.json lowered to 53 MB binary, 15 MB download. Not reached: the issue's 20 % (Tree-sitter parse tables are 24 of 46 MB). Clean release build 64 → 103 s on the M5.
