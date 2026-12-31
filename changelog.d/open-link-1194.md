### Added
- Open a web or mail address from the text: Ctrl+click (Cmd+click on macOS), Tools › Open Link… or the right-click menu. Only `http://`, `https://` and `mailto:`; Text³ shows the whole address and asks first, and says where it leads when the address alone could be read otherwise (#1194).

### Security
- A web address that is not valid, in a Markdown preview, could open a file on this computer after the question about the link. Such addresses are now refused, and the question shows the address exactly as it is opened (#1194).

## Status
- Open Link (#1194): covered by headless tests only. Not tried in a real window on any platform: the pointer shape, how the key is reported there, the context menu's look and the handover to the browser or mail program.
