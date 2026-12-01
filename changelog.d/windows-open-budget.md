### Performance
- CI: Windows gets its own limit for opening a 10 MB file, like its other frame-bound workloads: GitHub's Windows runners paint in software at about 200 ms per frame.

## Status
- #300 (2026-12-01): renderer logging (#302) shows every Windows CI run uses wgpu on Direct3D 12 WARP ("Microsoft Basic Render Driver"), with ~200 ms frames already on 2026-11-29 (40495e5: frame_ms_p50 236 ms), so not a regression from #293. open-10mb shown_ms medians 213-251 ms sat at the shared 250 ms limit and failed main; Windows limit 450 ms (about 2x the median), decision in PR.
