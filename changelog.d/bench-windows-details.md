### Internal
- `scripts/bench/windows-details.ps1` measures on a Windows PC how long a start
  takes before `main()` (#663) and the working set by module with OpenGL and
  Direct3D 12 (#327).

## Status
- Windows: `scripts/bench/windows-details.ps1` collects the start-up split
  (#663) and the working set by module (#327) after `run-windows.ps1`. Tried
  in the Windows 11 Arm VM; the owner's PC run is pending.
