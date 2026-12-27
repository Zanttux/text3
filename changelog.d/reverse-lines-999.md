### Added
- Recipes can reverse the order of lines with the new `lines.reverse` step.
  Thanks to @NeonKern3l (#1036).

## Status
- Reverse lines recipe step (#999): `reverse_lines` in text3-tools next to
  `sort_lines`, keeping line ending style and final break; `lines.reverse`
  step in `recipe.rs` and listed in docs/SMART_TOOLS.md. Tests
  `reverse_lines_keeps_line_ending_style_and_final_break` and
  `reverse_lines_step`. No menu command, no UI strings, no new crates.
