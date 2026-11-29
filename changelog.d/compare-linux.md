### Performance
- Speed comparison on Linux with gedit, GNOME Text Editor, Mousepad, Geany
  and Kate (docs/BENCHMARKS.md): Text³ shows its window first (median
  183 ms); its memory under software rendering (189 MiB) is the second
  highest.

## Status
- #179 Linux comparison (2026-11-30): `scripts/bench/compare-linux.py`
  (X11, python3-xlib; spawn → first window naming the file, idle RSS of
  the editor's sessions incl. detaching ones like Kate, dpkg sizes). Run in
  the Ubuntu ARM VM under Xvfb, 10 rounds; table in BENCHMARKS.md, data in
  bench/results/2026-11-30-compare-linux-vm.json. Text³ idle RSS 189 MiB
  under llvmpipe: about 52 MB anonymous, the rest mostly shared Mesa
  (libLLVM) and Vulkan driver pages (smaps breakdown in BENCHMARKS.md). Windows
  comparison not run yet.
