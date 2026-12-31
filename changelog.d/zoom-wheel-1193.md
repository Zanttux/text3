### Added
- Zoom with `Ctrl` (macOS: `Cmd`) and the mouse wheel, and on macOS with a trackpad pinch: the same steps and limits as View › Zoom, over the editor, the log viewer and the Markdown preview, and the line under the pointer stays where it is (#1193).

## Status
- #1193: zoom with the wheel and a pinch is tested only with egui input events, headless. Not tried with a real mouse or trackpad or in the running app, on Windows or Linux, and start-up, typing and zoom frame times were not measured. A pinch reaches the app on macOS only (winit 0.30 has no pinch event on Windows or Linux).
