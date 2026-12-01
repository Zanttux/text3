### Performance
- Paging and moving the pointer in a text or Markdown file take less
  work per frame: spell check keeps what it found on each line and
  checks only the lines that come into view, instead of every visible
  line again on every frame.

## Status
- #311 Page Down frame, first slice (2026-12-01): `spell_view` keeps the
  misspellings per line for each tab shown and its revision
  (`SpellLines`, cleared on an edit, a change to or from Markdown,
  Add/Ignore or a new engine; lines with a word left unchecked are not
  kept), so a frame reads and checks only lines new in view. Headless
  measurement `shell/frame_bench.rs` (whole window `ui`, both passes,
  plus tessellation, 1000 × 700 pt at 2×, the `pagedown-10mb` file;
  Apple M5, release): Page Down frame `ui` p50 / p95 0.63 / 0.80 →
  0.43 / 0.58 ms, pointer move 0.20 → 0.07 ms, typing 0.63 → 0.63 ms.
  Linux VM workloads (llvmpipe): pagedown-10mb `ui` 0.66 / 0.72 →
  0.47 / 0.53 ms, type-10mb 0.75 / 1.08 → 0.69 / 1.00 ms. The frame's
  own work is about 0.5 ms of the 20 ms key to screen on the M5; the
  rest is event delivery, presenting and compositing (next slice).
  Workload driver fix: its keys and text never reached the editor in a
  window without focus (Xvfb without a window manager, ssh sessions):
  the type and scroll workloads of CI's ubuntu and windows-11-arm jobs
  and of the Linux and Windows VM runs measured idle frames (`inserted`,
  `lines_moved` 0; macOS and windows-latest were real); it now marks its
  frames focused, and `workloads.py --check` fails a type, scroll or
  Page Down run that inserted or moved nothing. `pagedown-10mb` joins
  the CI `--quick` set; type, scroll and Page Down limits per OS are
  about 3x the first real CI medians (bench/budgets.json); Windows
  scroll and Page Down `ui` limits (30 / 24 ms) are set from the
  windows-latest runners with a fast adapter (11-16 ms frames), whose
  app time has a one-frame tail on main as well. Regression tests `frames_after_page_down_read_only_new_lines`
  and `only_lines_new_in_view_are_read_again`. docs/BENCHMARKS.md.
