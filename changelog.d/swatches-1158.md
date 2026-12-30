### Added
- A bar under colour values such as `#e5a13b`, `rgb(…)` and `hsl(…)` shows the colour, in CSS, HTML, XML and SVG, JavaScript, TypeScript, JSON, TOML and YAML files. Settings › View › **Show color swatches** turns it off (#1158).

## Status
- #1158: found by the text of the rows in view and up to 200 characters beside them. Not found: named colours, `var()`, colours on the further lines of a CSS value, and Sass and Less files, which have no language of their own here.
