### Fixed
- Automake `Makefile.am` and configure `Makefile.in` files are indented with tabs, like other Makefiles.
- Convert Indentation to Spaces keeps a tab where it is drawn instead of shrinking it to the indentation width.
- View › Fold measures tabs at the width they are drawn, like the fold markers beside the lines.
- Undo or Redo of Convert Indentation updates the indentation shown in the status bar and used by the Tab key.

## Status
- Indentation follow-ups from #564 (#568). `text3_core::indent::needs_tabs` also takes `Makefile`/`makefile`/`GNUmakefile` with `.am` or `.in`. `text3_tools::convert_indentation(text, to_tabs, indent, tab)`: old tabs count to the next stop of the drawn width (`Shell::tab_width_of`), to-tabs still makes every `indent` columns one tab. Menu Fold passes `tab_width_of` like the gutter (was `settings.tab_width`). New `Document::last_edit`/`is_applied(id)` (history entry applied, undone or gone; undo ids are ascending, so a binary search); `Shell::indent_converts` keeps the Convert's entry per tab, and `tab_indent` guesses again when Undo/Redo crosses it (any path: menu, keys). G4: only leading whitespace changes; Undo restores every byte and Save writes them back (CRLF kept). Tests: `makefiles_need_tabs`, `indentation_converts_both_ways` (tab 8, indent 2), `edits_are_applied_undone_or_gone`, `convert_to_spaces_keeps_tabs_where_they_are_drawn`, `menu_fold_uses_the_drawn_tab_width`, `undo_over_convert_indentation_guesses_again`, `indentation_follows_the_file` (Makefile.am); the four app tests fail without the fixes.
