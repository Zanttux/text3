### Fixed
- Linux: the Match system theme follows the desktop's light, dark and high contrast settings, also while Text³ runs. It was always dark. Desktops that report no preference, such as GNOME with the Light style, or those that are dark only through a GTK theme, now get light where Text³ was dark. To keep it dark, choose Dark in Settings › Appearance › Theme.

## Status
- Linux theme (#1239): Match system reads the settings portal on a background thread and draws the first frame from the values of the last session. Not yet tried on a real Linux desktop (#1215): GNOME and KDE on Wayland and X11, live switching, high contrast, the X11 title bar, a portal restart, a session without a portal, Orca.
