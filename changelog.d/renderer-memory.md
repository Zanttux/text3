### Performance
- Windows without OpenGL 2.0: after the first start Text³ remembers that it
  needs the Direct3D renderer, so later starts skip the failed OpenGL
  attempt (window about 30 ms sooner in the test VM). An update checks
  OpenGL again.

## Status
- Remembered renderer fallback (2026-11-30): the #268 fallback cost about
  24 ms per start (median 216 vs 192 ms with `TEXT3_RENDERER=wgpu`, 11 runs
  each, Windows 11 ARM VM). The fallback now writes `renderer` ("wgpu
  <version>") in the settings folder before restarting; `renderer()` uses
  wgpu when it matches the running version and no `TEXT3_RENDERER` is set.
  Verified in the VM: file written on the first start, then one process per
  start, median 186 ms over 11 starts. Windows clippy clean.
