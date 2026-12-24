//! Syntax-aware folding: foldable line ranges from the Tree-sitter tree.

use std::ops::Range;
use std::sync::atomic::AtomicUsize;

use tree_sitter::{Node, Parser};

use crate::{HighlightError, Lang};

/// Node kinds that fold when they contain one of these.
const FOLDABLE: [&str; 26] = [
    "block",
    "body",
    "object",
    "array",
    "list",
    "class",
    "function",
    "method",
    "impl",
    "struct",
    "enum",
    "mod",
    "table",
    "element",
    "declaration_list",
    "field_declaration_list",
    "switch",
    "match",
    "statement_block",
    "compound_statement",
    "mapping",
    "sequence",
    "dictionary",
    "interface",
    "namespace",
    "comment",
];

fn foldable(lang: Lang, kind: &str) -> bool {
    // YAML block containers start on the line after their key; the
    // enclosing pair or item folds instead, on the key's line.
    if lang == Lang::Yaml && matches!(kind, "block_node" | "block_mapping" | "block_sequence") {
        return false;
    }
    // PowerShell wraps bodies in nodes that start after the header line
    // (`statement_list`, `script_block_body`, `hash_literal_body`); only
    // the constructs that start on their own line fold.
    if lang == Lang::PowerShell {
        return matches!(
            kind,
            "function_statement"
                | "class_statement"
                | "class_method_definition"
                | "enum_statement"
                | "statement_block"
                | "script_block_expression"
                | "hash_literal_expression"
                | "array_expression"
                | "param_block"
                | "named_block"
                | "switch_body"
                | "comment"
        );
    }
    // Kinds the shared list misses: INI sections, diff hunks, Makefile
    // rules and conditionals, CMake loops and conditions, R braces.
    let own: &[&str] = match lang {
        Lang::Ini => &["section"],
        Lang::Diff => &["hunk"],
        Lang::Makefile => &["rule", "conditional", "define_directive"],
        Lang::CMake => &["if_condition", "foreach_loop", "while_loop", "macro_def"],
        Lang::R => &["braced_expression"],
        _ => &[],
    };
    if own.contains(&kind) {
        return true;
    }
    // Markdown folds whole heading sections.
    if lang == Lang::Markdown && kind == "section" {
        return true;
    }
    FOLDABLE.iter().any(|k| kind.contains(k))
}

/// Fold ranges for a parsed `tree` of `source`. Each range is a fold:
/// `range.start` is the line the fold starts on (it stays visible) and
/// the hidden lines are `range.start + 1..range.end`. Sorted by start,
/// at most one fold per start line (the outermost).
pub(crate) fn collect(lang: Lang, root: Node<'_>, source: &[u8]) -> Vec<Range<usize>> {
    collect_with(lang, root, source, false, &[])
}

/// The start of each line of `source`, in a list made at its size at
/// once: for a large Markdown document it is made at every keystroke, and
/// growing it by doubling allocated 4 MiB a key in 2 MiB (#821). As
/// `u32`, half the size: Tree-sitter's offsets are `u32` too, and no text
/// above that is analysed (the editor's limit is far below).
fn line_starts(source: &[u8]) -> Vec<u32> {
    let mut starts = Vec::new();
    line_starts_into(source, &mut starts);
    starts
}

/// [`line_starts`] into `starts`, reusing its memory when large enough.
fn line_starts_into(source: &[u8], starts: &mut Vec<u32>) {
    starts.clear();
    let lines = 1 + source.iter().filter(|&&b| b == b'\n').count();
    if starts.capacity() < lines {
        starts.reserve_exact(lines);
    }
    starts.push(0);
    starts.extend(
        source
            .iter()
            .enumerate()
            .filter(|&(_, &b)| b == b'\n')
            .map(|(i, _)| u32::try_from(i + 1).unwrap_or(u32::MAX)),
    );
}

/// Line `l` of `source` without its line break and surrounding blanks.
fn trimmed_line<'a>(source: &'a [u8], starts: &[u32], l: usize) -> &'a [u8] {
    let s = starts.get(l).map_or(source.len(), |&s| s as usize);
    let e = starts.get(l + 1).map_or(source.len(), |&e| e as usize - 1);
    source.get(s..e).unwrap_or_default().trim_ascii()
}

/// The fold of a node from line `first` to line `last` (both shown), if
/// it hides a line: a closing line (`}`, `</…>`, a code fence, Ruby's and
/// Lua's `end`) stays visible, otherwise trailing blank lines do.
fn fold_of<'a>(
    lang: Lang,
    first: usize,
    last: usize,
    trimmed: impl Fn(usize) -> &'a [u8],
) -> Option<Range<usize>> {
    let end_hidden = hidden_end(lang, first, last, trimmed);
    (end_hidden > first + 1).then_some(first..end_hidden)
}

/// The first line [`fold_of`] leaves shown after the fold's start.
fn hidden_end<'a>(
    lang: Lang,
    first: usize,
    last: usize,
    trimmed: impl Fn(usize) -> &'a [u8],
) -> usize {
    let closing = {
        let t = trimmed(last);
        matches!(t.first(), Some(b'}' | b']' | b')'))
            || t.starts_with(b"</")
            || (lang == Lang::Markdown && (t.starts_with(b"```") || t.starts_with(b"~~~")))
            || (matches!(lang, Lang::Ruby | Lang::Lua)
                && t.starts_with(b"end")
                && !t
                    .get(3)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_'))
    };
    let mut end_hidden = if closing { last } else { last + 1 };
    if !closing {
        // Trailing blank lines stay visible, as with indentation.
        while end_hidden > first + 1 && trimmed(end_hidden - 1).is_empty() {
            end_hidden -= 1;
        }
    }
    end_hidden
}

/// Where the fold of a Markdown `node` of `source` ends, as [`collect`]
/// folds it (the first line shown after it), in the tree's lines, also
/// when it would hide no line: a block quote cut by the chunks of a large
/// document is folded from its parts (#760).
pub(crate) fn markdown_fold_end(node: Node<'_>, source: &[u8]) -> usize {
    let (start, end) = (node.start_position(), node.end_position());
    let last = if end.column == 0 && end.row > start.row {
        end.row - 1
    } else {
        end.row
    };
    // The node's lines only, counted from its first.
    let from = source[..node.start_byte().min(source.len())]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    let to = source[node.end_byte().min(source.len())..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(source.len(), |i| node.end_byte() + i);
    let lines = &source[from..to];
    let starts = line_starts(lines);
    let trimmed = |l: usize| trimmed_line(lines, &starts, l - start.row);
    hidden_end(Lang::Markdown, start.row, last, trimmed)
}

/// Whether `node` is a Markdown heading section at the top level: in the
/// document or in another such section, not in a list or quote (nor in
/// a section inside one, #647).
fn top_section(node: Node<'_>) -> bool {
    if node.kind() != "section" {
        return false;
    }
    let mut up = node.parent();
    while let Some(p) = up {
        match p.kind() {
            "document" => return true,
            "section" => up = p.parent(),
            _ => return false,
        }
    }
    false
}

/// [`collect`], leaving out Markdown's top-level heading sections with
/// `skip_sections` (#575: they are folded from the heading list, as they
/// reach over the chunks a large document is analysed in).
pub(crate) fn collect_with(
    lang: Lang,
    root: Node<'_>,
    source: &[u8],
    skip_sections: bool,
    skip: &[usize],
) -> Vec<Range<usize>> {
    let starts = line_starts(source);
    let trimmed = |l: usize| trimmed_line(source, &starts, l);

    let mut out: Vec<Range<usize>> = Vec::new();
    // Whether each node kind folds, decided once per kind.
    let mut kinds: Vec<Option<bool>> = vec![None; root.language().node_kind_count()];
    let mut cursor = root.walk();
    // The start rows of the cursor's ancestors: `TreeCursor::depth` and
    // `Node::parent` take time in proportion to the depth, and a syntax
    // error can nest a whole file 14 000 levels deep (3.8 s for the folds
    // of 1 MiB of JavaScript, #692).
    let mut above: Vec<usize> = Vec::new();
    'walk: loop {
        let node = cursor.node();
        let (start, end) = (node.start_position(), node.end_position());
        // A node ending right after a newline ends on the previous line.
        let last = if end.column == 0 && end.row > start.row {
            end.row - 1
        } else {
            end.row
        };
        // A Python or Lua block starts at its first statement; fold from
        // the header line (`def f():`, `if x then`, `else`) instead.
        let first = if matches!(lang, Lang::Python | Lang::Lua) && node.kind() == "block" {
            above.last().copied().unwrap_or(start.row)
        } else {
            start.row
        };
        // The root (a whole module or document) does not fold.
        let nested = !above.is_empty();
        if last > first
            && nested
            && node.is_named()
            && !(skip_sections && lang == Lang::Markdown && top_section(node))
            && !skip.contains(&node.id())
            && match kinds.get_mut(usize::from(node.kind_id())) {
                Some(Some(f)) => *f,
                Some(slot) => *slot.insert(foldable(lang, node.kind())),
                None => foldable(lang, node.kind()),
            }
            && let Some(f) = fold_of(lang, first, last, trimmed)
        {
            out.push(f);
        }
        // Single-line nodes cannot contain multi-line ones.
        if last > start.row && cursor.goto_first_child() {
            above.push(start.row);
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                continue 'walk;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
            above.pop();
        }
    }
    sort_folds(&mut out);
    out
}

/// Outermost first for each start line, then keep one per line.
pub(crate) fn sort_folds(out: &mut Vec<Range<usize>>) {
    // Unstable: ranges that compare equal are alike, and it needs no
    // buffer (a 0.7 MiB one a keystroke in 2 MiB of Markdown, #821).
    out.sort_unstable_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
    out.dedup_by_key(|r| r.start);
}

/// A Markdown heading level for sections before the first heading: any
/// heading ends them.
pub(crate) const NO_HEADING: u8 = 7;

/// A Markdown heading section at the top level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Heading {
    /// The line it starts on.
    pub row: usize,
    /// Its heading level ([`NO_HEADING`] for the section before the first
    /// heading).
    pub level: u8,
    /// Whether it starts after the line's start (an indented heading).
    pub indented: bool,
    /// Its last line, when it ends before the parsed text does (where a
    /// syntax error ends it, or a heading of the same or a higher level).
    pub last: Option<usize>,
}

/// Markdown's top-level heading sections in the text parsed as `root`, up
/// to byte `until`. Their extent follows from the levels: a section ends
/// where the next one of the same or a higher level starts (on the line
/// before, or on that line when the next one is indented), unless it is
/// seen to end earlier.
pub(crate) fn markdown_headings(root: Node<'_>, until: usize) -> Vec<Heading> {
    let mut out = Vec::new();
    let mut cursor = root.walk();
    'walk: loop {
        let node = cursor.node();
        if top_section(node) {
            let mut c = node.walk();
            let level = node
                .children(&mut c)
                .find(|h| h.kind() == "atx_heading")
                .and_then(|h| {
                    let mut m = h.walk();
                    let marker = h.children(&mut m).find(|k| k.kind().starts_with("atx_h"));
                    marker.and_then(|k| k.kind().as_bytes().get(5).map(|d| d - b'0'))
                })
                .unwrap_or(NO_HEADING);
            let (at, end) = (node.start_position(), node.end_position());
            out.push(Heading {
                row: at.row,
                level,
                indented: at.column > 0,
                last: (node.end_byte() < until).then_some(if end.column == 0 && end.row > at.row {
                    end.row - 1
                } else {
                    end.row
                }),
            });
        }
        // Sections are in the document and in sections only.
        if matches!(node.kind(), "document" | "section") && cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                continue 'walk;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
        }
    }
    out
}

/// The folds of Markdown's top-level heading sections in `source`, from
/// their [`markdown_headings`] (sorted by line), as [`collect`] folds the
/// section nodes; added to `out`. `starts` is for the line index, its
/// memory reused when large enough.
pub(crate) fn markdown_sections(
    headings: &[Heading],
    source: &[u8],
    out: &mut Vec<Range<usize>>,
    starts: &mut Vec<u32>,
) {
    line_starts_into(source, starts);
    let starts = &*starts;
    let trimmed = |l: usize| trimmed_line(source, starts, l);
    // Where the document ends: its last row and column.
    let end_row = starts.len() - 1;
    let end_col = source.len() - starts[end_row] as usize;
    for (i, h) in headings.iter().enumerate() {
        let first = h.row;
        let next = headings[i + 1..].iter().find(|n| n.level <= h.level);
        let last = match (h.last, next) {
            (Some(last), _) => last,
            (None, Some(n)) if n.row > first && !n.indented => n.row - 1,
            (None, Some(n)) => n.row,
            (None, None) if end_col == 0 && end_row > first => end_row - 1,
            (None, None) => end_row,
        };
        if last > first
            && let Some(f) = fold_of(Lang::Markdown, first, last, trimmed)
        {
            out.push(f);
        }
    }
}

/// Parse `source` and return its fold ranges (see [`crate::Highlighter::folds`]).
pub(crate) fn folds(
    parser: &mut Parser,
    language: &tree_sitter::Language,
    lang: Lang,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
) -> Result<Vec<Range<usize>>, HighlightError> {
    let tree = crate::incremental::parse(parser, language, source, &[], None, cancel)?
        .ok_or_else(|| HighlightError::Failed("parsing failed".into()))?;
    Ok(collect(lang, tree.root_node(), source))
}

#[cfg(test)]
mod tests {
    use crate::{Highlighter, Lang};

    /// Markdown's section folds from the heading list equal those of the
    /// section nodes (#575), whatever the levels, blank lines, fences,
    /// setext headings, quotes, lists and front matter.
    #[test]
    fn markdown_sections_from_headings_equal_the_section_nodes() {
        let texts = [
            "intro\n\n# A\n\ntext\n## B\n\nx\n# C\n",
            "# A\n\nt\n\n\n## B\nx\n\n### C\ny\n## D\n\n",
            "Title\n=====\n\nx\n\nSub\n---\ny\n",
            "---\nk: v\n---\n\n# A\n```\n# no\n```\n> # q\n> more\n- # l\n  - x\n",
            "# A\n```rust\nfn f() {}\n```\n## B\n\n\n",
            "## B\ntext\n# A\n#### D\nx\n### C\ny",
            "no headings\n\nat all\n",
            "#\n#\n\n# x\n",
            "- a\n # B\ntext\nmore\n# C\nx\n",
            "> # A\n>\n> ## I\n>\n> x\n\na\n\n# B\n",
            "- a\n  # B\ntext\nmore\n# C\nx\n",
            "- a\n   ## B\ntext\nmore\n## C\nx\n",
            "# A\n- a\n  - b\n # B\ntext\n\nmore\n# C\nx\n",
            "> q\n # B\ntext\nmore\n# C\n",
            "1. a\n # B\ntext\n\n## D\nx\n# C\nx\n",
        ];
        let (language, _) = Lang::Markdown.grammar().unwrap();
        let mut p = tree_sitter::Parser::new();
        p.set_language(&language).unwrap();
        for t in texts {
            let tree = p.parse(t, None).unwrap();
            let root = tree.root_node();
            let all = super::collect(Lang::Markdown, root, t.as_bytes());
            let mut parts = super::collect_with(Lang::Markdown, root, t.as_bytes(), true, &[]);
            super::markdown_sections(
                &super::markdown_headings(root, t.len()),
                t.as_bytes(),
                &mut parts,
                &mut Vec::new(),
            );
            super::sort_folds(&mut parts);
            assert_eq!(parts, all, "{t:?}");
        }
    }

    fn folds(lang: Lang, src: &str) -> Vec<std::ops::Range<usize>> {
        Highlighter::new()
            .folds(lang, src.as_bytes(), None)
            .unwrap()
    }

    #[test]
    fn rust_functions_and_nested_impl() {
        let src = "\
impl A {
    fn f() {
        x();
        y();
    }

    fn g() {}
}
fn h() {
    1
}
";
        // `}` lines stay visible; `fn g() {}` does not fold.
        assert_eq!(folds(Lang::Rust, src), vec![0..7, 1..4, 8..10]);
    }

    #[test]
    fn json_objects_and_arrays() {
        let src = "{\n  \"a\": [\n    1,\n    2\n  ],\n  \"b\": {\"c\": 1}\n}\n";
        assert_eq!(folds(Lang::Json, src), vec![0..6, 1..4]);
    }

    #[test]
    fn python_folds_from_the_header_line() {
        let src = "\
class A:
    def f(self):
        if x:
            a()
        else:
            b()

    def g(self):
        pass


y = 1
";
        // No closing line: hidden through the last line of the body,
        // blank lines after it stay visible.
        assert_eq!(folds(Lang::Python, src), vec![0..9, 1..6, 2..4, 4..6, 7..9]);
    }

    #[test]
    fn c_with_irregular_indentation() {
        let src = "\
int main(void)
{
if (x) {
return 1;
}
  return 0;
    }
";
        // Indentation sees no structure here; the syntax tree does.
        assert_eq!(folds(Lang::C, src), vec![0..6, 1..6, 2..4]);
    }

    #[test]
    fn one_fold_per_start_line_keeps_the_outermost() {
        // The object and the array both start on line 0.
        let src = "[{\n  \"a\": 1,\n  \"b\": 2\n}]\n";
        assert_eq!(folds(Lang::Json, src), vec![0..3]);
        let r = "fn f() {\n    a();\n    b();\n}\n";
        assert_eq!(folds(Lang::Rust, r), vec![0..3], "fn item and its block");
    }

    #[test]
    fn markup_comments_and_yaml() {
        let html = "<div>\n  <p>a</p>\n  <p>b</p>\n</div>\n";
        assert_eq!(folds(Lang::Html, html), vec![0..3]);
        let c = "/* a\n * b\n * c\n */\nint x;\n";
        assert_eq!(folds(Lang::C, c), vec![0..4]);
        let yaml = "a:\n  b: 1\n  c:\n    - 1\n    - 2\nd: 2\n";
        assert_eq!(folds(Lang::Yaml, yaml), vec![0..5, 2..5]);
    }

    #[test]
    fn lua_blocks_fold_from_the_header_and_keep_end_visible() {
        let src = "\
local t = {
  a = 1,
}
function f(x)
  if x then
    return 1
  end
  return 2
end
";
        assert_eq!(folds(Lang::Lua, src), vec![0..2, 3..8, 4..6]);
    }

    #[test]
    fn powershell_function_folds_on_its_name_line() {
        let src = "\
function Get-X {
  param($a)
  $h = @{
    k = 1
    j = 2
  }
  if ($a) {
    $h = @{
      k = 1
    }
  }
}
";
        // Not on `$h = @{`'s next line (the hash body) nor on the first
        // statement of the function body.
        assert_eq!(folds(Lang::PowerShell, src), vec![0..11, 2..5, 6..10, 7..9]);
    }

    #[test]
    fn php_classes_functions_and_arrays() {
        let src = "<?php\nclass A {\n  function f() {\n    return [\n      1,\n    ];\n  }\n}\n";
        assert_eq!(folds(Lang::Php, src), vec![1..7, 2..6, 3..5]);
    }

    #[test]
    fn markdown_sections_lists_and_fences() {
        let src = "\
# A

text

## B

- x
- y

```rust
fn f() {}
```

# C
end
";
        // Sections hide through their last line; blank lines before the
        // next heading stay visible, and so does a closing fence.
        assert_eq!(
            folds(Lang::Markdown, src),
            vec![0..12, 4..12, 6..8, 9..11, 13..15]
        );
    }

    #[test]
    fn every_language_survives_odd_input() {
        let mut h = Highlighter::new();
        for lang in Lang::ALL {
            for src in ["", "{{{{\n\"unterminated", "ä🙂\u{0}\n\u{FEFF}", "\r\n\r\n"] {
                assert!(h.folds(lang, src.as_bytes(), None).is_ok(), "{lang:?}");
            }
        }
    }
}
