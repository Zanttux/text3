### Performance
- The Windows editor comparison keeps the keyboard on the editor it
  measures, reports a failed measurement instead of numbers when most
  keys never reach the screen, and shows where Text³'s own start-up time
  goes, with OpenGL and with wgpu (Direct3D).

## Status
- #306 Editor comparison on a real Windows PC (2026-12-01): typing and
  Page Down read ~285 ms for every editor with 80 % of keys missed: the
  harness, started from a terminal, could not take the foreground, so
  keys went to the terminal. `Win.prepare` now lifts the foreground lock
  with AttachThreadInput, `Win.key` refuses to type when another window
  has the keyboard (run fails: "another window took the keyboard"), and a
  run where more than half the keys changed nothing fails ("most keys not
  seen on screen"). Every Text³ run sets TEXT3_MEASURE_STARTUP; start
  rows gain the in-process marks (settings, window, first_frame...);
  `--text3-wgpu` (run-windows.ps1 passes it) adds "Text³ (wgpu)": the VM
  started in 294 ms with wgpu/WARP, the PC 661 ms with OpenGL. The
  same PC: start 661 ms (4th of 5), open 10 MB 352 ms (1st), 100 MB
  876 ms (2nd, Notepad++ 606 ms), start memory 92 MiB (3rd).
