### Added
- **Edit › Lines › Join Lines** joins the selected lines, or the line and the next one, with one space at each seam. Tools › Sort & Clean Lines has **Sort Lines in Natural Order** (file2 before file10) and **Sort Lines Ignoring Case** (#1133).
- Tools › Convert Case has **Title Case**, **camelCase**, **PascalCase**, **snake_case**, **kebab-case** and **CONSTANT_CASE**, for every selection or the word at the cursor (#1134).

## Status
- #1133: `text3_core::lines::join_lines` (edit.join-lines, Mod+J only in the Notepad++ preset), `sort_lines_natural` and `sort_lines_ignoring_case` with recipe steps. Order of letters is by code point, so å, ä and ö follow z.
- #1134: `text3_tools::case`; the word splitting rules are in its module note and in the guide (Compare, JSON and XML).
