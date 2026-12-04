### Fixed
- The status bar's language menu opens with the tab's current language in view, also when it is far down the list.

## Status
- Language menu scroll (#481): on the menu's first shown frame its list's scroll offset centres the current language, with the same `palette::centred_offset` the Choose Syntax Language… list uses (#479). Test `the_language_menu_opens_on_the_current_language` fails without it.
