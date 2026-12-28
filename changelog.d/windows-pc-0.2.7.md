### Internal
- Editor comparison on the owner's Windows PC repeated with 0.2.7: a 100 MB
  file is ready in 309 ms (877 ms with 0.2.4), first of five editors (#306).
- `scripts/bench/windows-premain.ps1` measures what Windows does before
  Text³'s `main()` (#663).

## Status
- Windows PC, 0.2.7 (2026-12-28): start 293 ms (2nd of 5), 100 MB ready 309 ms
  (1st), memory with a small file 3rd (#327, #309). 196 ms pass before `main()`
  when started as from Explorer (#663). The time follows the size of the
  executable (about 5 ms per MiB); most likely the PC's antivirus reads the
  whole file at every start.
