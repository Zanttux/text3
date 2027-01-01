### Fixed
- Linux: the Open, Save As and folder dialogs shown through the desktop portal belong to the Text³ window. They stay above it instead of ending up behind it.

## Status
- #1238 (first part): file dialogs through the desktop portal get the editor's window as their parent. Seen under X11 (Xvfb, openbox, the GTK portal): the dialog is transient for the window and modal. Not tried on Wayland or a GNOME desktop; rfd gives zenity, used only without a portal, no parent. Still open: the window does not answer while a dialog is open.
