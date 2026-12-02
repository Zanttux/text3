### Documentation
- A user wiki: install, getting started, every keyboard shortcut and
  the Notepad++ preset, settings, making your own theme (with a complete
  example), languages, Markdown, large files and logs, comparison and
  data files, spell check, troubleshooting, building from source,
  contributing and translating, and an FAQ. The pages are written in
  `docs/wiki`, and the GitHub wiki is updated from there.

## Status
- #358 wiki content (2026-12-02): 15 pages plus `_Sidebar.md` and
  `_Footer.md` in `docs/wiki`, wiki-style links. Settings placement
  follows #385 (Font and Font size under Appearance). Checks:
  `menu::wiki_check` compares the shortcut tables with the default and
  Notepad++ keymaps on the platform the tests run on (Windows and Linux
  column, or macOS column; CI covers all three) and requires every
  command with a shortcut to be listed; bold `Menu › Item` and
  `Settings › Section › Setting` paths must exist (menu tree, settings
  sections, `settings-*` labels that shell.rs uses); `[[links]]` must
  resolve and every page be in the sidebar; no previous name (D32).
  `themes::slot` replaces the parser's match (same behaviour), and the
  test-only `COLOUR_KEYS` lists its keys; tests load `docs/wiki/examples/harbour-night.theme`
  with the real parser and the themes folder, check the contrast rules
  the page recommends, that the page shows the file unchanged, that its
  key table equals `COLOUR_KEYS`, and that every `ini` snippet parses.
  Not checked: which section a setting sits in (moves between sections
  pass as long as the label exists), and prose outside bold paths and
  the shortcut tables. The PM copies the pages to text3.wiki.git.
