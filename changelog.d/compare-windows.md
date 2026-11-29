### Performance
- Speed comparison on Windows with Notepad++ and Notepad
  (docs/BENCHMARKS.md): first window at the median Notepad++ 211 ms,
  Text³ 225 ms, Notepad 246 ms.

## Status
- #179 Windows comparison (2026-11-30): `scripts/bench/compare-windows.ps1`
  (EnumWindows polled every 1 ms; working set and private bytes of the
  window's process). Run in the Windows 11 ARM VM (no GPU driver, so Text³
  goes through the #268 fallback), 10 rounds; table in BENCHMARKS.md, data
  in bench/results/2026-11-30-compare-windows-vm.json. Follow-up: Text³
  private bytes 276 MiB under WARP (working set 63 MiB) not investigated.
  Comparisons now exist for macOS, Linux and Windows; #179 stays open for
  the CI history part already running (performance chart on the website).
