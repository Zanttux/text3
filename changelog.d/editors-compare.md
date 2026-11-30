### Performance
- New editor comparison that goes beyond start-up: opening 10 MB and
  100 MB files, typing and Page Down latency measured on screen, and
  memory with the file open. It runs against Sublime Text, Visual Studio
  Code, gedit, GNOME Text Editor, Mousepad, Geany and Kate on Linux, and
  Notepad++, Sublime Text, Visual Studio Code and Notepad on Windows,
  every week on GitHub's runners ("Editor comparison" workflow). Results
  in docs/PERFORMANCE.md: Text³ opens files fastest or second fastest on
  Linux and Windows; typing latency without a GPU is still behind the GTK
  editors and Notepad (#292).

## Status
- #290 editor comparison harness (2026-11-30): `scripts/bench/editors.py`,
  one script for Linux (X11: python3-xlib, XTEST) and Windows (ctypes:
  EnumWindows, SendInput, BitBlt). Workloads start, open-10mb, open-100mb
  (ready = last moment over 30 % of one CPU per 0.1 s before 1 s under
  5 %), type, type-10mb, pagedown-10mb (key → first screen change larger
  than the caret-blink noise floor, Typometer method). `--shots` saves the
  window after each key run, to check what the keys did. Workflow
  `.github/workflows/editors.yml`: weekly, manual, and on PRs touching
  the harness. Downloads checked: Notepad++ against its release SHA-256,
  VS Code against Microsoft's update-service SHA-256, Sublime Text from
  its signed apt repository (Linux) or a pinned SHA-256 of the portable
  build 4215 (Windows; no published checksum). VS Code and Sublime get
  fresh profiles with telemetry, updates and hot exit off.
  `scripts/bench/report.py` writes a section per platform from
  `kind: editors` results. Found on the way: the old compare-linux.py and
  compare-windows.ps1 wrote Text³'s settings without the header line, so
  Text³ showed its default-apps offer during those runs.
- #290 results (2026-11-30, Text³ cecd493, test VMs without GPU): Linux,
  8 editors: Text³ 1st in start (127 ms), 100 MB ready (0.52 s) and
  100 MB memory, 2nd in 10 MB ready; 6th in typing (10 ms against 5 ms)
  and Page Down, 5th in small-file memory (llvmpipe's libLLVM 57 MB).
  Windows, 4 editors: 2nd in start and open, 1st in 100 MB memory and
  10 MB typing, 3rd in small-file typing, 4th in Page Down. The harness
  takes the time at the grab (a full image diff had added ~12 ms to every
  latency). Old compare-linux.py and compare-windows.ps1 removed.
