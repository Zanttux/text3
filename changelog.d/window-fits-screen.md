### Fixed
- Windows: the first window opens fully on small or scaled screens (1024×768, or 1366×768 at 150 %): it moves inside the screen's work area (not under the taskbar), and gets smaller only when moving is not enough. Larger screens are unchanged.

## Status
- First window on small screens (2026-12-01, #342): Windows only. On the first frame (window still hidden) the window is moved inside its monitor's work area (`text3_platform::work_area`: MonitorFromRect + GetMonitorInfoW rcWork, any taskbar edge, any monitor) and shrunk only if it does not fit (never below 360×240); pure function `text3_app::screenfit::fit` with unit tests. macOS and Linux unchanged (their window managers place the window). Verification: the rcWork version is not verified in a VM (Windows Arm VM clippy clean; its GUI run was not repeated); the earlier monitor-size estimate version was verified in the Windows 11 Arm VM at 1024×768, 100 % (four cascaded windows all inside the 1024×720 work area).
