### Added
- Syntax highlighting for Groovy: `.groovy` and `.gradle` files and files named `Jenkinsfile` open as Groovy.
  Thanks to @NeonKern3l (#1045).

## Status
- Groovy highlighting (#1001): table lexer in text3-language with keywords,
  comments, numbers, annotations and single, double and triple-quoted
  strings coloured, folding on braces. Slashy strings are not coloured, as
  they look like division. No new crates.
