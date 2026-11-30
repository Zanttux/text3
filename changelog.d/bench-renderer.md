### Performance
- Workload results name the renderer and graphics adapter that drew the window, to explain CI runners that paint far slower than others.

## Status
- #300 step 1 (2026-12-01): `benchprobe::set_renderer` from the app creator (wgpu backend, adapter and device type, or OpenGL's renderer string); `workloads.py` prints it per workload. CI history: Windows open-10mb shown_ms is bimodal on the same commits (≈70 ms or ≈220 ms; slow runs also have ≈200 ms frames), so the 250 ms budget fails on slow runners.
