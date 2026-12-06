### Documentation
- The comparison with other editors (README, docs/PERFORMANCE.md) is measured again on macOS and Linux with the current code. Rows where Text³ is not first or second now say why, and each result shows how busy the machine was while it was measured.

## Status
- Editor comparison refreshed for macOS and Linux (#733), commit 998952d, same editors and versions as 2026-11-30 (Text³ 0.2.2 → 0.2.4). `editors.py` records the load average and wall-clock times of each workload; `report.py` lists rows ranked third or lower with a reason from `docs/performance/row-notes.json` (marked `*` on the scoreboard) and the load lines. Runs set aside under the load rule are kept in `bench/results/set-aside/`. New issues: #737, #738 (macOS typing), #740, #742, #743, #744 (Linux, no GPU), #741 (Linux typing regression since #521, bisected), #739 (website chart is the 2026-11-28 one). Windows waits for the owner's PC run.
