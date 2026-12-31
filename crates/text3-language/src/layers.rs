//! Language layers: a document's syntax tree plus one tree per injected
//! language (JavaScript in `<script>`, the inline grammar and fenced code
//! in Markdown, the HTML around PHP), kept between edits.
//!
//! The layers and their highlights follow `tree_sitter_highlight`: the
//! same injection rules (`injection.combined`, `injection.include-children`,
//! the included ranges of each layer) and the same merging of highlight
//! events from all layers, so inner layers override outer ones within
//! their ranges. Unlike `tree_sitter_highlight`, the layers are kept: after
//! an edit, a layer is parsed again only when the edit or a change of its
//! ranges reaches it, injections are looked for again only where the
//! enclosing layer changed, and the highlights can be computed for one
//! region of the document.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tree_sitter::{
    InputEdit, Node, Parser, Point, Query, QueryCursor, Range as TsRange, StreamingIterator, Tree,
};
use tree_sitter_highlight::HighlightConfiguration;

use crate::{HighlightError, Highlighter, Lang, MARKDOWN_INLINE, NAMES, STYLES, Span, Style};

/// How many ancestors of a changed node are highlighted again with it, as
/// a margin: highlight patterns also look at a node's parent (a
/// function's name, a key in a pair). Changes of the parent itself show
/// up in Tree-sitter's changed ranges.
const CONTEXT: usize = 1;

/// An injected layer without injections of its own spanning at most this
/// many bytes keeps no syntax tree between analyses: it is parsed again,
/// from scratch, when an edit reaches it or its highlights are needed. A
/// Markdown document has such a layer per paragraph, heading and list
/// item (the inline grammar), and their trees took 114 MiB of 2 MiB of
/// Markdown (#576); parsing one again takes microseconds.
const DROP_TREE_MAX: usize = 4096;

/// Check the cancellation flag every this many query captures or matches.
const CANCEL_INTERVAL: usize = 100;

/// The grammar a layer is parsed with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Grammar {
    Lang(Lang),
    /// Markdown's inline grammar, injected into its block grammar.
    MdInline,
}

/// A grammar with its highlight configuration and what layered analysis
/// needs from its queries.
pub(crate) struct LangConfig {
    /// The highlight query (injection patterns first, combined ones
    /// disabled), as `tree_sitter_highlight` builds it.
    pub(crate) hc: HighlightConfiguration,
    styles: Vec<Option<Style>>,
    /// Patterns of `hc.query` before this index are injections.
    injection_patterns: usize,
    injections: Option<Injections>,
    /// The node kinds that highlight patterns with a text predicate name.
    text_kinds: TextKinds,
}

/// The node kinds named in the highlight patterns of a grammar that test
/// a node's text (`#eq?`, `#match?`, `#any-of?`, …). An edit inside nodes
/// of other kinds cannot change what those patterns match, only the
/// tree's structure can (#685).
#[derive(Default)]
struct TextKinds {
    /// A pattern with a text predicate has a wildcard node (`(_)`, `_`):
    /// every kind counts.
    any: bool,
    kinds: HashSet<String>,
}

impl TextKinds {
    /// From the patterns' sources; supertypes stand for their subtypes.
    fn from_patterns<'a>(
        language: &tree_sitter::Language,
        patterns: impl Iterator<Item = &'a str>,
    ) -> Self {
        let mut out = Self::default();
        for pattern in patterns {
            let (texts, kinds) = pattern_kinds(pattern);
            if !texts {
                continue;
            }
            for kind in kinds {
                if kind == "_" {
                    out.any = true;
                    continue;
                }
                let id = language.id_for_node_kind(&kind, true);
                if id != 0 && language.node_kind_is_supertype(id) {
                    for &sub in language.subtypes_for_supertype(id) {
                        if let Some(name) = language.node_kind_for_id(sub) {
                            out.kinds.insert(name.to_owned());
                        }
                    }
                }
                out.kinds.insert(kind);
            }
        }
        out
    }

    fn contains(&self, kind: &str) -> bool {
        self.any || self.kinds.contains(kind)
    }

    fn is_empty(&self) -> bool {
        !self.any && self.kinds.is_empty()
    }
}

/// Whether a query pattern has a text predicate, and the node kinds it
/// names (named `(kind …)`, anonymous `"kind"`, `_` for a wildcard).
fn pattern_kinds(pattern: &str) -> (bool, Vec<String>) {
    let b = pattern.as_bytes();
    let mut kinds = Vec::new();
    let mut texts = false;
    // For each open parenthesis: whether it opens a predicate.
    let mut stack: Vec<bool> = Vec::new();
    let word = |from: usize| {
        let mut end = from;
        while end < b.len()
            && (b[end].is_ascii_alphanumeric()
                || matches!(b[end], b'_' | b'-' | b'.' | b'?' | b'!'))
        {
            end += 1;
        }
        end
    };
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                let start = i + 1;
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                if !stack.contains(&true) {
                    let raw = pattern.get(start..i.min(b.len())).unwrap_or_default();
                    kinds.push(raw.replace("\\\"", "\"").replace("\\\\", "\\"));
                }
            }
            b'(' => {
                let mut j = i + 1;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if b.get(j) == Some(&b'#') {
                    let end = word(j + 1);
                    let name = &pattern[j + 1..end];
                    texts |= name.ends_with('?') && !matches!(name, "is?" | "is-not?");
                    stack.push(true);
                    i = end;
                    continue;
                }
                stack.push(false);
                let end = word(j);
                if end > j && !stack[..stack.len() - 1].contains(&true) {
                    kinds.push(pattern[j..end].to_owned());
                }
                i = end;
                continue;
            }
            b')' => {
                stack.pop();
            }
            b'@' => {
                i = word(i + 1);
                continue;
            }
            b'_' if !stack.contains(&true) => {
                let end = word(i);
                if end == i + 1 {
                    kinds.push("_".into());
                }
                i = end;
                continue;
            }
            c if c.is_ascii_alphanumeric() => {
                // A field name (`name:`), a negated field or a word in a
                // predicate.
                i = word(i);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    (texts, kinds)
}

/// The injection query of a grammar.
struct Injections {
    query: Query,
    content: Option<u32>,
    language: Option<u32>,
    patterns: Vec<InjectionPattern>,
}

struct InjectionPattern {
    combined: bool,
    include_children: bool,
    /// The language when no node names it.
    fallback: Fallback,
    /// How far the content node is below the pattern's root node (`None`:
    /// unknown, the whole tree counts as the root).
    depth: Option<usize>,
}

enum Fallback {
    None,
    Name(String),
    /// `injection.self`
    Own,
    /// `injection.parent`
    Parent,
}

impl LangConfig {
    pub(crate) fn load(grammar: Grammar) -> Option<Self> {
        let (language, name, highlights, injections): (_, _, Cow<'static, str>, &str) =
            match grammar {
                Grammar::Lang(lang) => {
                    let (language, query) = lang.grammar()?;
                    (language, lang.name(), query, lang.injections_query())
                }
                Grammar::MdInline => (
                    crate::packed::markdown_inline()?,
                    MARKDOWN_INLINE,
                    tree_sitter_md::HIGHLIGHT_QUERY_INLINE.into(),
                    crate::MARKDOWN_INLINE_INJECTIONS.as_str(),
                ),
            };
        let mut hc =
            HighlightConfiguration::new(language.clone(), name, &highlights, injections, "")
                .ok()?;
        hc.configure(&NAMES);
        let styles = style_map(hc.query.capture_names());
        let injection_patterns = (0..hc.query.pattern_count())
            .filter(|&i| hc.query.start_byte_for_pattern(i) < injections.len())
            .count();
        // `HighlightConfiguration` puts the injection query (and an empty
        // locals query) before the highlights.
        let text_kinds = TextKinds::from_patterns(
            &language,
            (injection_patterns..hc.query.pattern_count()).filter_map(|i| {
                let at = |b: usize| b.checked_sub(injections.len());
                highlights.get(
                    at(hc.query.start_byte_for_pattern(i))?..at(hc.query.end_byte_for_pattern(i))?,
                )
            }),
        );
        let injections = if injections.trim().is_empty() {
            None
        } else {
            let query = Query::new(&language, injections).ok()?;
            let patterns = (0..query.pattern_count())
                .map(|i| {
                    let source = injections
                        .get(query.start_byte_for_pattern(i)..query.end_byte_for_pattern(i))
                        .unwrap_or_default();
                    let mut p = InjectionPattern {
                        combined: false,
                        include_children: false,
                        fallback: Fallback::None,
                        depth: content_depth(source),
                    };
                    for prop in query.property_settings(i) {
                        let unset = matches!(p.fallback, Fallback::None);
                        match prop.key.as_ref() {
                            "injection.combined" => p.combined = true,
                            "injection.include-children" => p.include_children = true,
                            "injection.language" if unset => {
                                if let Some(v) = &prop.value {
                                    p.fallback = Fallback::Name(v.to_string());
                                }
                            }
                            "injection.self" if unset => p.fallback = Fallback::Own,
                            "injection.parent" if unset => p.fallback = Fallback::Parent,
                            _ => {}
                        }
                    }
                    p
                })
                .collect();
            Some(Injections {
                content: query.capture_index_for_name("injection.content"),
                language: query.capture_index_for_name("injection.language"),
                query,
                patterns,
            })
        };
        Some(Self {
            hc,
            styles,
            injection_patterns,
            injections,
            text_kinds,
        })
    }
}

/// Styles for a query's capture names, chosen like
/// `HighlightConfiguration::configure` does for [`NAMES`]: the longest
/// recognised name whose every part is among the capture's parts.
pub(crate) fn style_map(capture_names: &[&str]) -> Vec<Option<Style>> {
    capture_names
        .iter()
        .map(|capture| {
            let parts: Vec<&str> = capture.split('.').collect();
            let mut best: Option<usize> = None;
            let mut best_len = 0;
            for (i, name) in NAMES.iter().enumerate() {
                let mut len = 0;
                let mut all = true;
                for part in name.split('.') {
                    len += 1;
                    if !parts.contains(&part) {
                        all = false;
                        break;
                    }
                }
                if all && len > best_len {
                    best = Some(i);
                    best_len = len;
                }
            }
            best.and_then(|i| STYLES.get(i).copied())
        })
        .collect()
}

/// How many nodes deep the `@injection.content` capture of one query
/// pattern is below the pattern's root node, from the pattern's source
/// (`((inline) @injection.content …)` is 0, `(fenced_code_block …
/// (code_fence_content) @injection.content)` is 1). `None` when the
/// pattern is not understood.
fn content_depth(pattern: &str) -> Option<usize> {
    #[derive(PartialEq)]
    enum Paren {
        Node,
        Group,
        Predicate,
    }
    let b = pattern.as_bytes();
    let mut stack: Vec<Paren> = Vec::new();
    // The depth of a node whose `)` was the previous token.
    let mut closed: Option<usize> = None;
    let mut found = None;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                closed = None;
            }
            b'(' => {
                let next = b[i + 1..].iter().find(|c| !c.is_ascii_whitespace());
                stack.push(match next {
                    Some(b'#') => Paren::Predicate,
                    Some(c) if c.is_ascii_alphanumeric() || *c == b'_' => Paren::Node,
                    _ => Paren::Group,
                });
                closed = None;
            }
            b')' => {
                let kind = stack.pop()?;
                let depth = stack.iter().filter(|p| **p == Paren::Node).count();
                closed = (kind == Paren::Node).then_some(depth);
            }
            b'@' => {
                let start = i + 1;
                let mut end = start;
                while end < b.len()
                    && (b[end].is_ascii_alphanumeric() || matches!(b[end], b'.' | b'_' | b'-'))
                {
                    end += 1;
                }
                let in_predicate = stack.contains(&Paren::Predicate);
                if !in_predicate && &pattern[start..end] == "injection.content" {
                    found = Some(closed?);
                }
                i = end;
                continue;
            }
            c if c.is_ascii_whitespace() => {}
            _ => closed = None,
        }
        i += 1;
    }
    found
}

/// A layer: one grammar parsed over some ranges of the document.
#[derive(Clone)]
pub(crate) struct Layer {
    config: Arc<LangConfig>,
    grammar: Grammar,
    /// Included ranges, in document coordinates; the whole document for
    /// the top layer.
    ranges: Vec<TsRange>,
    /// `None` for a small injected layer between analyses (see
    /// [`DROP_TREE_MAX`]); always there for the top layer.
    pub(crate) tree: Option<Tree>,
    /// Where `ranges[0]` starts in the tree's coordinates. Layers after an
    /// edit are shifted without editing their trees; a tree is brought up
    /// to date when it is used again.
    anchor: (usize, Point),
    /// Injections that are not combined, sorted by content.
    injections: Vec<Injection>,
    /// One per combined injection pattern.
    combined: Vec<Combined>,
    /// Whether the tree has a syntax error, as of its last parse (kept
    /// when the tree is dropped).
    error: bool,
    /// Whether a tree of this layer had a syntax error since the layer
    /// was last parsed from scratch. After the error is fixed, Tree-sitter
    /// can keep what its error recovery built where a fresh parse differs
    /// (#626: Diff and Tsx node bounds and comment placement),
    /// so such a tree is not trusted until it is parsed from scratch.
    errored: bool,
    /// Whether the tree was updated from an older one (an incremental
    /// parse) since the layer was last parsed from scratch; such a tree
    /// can differ from a fresh parse (#594).
    incremental: bool,
    /// Parsed over a window around an edit only, not all of `ranges` of
    /// the document's parse (`Ctx::window`): its tree covers just that,
    /// so it is parsed from scratch when it is parsed again.
    partial: bool,
}

#[derive(Clone)]
struct Injection {
    pattern: usize,
    /// The pattern's root node: a change inside it can change the match.
    root: Range<usize>,
    content: Range<usize>,
    layer: Box<Layer>,
}

/// The matches of one combined pattern, parsed together as one layer.
#[derive(Clone)]
struct Combined {
    pattern: usize,
    /// Sorted by content node.
    nodes: Vec<CombinedNode>,
    layer: Option<Box<Layer>>,
}

#[derive(Clone)]
struct CombinedNode {
    root: Range<usize>,
    language: Option<String>,
    node: TsRange,
    /// The node's children, left out of the layer unless the pattern
    /// includes them.
    children: Vec<TsRange>,
}

/// `ranges` cut to `window` (line-aligned, so a range is cut at line
/// starts and ends only, or kept whole), with the points of the cuts.
fn clip_ranges(source: &[u8], ranges: &[TsRange], window: &Range<usize>) -> Vec<TsRange> {
    let mut out = Vec::new();
    for r in ranges {
        let start = r.start_byte.max(window.start);
        let end = r.end_byte.min(window.end);
        if start >= end {
            continue;
        }
        let at = |b: usize, from: (usize, Point)| {
            if b == from.0 {
                return from.1;
            }
            let part = &source[from.0..b];
            let rows = part.iter().filter(|&&c| c == b'\n').count();
            match part.iter().rposition(|&c| c == b'\n') {
                Some(i) => Point::new(from.1.row + rows, part.len() - i - 1),
                None => Point::new(from.1.row, from.1.column + part.len()),
            }
        };
        let from = (r.start_byte, r.start_point);
        let start_point = at(start, from);
        let end_point = at(end, (start, start_point));
        out.push(TsRange {
            start_byte: start,
            end_byte: end,
            start_point,
            end_point,
        });
    }
    out
}

/// The whole document, as the top layer's range.
pub(crate) const FULL: TsRange = TsRange {
    start_byte: 0,
    end_byte: usize::MAX,
    start_point: Point { row: 0, column: 0 },
    end_point: Point {
        row: usize::MAX,
        column: usize::MAX,
    },
};

fn hull(ranges: &[TsRange]) -> Range<usize> {
    match (ranges.first(), ranges.last()) {
        (Some(a), Some(b)) => a.start_byte..b.end_byte,
        _ => 0..0,
    }
}

/// Whether two ranges overlap or touch.
fn touches(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start <= b.end && b.start <= a.end
}

/// A position of the text before `e` in the text after it. Positions
/// inside the replaced text go to its end (or, with `start`, its start).
fn map_byte(b: usize, e: &InputEdit, start: bool) -> usize {
    if b == usize::MAX {
        b
    } else if b >= e.old_end_byte {
        b - e.old_end_byte + e.new_end_byte
    } else if b > e.start_byte {
        if start { e.start_byte } else { e.new_end_byte }
    } else {
        b
    }
}

/// `r` of the text before `e` in the text after it, covering whatever
/// replaced the part of `r` that `e` touched.
fn map_range(r: &Range<usize>, e: &InputEdit) -> Range<usize> {
    map_byte(r.start, e, true)..map_byte(r.end, e, false)
}

fn shift_point(b: usize, p: Point, e: &InputEdit) -> (usize, Point) {
    if b == usize::MAX {
        (b, p)
    } else if b >= e.old_end_byte {
        let (old, new) = (e.old_end_position, e.new_end_position);
        let row = (p.row + new.row).saturating_sub(old.row);
        let column = if p.row == old.row {
            (p.column + new.column).saturating_sub(old.column)
        } else {
            p.column
        };
        (b - e.old_end_byte + e.new_end_byte, Point::new(row, column))
    } else if b > e.start_byte {
        (e.new_end_byte, e.new_end_position)
    } else {
        (b, p)
    }
}

fn shift_ts_range(r: &TsRange, e: &InputEdit) -> TsRange {
    let (start_byte, start_point) = shift_point(r.start_byte, r.start_point, e);
    let (end_byte, end_point) = shift_point(r.end_byte, r.end_point, e);
    TsRange {
        start_byte,
        end_byte,
        start_point,
        end_point,
    }
}

/// Shift a layer that `e` does not touch (it is before or after it).
fn shift_layer(layer: &mut Layer, e: &InputEdit) {
    if hull(&layer.ranges).end <= e.start_byte {
        return;
    }
    for r in &mut layer.ranges {
        *r = shift_ts_range(r, e);
    }
    for i in &mut layer.injections {
        shift_injection(i, e);
    }
    for c in &mut layer.combined {
        for n in &mut c.nodes {
            shift_node(n, e);
        }
        if let Some(l) = &mut c.layer {
            shift_layer(l, e);
        }
    }
}

fn shift_injection(i: &mut Injection, e: &InputEdit) {
    if i.root.end <= e.start_byte {
        return;
    }
    i.root = map_range(&i.root, e);
    i.content = map_range(&i.content, e);
    shift_layer(&mut i.layer, e);
}

fn shift_node(n: &mut CombinedNode, e: &InputEdit) {
    if n.root.end <= e.start_byte {
        return;
    }
    n.root = map_range(&n.root, e);
    n.node = shift_ts_range(&n.node, e);
    for c in &mut n.children {
        *c = shift_ts_range(c, e);
    }
}

/// Drop the spare capacity of a layer's lists and of everything injected
/// into it, after a from-scratch analysis whose layers are kept until the
/// next edit: a Markdown document has a layer per paragraph, most with one
/// range, and the spare room of the grown lists was 11 MiB of 2 MiB of
/// Markdown (#570). Not done on edits, which build only a few layers.
pub(crate) fn shrink(layer: &mut Layer) {
    layer.ranges.shrink_to_fit();
    layer.injections.shrink_to_fit();
    for i in &mut layer.injections {
        shrink(&mut i.layer);
    }
    for c in &mut layer.combined {
        c.nodes.shrink_to_fit();
        if let Some(l) = &mut c.layer {
            shrink(l);
        }
    }
}

/// Bring a layer's tree to the coordinates of its ranges.
fn normalize(layer: &mut Layer) {
    let Some(first) = layer.ranges.first() else {
        return;
    };
    let now = (first.start_byte, first.start_point);
    if layer.anchor != now {
        // Everything before the layer was replaced: only the padding
        // before the tree's first token changes.
        let Some(tree) = &mut layer.tree else {
            layer.anchor = now;
            return;
        };
        tree.edit(&InputEdit {
            start_byte: 0,
            old_end_byte: layer.anchor.0,
            new_end_byte: now.0,
            start_position: Point::new(0, 0),
            old_end_position: layer.anchor.1,
            new_end_position: now.1,
        });
        layer.anchor = now;
    }
}

/// The ranges `nodes` cover within `parent`, leaving out each node's
/// `children` (a port of `tree_sitter_highlight`'s `intersect_ranges`).
fn intersect_ranges(parent: &[TsRange], nodes: &[(TsRange, &[TsRange])]) -> Vec<TsRange> {
    let mut result = Vec::new();
    let mut parents = parent.iter();
    let Some(mut parent_range) = parents.next() else {
        return result;
    };
    for (node, children) in nodes {
        let mut preceding = TsRange {
            start_byte: 0,
            start_point: Point::new(0, 0),
            end_byte: node.start_byte,
            end_point: node.start_point,
        };
        let following = TsRange {
            start_byte: node.end_byte,
            start_point: node.end_point,
            end_byte: usize::MAX,
            end_point: Point::new(usize::MAX, usize::MAX),
        };
        for excluded in children.iter().copied().chain(std::iter::once(following)) {
            let mut range = TsRange {
                start_byte: preceding.end_byte,
                start_point: preceding.end_point,
                end_byte: excluded.start_byte,
                end_point: excluded.start_point,
            };
            preceding = excluded;
            if range.end_byte < parent_range.start_byte {
                continue;
            }
            while parent_range.start_byte <= range.end_byte {
                if parent_range.end_byte > range.start_byte {
                    if range.start_byte < parent_range.start_byte {
                        range.start_byte = parent_range.start_byte;
                        range.start_point = parent_range.start_point;
                    }
                    if parent_range.end_byte < range.end_byte {
                        if range.start_byte < parent_range.end_byte {
                            result.push(TsRange {
                                start_byte: range.start_byte,
                                start_point: range.start_point,
                                end_byte: parent_range.end_byte,
                                end_point: parent_range.end_point,
                            });
                        }
                        range.start_byte = parent_range.end_byte;
                        range.start_point = parent_range.end_point;
                    } else {
                        if range.start_byte < range.end_byte {
                            result.push(range);
                        }
                        break;
                    }
                }
                match parents.next() {
                    Some(next) => parent_range = next,
                    None => return result,
                }
            }
        }
    }
    result
}

/// Where two range lists differ: from the first differing range to the
/// last.
fn ranges_diff(a: &[TsRange], b: &[TsRange]) -> Option<Range<usize>> {
    let first = a.iter().zip(b).position(|(x, y)| x != y);
    let first = match first {
        Some(i) => i,
        None if a.len() == b.len() => return None,
        None => a.len().min(b.len()),
    };
    let tail = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(a.len().min(b.len()) - first)
        .take_while(|(x, y)| x == y)
        .count();
    let (a, b) = (&a[first..a.len() - tail], &b[first..b.len() - tail]);
    let start = a
        .first()
        .map_or(usize::MAX, |r| r.start_byte)
        .min(b.first().map_or(usize::MAX, |r| r.start_byte));
    let end = a
        .last()
        .map_or(0, |r| r.end_byte)
        .max(b.last().map_or(0, |r| r.end_byte));
    (start <= end).then_some(start..end)
}

/// Line-aligned `range` of `text`: from the start of its first line
/// through the end of its last (including the line break).
pub(crate) fn whole_lines(text: &[u8], range: Range<usize>) -> Range<usize> {
    let end = range.end.min(text.len());
    let start = range.start.min(end);
    let start = text[..start]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    let end = text[end..]
        .iter()
        .position(|&b| b == b'\n')
        .map_or(text.len(), |i| end + i + 1);
    start..end
}

/// `spot` widened to the node there and [`CONTEXT`] ancestors (not the
/// whole tree).
/// Also the first and last children of the node covering `spot` that
/// overlap it: a spot reaching over several statements is covered by the
/// root, and a pattern rooted at one of those statements (R's
/// `lhs: (identifier) @function … rhs: (function_definition)`, the name
/// before the spot) can change with it (#626).
fn widen(tree: &Tree, spot: Range<usize>, len: usize) -> Range<usize> {
    let root = tree.root_node();
    let end = spot.end.min(len);
    let start = spot.start.min(end);
    let Some(mut node) = root.descendant_for_byte_range(start, end) else {
        return start..end;
    };
    let mut out = start..end;
    {
        let mut walk = node.walk();
        for child in node.children(&mut walk) {
            if child.start_byte() <= end && child.end_byte() >= start {
                out.start = out.start.min(child.start_byte());
                out.end = out.end.max(child.end_byte().min(len));
            }
        }
    }
    if node == root {
        return out;
    }
    for _ in 0..CONTEXT {
        match node.parent() {
            Some(p) if p != root => node = p,
            _ => break,
        }
    }
    out.start.min(node.start_byte())..out.end.max(node.end_byte().min(len))
}

/// A tree nested deeper than this is compared with the one before an
/// edit by [`cover_changes`], not by Tree-sitter: its changed ranges take
/// time with the depth of both trees. A syntax error can nest the rest of
/// a file in one chain (an open `(` before 1 MiB of JavaScript functions
/// in one function: 14 000 levels, 10–43 s a key, #692); real code is
/// rarely 100 deep.
pub(crate) const DEEP: usize = 1000;

/// The byte ranges (of the new text) where `old`, edited to match it, and
/// `new` differ in structure: Tree-sitter's changed ranges, or for a tree
/// deeper than `deep` ([`DEEP`]) one range from [`cover_changes`]. That
/// one is not exact but a superset, coarser than Tree-sitter's: it holds
/// every place whose ancestors differ, and may hold more (all the
/// differing children of one node, nodes the parser made again that are
/// larger than [`SMALL`]). Highlighting more than changed is only slower.
fn changed_ranges(old: &Tree, new: &Tree, edit: &Range<usize>, deep: usize) -> Vec<Range<usize>> {
    if deeper_than(old, deep) || deeper_than(new, deep) {
        return cover_changes(old, new, edit).into_iter().collect();
    }
    old.changed_ranges(new)
        .map(|r| r.start_byte..r.end_byte)
        .collect()
}

/// Whether `tree` is nested deeper than `depth` along the path through
/// the middle of each node, where a chain of nested nodes that holds most
/// of a file lies. Stops at `depth`; a few dozen steps in ordinary code.
pub(crate) fn deeper_than(tree: &Tree, depth: usize) -> bool {
    let mut cursor = tree.walk();
    for _ in 0..=depth {
        let n = cursor.node();
        let middle = n.start_byte() + n.byte_range().len() / 2;
        if cursor.goto_first_child_for_byte(middle).is_none() {
            return false;
        }
    }
    true
}

/// Subtrees up to this many bytes that the parser made again are
/// compared node by node in [`cover_changes`].
const SMALL: usize = 256;

/// Whether two subtrees have the same nodes: kinds, fields and places.
fn same_nodes(a: Node<'_>, b: Node<'_>) -> bool {
    let (mut x, mut y) = (a.walk(), b.walk());
    loop {
        let (m, n) = (x.node(), y.node());
        if m.kind_id() != n.kind_id()
            || m.byte_range() != n.byte_range()
            || x.field_id() != y.field_id()
            || m.child_count() != n.child_count()
        {
            return false;
        }
        if x.goto_first_child() {
            y.goto_first_child();
            continue;
        }
        loop {
            if x.goto_next_sibling() {
                y.goto_next_sibling();
                break;
            }
            if !x.goto_parent() {
                return true;
            }
            y.goto_parent();
        }
    }
}

/// A byte range covering everywhere `old` (edited) and `new` differ in
/// structure, or `None` where they do not, found by comparing nodes from
/// the roots down: subtrees Tree-sitter reused are the same node (same
/// id) in both trees. Below a node of the same kind whose children differ
/// only in one child, at the same place and with the same field, the
/// difference is looked for in that child; otherwise the differing
/// children are the range. Time in proportion to the depth and the
/// children on the way, unlike Tree-sitter's changed ranges (#692).
pub(crate) fn cover_changes(old: &Tree, new: &Tree, edit: &Range<usize>) -> Option<Range<usize>> {
    /// A node's children with their fields.
    fn children<'t>(n: Node<'t>) -> Vec<(Node<'t>, Option<&'t str>)> {
        let mut c = n.walk();
        let mut out = Vec::new();
        if c.goto_first_child() {
            loop {
                out.push((c.node(), c.field_name()));
                if !c.goto_next_sibling() {
                    break;
                }
            }
        }
        out
    }
    // Where the nodes on the way down begin or end elsewhere.
    let mut moved: Option<Range<usize>> = None;
    let join = |acc: Option<Range<usize>>, r: Range<usize>| {
        Some(acc.map_or(r.clone(), |a| a.start.min(r.start)..a.end.max(r.end)))
    };
    let (mut a, mut b) = (old.root_node(), new.root_node());
    loop {
        if a.id() == b.id() && a.byte_range() == b.byte_range() {
            return moved;
        }
        let whole = a.start_byte().min(b.start_byte())..a.end_byte().max(b.end_byte());
        if a.kind_id() != b.kind_id() {
            return join(moved, whole);
        }
        // Inside the edit, every node's text is new anyway: a name typed
        // at its end is not a change of structure.
        let outside = |r: &Range<usize>| r.start < edit.start || r.end > edit.end;
        for (x, y) in [
            (a.start_byte(), b.start_byte()),
            (a.end_byte(), b.end_byte()),
        ] {
            let r = x.min(y)..x.max(y);
            if x != y && outside(&r) {
                moved = join(moved, r);
            }
        }
        let (ca, cb) = (children(a), children(b));
        // The same subtree, or a small one away from the edit with the
        // same nodes (the parser makes new ones after an edit).
        let same = |x: &(Node<'_>, Option<&str>), y: &(Node<'_>, Option<&str>)| {
            let (m, n) = (x.0, y.0);
            m.byte_range() == n.byte_range()
                && x.1 == y.1
                && (m.id() == n.id()
                    || (n.byte_range().len() <= SMALL
                        && !touches(&n.byte_range(), edit)
                        && same_nodes(m, n)))
        };
        let prefix = ca.iter().zip(&cb).take_while(|(x, y)| same(x, y)).count();
        let rest = ca.len().min(cb.len()) - prefix;
        let suffix = ca
            .iter()
            .rev()
            .zip(cb.iter().rev())
            .take(rest)
            .take_while(|(x, y)| same(x, y))
            .count();
        let (ma, mb) = (
            &ca[prefix..ca.len() - suffix],
            &cb[prefix..cb.len() - suffix],
        );
        match (ma, mb) {
            // A token the edit changed, of the same kind: only its text,
            // as Tree-sitter sees it.
            ([], []) if a.child_count() == 0 && b.child_count() == 0 => return moved,
            // Same children, other node (another production): all of it.
            ([], []) => return join(moved, whole),
            ([x], [y]) if x.1 == y.1 => (a, b) = (x.0, y.0),
            _ => {
                return ma
                    .iter()
                    .chain(mb)
                    .map(|(n, _)| n.byte_range())
                    .fold(moved, join);
            }
        }
    }
}

/// Whether a highlight pattern of `config` that tests a node's text can
/// see the `edit` (of the new text) in `tree`: a node touching it is of a
/// kind such a pattern names ([`TextKinds`]). Otherwise an edit that does
/// not change the tree's structure changes none of its highlights, and a
/// layer without structural changes highlights as before (#685).
fn text_sensitive(config: &LangConfig, tree: &Tree, edit: &Range<usize>) -> bool {
    let kinds = &config.text_kinds;
    if kinds.is_empty() {
        return false;
    }
    let mut cursor = tree.walk();
    loop {
        // The nodes touching the edit, depth first.
        if kinds.contains(cursor.node().kind()) {
            return true;
        }
        let into = cursor
            .goto_first_child_for_byte(edit.start.saturating_sub(1))
            .is_some()
            && cursor.node().start_byte() <= edit.end;
        if into {
            continue;
        }
        loop {
            // Later siblings start later still: past the edit, go up.
            let moved = cursor.goto_next_sibling();
            if moved && cursor.node().start_byte() <= edit.end {
                break;
            }
            if !cursor.goto_parent() {
                return false;
            }
        }
    }
}

fn cancelled(cancel: Option<&AtomicUsize>) -> bool {
    cancel.is_some_and(|c| c.load(Ordering::Acquire) != 0)
}

/// The ancestor `depth` levels above `node`, or the root when unknown.
fn ancestor(node: Node<'_>, depth: Option<usize>) -> Node<'_> {
    let Some(depth) = depth else {
        let mut n = node;
        while let Some(p) = n.parent() {
            n = p;
        }
        return n;
    };
    let mut n = node;
    for _ in 0..depth {
        match n.parent() {
            Some(p) => n = p,
            None => break,
        }
    }
    n
}

/// A non-combined injection found by the query, before its layer exists.
struct Found {
    pattern: usize,
    root: Range<usize>,
    content: Range<usize>,
    language: String,
    ranges: Vec<TsRange>,
}

/// Building and updating layers for one document version.
pub(crate) struct Ctx<'a> {
    pub(crate) hl: &'a mut Highlighter,
    pub(crate) source: &'a [u8],
    pub(crate) cancel: Option<&'a AtomicUsize>,
    /// The top layer's language name (`injection.parent`).
    pub(crate) host_name: &'static str,
    /// Byte ranges (of the new text) whose highlights may have changed.
    pub(crate) spots: Vec<Range<usize>>,
    /// The layers ([`Layer::key`]) whose highlights may have changed
    /// beyond the [`Self::spots`]: their structure or ranges changed,
    /// they are new, or a pattern tests text the edit changed. The
    /// highlights of every other layer are those of before the edit,
    /// shifted, however far a highlighted node reaches (#685).
    pub(crate) changed: HashSet<LayerKey>,
    /// In a text an update highlights only around the edit (#693): how far
    /// each way ([`crate::incremental::AROUND`]). A huge Markdown inline
    /// layer is then parsed only that far, twice over ([`Layer::partial`]).
    pub(crate) window: Option<usize>,
    /// A layer was parsed over a window only: the colours outside it are
    /// those of before the edit, until the analysis is settled.
    pub(crate) partial: bool,
}

/// A layer's grammar and where it starts, which tell the layers of one
/// document version apart (two that share them are both taken as
/// changed, which is safe).
pub(crate) type LayerKey = (Grammar, usize);

impl Layer {
    fn key(&self) -> LayerKey {
        (self.grammar, hull(&self.ranges).start)
    }
}

impl Ctx<'_> {
    fn parse(
        &mut self,
        config: &LangConfig,
        ranges: &[TsRange],
        old: Option<&Tree>,
    ) -> Result<Option<Tree>, HighlightError> {
        if cancelled(self.cancel) {
            return Err(HighlightError::Cancelled);
        }
        crate::incremental::parse(
            &mut self.hl.parser,
            &config.hc.language,
            self.source,
            ranges,
            old,
            self.cancel,
        )
    }

    /// Parse a layer and, recursively, everything injected into it.
    /// `None` when Tree-sitter refuses the ranges.
    pub(crate) fn build(
        &mut self,
        config: Arc<LangConfig>,
        grammar: Grammar,
        ranges: Vec<TsRange>,
    ) -> Result<Option<Layer>, HighlightError> {
        self.build_in(config, grammar, ranges, None)
    }

    /// [`Self::build`], looking for injections in `region` only when given.
    fn build_in(
        &mut self,
        config: Arc<LangConfig>,
        grammar: Grammar,
        ranges: Vec<TsRange>,
        region: Option<Range<usize>>,
    ) -> Result<Option<Layer>, HighlightError> {
        let top = ranges.first() == Some(&FULL);
        let Some(tree) = self.parse(&config, if top { &[] } else { &ranges }, None)? else {
            return Ok(None);
        };
        self.layer_of(config, grammar, ranges, tree, region)
            .map(Some)
    }

    /// The layer of `tree`, parsed from scratch over `ranges`, with
    /// everything injected into it (in `region` only when given).
    fn layer_of(
        &mut self,
        config: Arc<LangConfig>,
        grammar: Grammar,
        ranges: Vec<TsRange>,
        tree: Tree,
        region: Option<Range<usize>>,
    ) -> Result<Layer, HighlightError> {
        let combined = config
            .injections
            .iter()
            .flat_map(|i| i.patterns.iter().enumerate())
            .filter(|(_, p)| p.combined)
            .map(|(pattern, _)| Combined {
                pattern,
                nodes: Vec::new(),
                layer: None,
            })
            .collect();
        let anchor = ranges
            .first()
            .map_or((0, Point::new(0, 0)), |r| (r.start_byte, r.start_point));
        let mut layer = Layer {
            config,
            grammar,
            ranges,
            error: tree.root_node().has_error(),
            errored: tree.root_node().has_error(),
            incremental: false,
            partial: false,
            tree: Some(tree),
            anchor,
            injections: Vec::new(),
            combined,
        };
        self.refresh(&mut layer, region, None)?;
        Ok(layer)
    }

    /// The top layer of `lang`, parsed from scratch.
    pub(crate) fn build_top(&mut self, lang: Lang) -> Result<Layer, HighlightError> {
        let grammar = Grammar::Lang(lang);
        let config = self.hl.config(grammar).ok_or_else(|| {
            HighlightError::Failed(format!("{} query did not compile", lang.name()))
        })?;
        self.build(config, grammar, vec![FULL])?
            .ok_or_else(|| HighlightError::Failed("parsing failed".into()))
    }

    /// Update the top layer after `edit`: parse it again reusing the old
    /// tree, then update what is injected where it changed.
    pub(crate) fn update_top(
        &mut self,
        layer: &mut Layer,
        edit: &InputEdit,
    ) -> Result<(), HighlightError> {
        let Some(old) = &mut layer.tree else {
            return Err(HighlightError::Failed("no syntax tree".into()));
        };
        old.edit(edit);
        let config = layer.config.clone();
        let tree = self
            .parse(&config, &[], Some(old))?
            .ok_or_else(|| HighlightError::Failed("parsing failed".into()))?;
        let len = self.source.len();
        let mut changed = edit.start_byte..edit.new_end_byte;
        // Only a pattern testing the text can see an edit that leaves the
        // structure as it was: then the nodes around it are highlighted
        // again, otherwise only its lines (1 MiB of `<script>` or fenced
        // code, one leaf of the outer grammar, took 150 ms a key, #685).
        let mut structural = text_sensitive(&config, &tree, &changed);
        self.spots.push(if structural {
            widen(&tree, changed.clone(), len)
        } else {
            changed.clone()
        });
        // `cover_changes` gives nothing for an edit only inside a token
        // in a deep tree, so that stays not structural there too (#692).
        let edited = changed.clone();
        for r in changed_ranges(old, &tree, &edited, self.hl.deep) {
            structural = true;
            changed.start = changed.start.min(r.start);
            changed.end = changed.end.max(r.end);
            self.spots.push(widen(&tree, r, len));
        }
        if structural {
            self.changed.insert(layer.key());
        }
        layer.error = tree.root_node().has_error();
        layer.errored |= layer.error;
        layer.tree = Some(tree);
        let region = whole_lines(self.source, changed);
        self.refresh(layer, Some(region), Some(edit))
    }

    /// Update a layer that existed before `edit` for its new `ranges`:
    /// shift it when nothing reaches it, otherwise parse it again
    /// (incrementally) and update what is injected into it.
    fn reparse(
        &mut self,
        mut layer: Layer,
        ranges: Vec<TsRange>,
        edit: &InputEdit,
    ) -> Result<Option<Layer>, HighlightError> {
        let old_hull = hull(&layer.ranges);
        let touched = edit.start_byte <= old_hull.end && edit.old_end_byte >= old_hull.start;
        let shifted: Vec<TsRange> = layer
            .ranges
            .iter()
            .map(|r| shift_ts_range(r, edit))
            .collect();
        if !touched && shifted == ranges {
            shift_layer(&mut layer, edit);
            return Ok(Some(layer));
        }
        let config = layer.config.clone();
        if let Some(l) = self.reparse_window(&mut layer, &ranges, edit)? {
            return Ok(Some(l));
        }
        normalize(&mut layer);
        // A layer without a tree (see `DROP_TREE_MAX`) is parsed from
        // scratch, as is one whose tree covers only a window.
        let old = layer.tree.take().map(|mut t| {
            t.edit(edit);
            t
        });
        let old = old.filter(|_| !layer.partial);
        let Some(tree) = self.parse(&config, &ranges, old.as_ref())? else {
            self.spots.push(map_range(&old_hull, edit));
            return Ok(None);
        };
        let len = self.source.len();
        let edited = edit.start_byte..edit.new_end_byte;
        // Whether the highlights may change beyond the spots (see
        // `update_top`).
        let mut structural = false;
        let mut region: Option<Range<usize>> = None;
        let mut add = |r: Range<usize>| {
            region = Some(match region.take() {
                Some(g) => g.start.min(r.start)..g.end.max(r.end),
                None => r,
            });
        };
        if touched {
            // The injections reaching over the edit change, even when it is
            // in a gap between the layer's ranges.
            add(edited.clone());
            if ranges
                .iter()
                .chain(&shifted)
                .any(|r| touches(&(r.start_byte..r.end_byte), &edited))
            {
                if text_sensitive(&config, &tree, &edited) {
                    structural = true;
                    self.spots.push(widen(&tree, edited.clone(), len));
                } else {
                    self.spots.push(edited.clone());
                }
            }
        }
        match &old {
            Some(old) => {
                for r in changed_ranges(old, &tree, &edited, self.hl.deep) {
                    structural = true;
                    let r = r.start..r.end.min(len);
                    add(r.clone());
                    self.spots.push(widen(&tree, r, len));
                }
            }
            // Parsed from scratch: anything in it may have changed.
            None => {
                structural = true;
                let h = hull(&ranges);
                let h = h.start.min(len)..h.end.min(len);
                add(h.clone());
                self.spots.push(h);
            }
        }
        if let Some(d) = ranges_diff(&shifted, &ranges) {
            structural = true;
            let d = d.start..d.end.min(len);
            add(d.clone());
            self.spots.push(d);
        }
        layer.anchor = ranges
            .first()
            .map_or((0, Point::new(0, 0)), |r| (r.start_byte, r.start_point));
        layer.error = tree.root_node().has_error();
        layer.errored = layer.error || (old.is_some() && layer.errored);
        layer.incremental = old.is_some();
        layer.partial = false;
        layer.tree = Some(tree);
        layer.ranges = ranges;
        if structural {
            self.changed.insert(layer.key());
        }
        let region = region.unwrap_or(edited.start..edited.start);
        let region = whole_lines(self.source, region);
        self.refresh(&mut layer, Some(region), Some(edit))?;
        Ok(Some(layer))
    }

    /// A huge Markdown inline layer after a small edit, parsed over a
    /// window around the edit only (twice [`Ctx::window`] each way, in
    /// whole lines), not over all its `ranges`: a paragraph of 2 MiB took
    /// 580 ms a key, as Tree-sitter reuses nothing of the old tree in
    /// 130 000 children (#760). Highlights are those of the window around
    /// the edit (the cap of [`crate::incremental`]); the rest keeps its
    /// earlier colours, and the update counts as capped ([`Ctx::partial`])
    /// until the analysis is settled. `None` (nothing done) when the layer
    /// is not that, or the window would cover all of it: a paragraph that
    /// is one huge line cannot be cut (windows are whole lines), so it is
    /// parsed whole as before. A window layer is parsed from scratch at the
    /// next edit too (`Layer::partial`, cleared only by that reparse, not
    /// by settling), so an edit larger than the window parses all of it.
    fn reparse_window(
        &mut self,
        layer: &mut Layer,
        ranges: &[TsRange],
        edit: &InputEdit,
    ) -> Result<Option<Layer>, HighlightError> {
        let Some(around) = self.window else {
            return Ok(None);
        };
        let whole = hull(ranges);
        let small = |n: usize| n <= around;
        if layer.grammar != Grammar::MdInline
            || whole.len() <= 4 * around
            || !small(edit.new_end_byte - edit.start_byte)
            || !small(edit.old_end_byte - edit.start_byte)
        {
            return Ok(None);
        }
        let source = self.source;
        let highlight = crate::incremental::cap_around(source, edit, around);
        let parse = crate::incremental::cap_around(source, edit, 2 * around);
        let clipped = clip_ranges(source, ranges, &parse);
        if clipped.is_empty() || hull(&clipped) == whole {
            return Ok(None);
        }
        let config = layer.config.clone();
        let Some(tree) = self.parse(&config, &clipped, None)? else {
            return Ok(None);
        };
        let mut layer = Layer {
            config,
            grammar: layer.grammar,
            anchor: clipped
                .first()
                .map_or((0, Point::new(0, 0)), |r| (r.start_byte, r.start_point)),
            ranges: clipped,
            error: tree.root_node().has_error(),
            errored: tree.root_node().has_error(),
            incremental: true,
            partial: true,
            tree: Some(tree),
            injections: Vec::new(),
            combined: Vec::new(),
        };
        layer.ranges.shrink_to_fit();
        self.spots.push(highlight.clone());
        self.changed.insert(layer.key());
        self.partial = true;
        // What is injected (inline HTML) only where it is highlighted.
        self.refresh(&mut layer, Some(highlight), Some(edit))?;
        Ok(Some(layer))
    }

    /// Update the injections of `layer` (its tree already parsed): with a
    /// `region` and the `edit`, keep (shifted) those whose pattern root
    /// is outside the region and look for injections again inside it;
    /// without, look in the whole tree.
    fn refresh(
        &mut self,
        layer: &mut Layer,
        region: Option<Range<usize>>,
        edit: Option<&InputEdit>,
    ) -> Result<(), HighlightError> {
        let config = layer.config.clone();
        let Some(inj) = config.injections.as_ref() else {
            return Ok(());
        };
        // Called right after the layer is parsed; it has a tree.
        debug_assert!(layer.tree.is_some(), "refresh of a layer without a tree");
        let Some(tree) = layer.tree.clone() else {
            return Ok(());
        };
        let top = layer.ranges.first() == Some(&FULL);
        // Keep or drop what was injected before.
        let keep = |root: &Range<usize>| match (edit, &region) {
            (Some(e), Some(h)) => !touches(&map_range(root, e), h),
            _ => true,
        };
        let mut kept: Vec<Injection> = Vec::with_capacity(layer.injections.len());
        let mut dropped: Vec<Injection> = Vec::new();
        for mut i in std::mem::take(&mut layer.injections) {
            if keep(&i.root) {
                if let Some(e) = edit {
                    shift_injection(&mut i, e);
                }
                kept.push(i);
            } else {
                dropped.push(i);
            }
        }
        let mut combined_changed = vec![false; layer.combined.len()];
        for (c, changed) in layer.combined.iter_mut().zip(&mut combined_changed) {
            let nodes = std::mem::take(&mut c.nodes);
            for mut n in nodes {
                if keep(&n.root) {
                    if let Some(e) = edit {
                        shift_node(&mut n, e);
                    }
                    c.nodes.push(n);
                } else {
                    *changed = true;
                }
            }
        }
        // Look for injections.
        let mut found: Vec<Found> = Vec::new();
        let mut found_combined: Vec<(usize, CombinedNode)> = Vec::new();
        {
            let cursor = &mut self.hl.cursor;
            match &region {
                Some(h) => cursor.set_byte_range(h.start.saturating_sub(1)..h.end + 1),
                None => cursor.set_byte_range(0..usize::MAX),
            };
            let own = config.hc.language_name.as_str();
            let mut matches = cursor.matches(&inj.query, tree.root_node(), self.source);
            let mut count = 0usize;
            while let Some(m) = matches.next() {
                count += 1;
                if count.is_multiple_of(CANCEL_INTERVAL) && cancelled(self.cancel) {
                    return Err(HighlightError::Cancelled);
                }
                let Some(p) = inj.patterns.get(m.pattern_index) else {
                    continue;
                };
                let mut language = None;
                let mut content = None;
                for c in m.captures() {
                    if Some(c.index) == inj.language {
                        language = c.node.utf8_text(self.source).ok();
                    } else if Some(c.index) == inj.content {
                        content = Some(c.node);
                    }
                }
                let parent = if p.combined && top {
                    None
                } else {
                    Some(self.host_name)
                };
                let language = language.or(match &p.fallback {
                    Fallback::None => None,
                    Fallback::Name(n) => Some(n.as_str()),
                    Fallback::Own => Some(own),
                    Fallback::Parent => parent,
                });
                let Some(content) = content else {
                    continue;
                };
                let root = ancestor(content, p.depth).byte_range();
                if let Some(h) = &region
                    && !touches(&root, h)
                {
                    continue;
                }
                let children: Vec<TsRange> = if p.include_children {
                    Vec::new()
                } else {
                    let mut walk = content.walk();
                    content.children(&mut walk).map(|c| c.range()).collect()
                };
                if p.combined {
                    found_combined.push((
                        m.pattern_index,
                        CombinedNode {
                            root,
                            language: language.map(str::to_owned),
                            node: content.range(),
                            children,
                        },
                    ));
                } else if let Some(language) = language {
                    let ranges = intersect_ranges(&layer.ranges, &[(content.range(), &children)]);
                    if !ranges.is_empty() {
                        found.push(Found {
                            pattern: m.pattern_index,
                            root,
                            content: content.byte_range(),
                            language: language.to_owned(),
                            ranges,
                        });
                    }
                }
            }
        }
        // Layers of the injections found: an old layer of the same
        // injection is updated, others are built.
        // Of several rules for the same text, the first with a language we
        // know wins.
        found.sort_by_key(|f| (f.content.start, f.content.end, f.pattern));
        let mut last = None;
        for f in found {
            if last.as_ref() == Some(&f.content) {
                continue;
            }
            let Some((grammar, sub)) = self.hl.resolve(&f.language) else {
                continue;
            };
            last = Some(f.content.clone());
            let reuse = edit.and_then(|e| {
                dropped.iter().position(|d| {
                    d.pattern == f.pattern
                        && d.layer.grammar == grammar
                        && touches(&map_range(&d.content, e), &f.content)
                })
            });
            let new = match (reuse, edit) {
                (Some(k), Some(e)) => {
                    let d = dropped.swap_remove(k);
                    self.reparse(*d.layer, f.ranges, e)?
                }
                _ => {
                    let l = self.build(sub, grammar, f.ranges)?;
                    if let Some(l) = &l {
                        self.spots.push(hull(&l.ranges));
                        self.changed.insert(l.key());
                    }
                    l
                }
            };
            if let Some(new) = new {
                kept.push(Injection {
                    pattern: f.pattern,
                    root: f.root,
                    content: f.content,
                    layer: Box::new(new),
                });
            }
        }
        for d in dropped {
            let h = hull(&d.layer.ranges);
            self.spots.push(match edit {
                Some(e) => map_range(&h, e),
                None => h,
            });
        }
        kept.sort_by_key(|i| (i.content.start, i.content.end));
        layer.injections = kept;
        // Combined injections: one layer over all matches of a pattern.
        let Layer {
            ranges, combined, ..
        } = layer;
        for (c, changed) in combined.iter_mut().zip(combined_changed) {
            let mut changed = changed;
            for (_, node) in found_combined.iter().filter(|(p, _)| *p == c.pattern) {
                c.nodes.push(node.clone());
                changed = true;
            }
            if changed {
                c.nodes
                    .sort_by_key(|n| (n.node.start_byte, n.node.end_byte));
            }
            let language = c.nodes.iter().rev().find_map(|n| n.language.as_deref());
            let resolved = language.and_then(|l| self.hl.resolve(l));
            let new_ranges = if c.nodes.is_empty() {
                Vec::new()
            } else {
                let nodes: Vec<(TsRange, &[TsRange])> = c
                    .nodes
                    .iter()
                    .map(|n| (n.node, n.children.as_slice()))
                    .collect();
                intersect_ranges(ranges, &nodes)
            };
            let old = c.layer.take();
            c.layer = match (old, resolved, edit) {
                (Some(old), Some((grammar, _)), Some(e))
                    if old.grammar == grammar && !new_ranges.is_empty() =>
                {
                    self.reparse(*old, new_ranges, e)?
                }
                (old, resolved, _) => {
                    if let Some(old) = old {
                        let h = hull(&old.ranges);
                        self.spots.push(match edit {
                            Some(e) => map_range(&h, e),
                            None => h,
                        });
                    }
                    match resolved {
                        Some((grammar, sub)) if !new_ranges.is_empty() => {
                            let l = self.build(sub, grammar, new_ranges)?;
                            if let Some(l) = &l {
                                self.spots.push(hull(&l.ranges));
                                self.changed.insert(l.key());
                            }
                            l
                        }
                        _ => None,
                    }
                }
            }
            .map(Box::new);
        }
        Ok(())
    }
}

/// Whether the start of a paragraph's line, `head` (after the markers of
/// the blocks it is in), tells that the line starts no other block and is
/// no underline or delimiter row, whatever follows: a letter, a quotation
/// mark or parenthesis, a number that is not a list's, or punctuation right
/// before a letter or digit (`*word`, `#tag`). Not HTML's `<`, a quote's
/// `>`, what may be a code fence, nor a bracket that would close a fold.
fn starts_text(head: impl Iterator<Item = char> + Clone) -> bool {
    let mut chars = head.clone();
    let Some(first) = chars.next() else {
        return false;
    };
    if first.is_alphabetic() || matches!(first, '(' | '"' | '\'') {
        return true;
    }
    if first.is_ascii_digit() {
        return chars
            .find(|c| !c.is_ascii_digit())
            .is_some_and(|c| !matches!(c, '.' | ')'));
    }
    let run = head.clone().take_while(|&c| c == first).count();
    first.is_ascii_punctuation()
        && !matches!(first, '<' | '>' | ']' | ')' | '}')
        && !(run > 2 && matches!(first, '`' | '~'))
        && head.clone().nth(run).is_some_and(char::is_alphanumeric)
}

/// The injection of `top`, a Markdown document's layer of the text `old`,
/// that holds the inline text of the paragraph `edit` is in, when the edit
/// cannot change the document's blocks (#760): it is inside one line of the
/// paragraph, that line is seen to be the paragraph's text before and after it
/// ([`starts_text`]), and neither a link definition nor a table can come of
/// it. The block grammar would then find the same named nodes, moved
/// (its tokens for punctuation in the text nothing here reads).
/// `None` when that is not certain. `typed` is the text put in.
pub(crate) fn paragraph_of(top: &Layer, old: &str, typed: &str, edit: &InputEdit) -> Option<usize> {
    let b = old.as_bytes();
    let breaks = |t: &[u8]| t.iter().any(|&c| matches!(c, b'\n' | b'\r'));
    let (start, end) = (edit.start_byte, edit.old_end_byte);
    if breaks(b.get(start..end)?) || breaks(typed.as_bytes()) {
        return None;
    }
    // The only layer there: a paragraph can also be read as YAML.
    let edited = start..end;
    if top
        .combined
        .iter()
        .flat_map(|c| &c.nodes)
        .any(|n| touches(&n.root, &edited))
    {
        return None;
    }
    let mut here = top
        .injections
        .iter()
        .enumerate()
        .filter(|(_, i)| touches(&i.content, &edited));
    let (k, inj) = here.next()?;
    if here.next().is_some()
        || inj.layer.grammar != Grammar::MdInline
        || inj.content.start >= start
        || inj.content.end <= end
    {
        return None;
    }
    let root = top.tree.as_ref()?.root_node();
    let node = root.descendant_for_byte_range(inj.content.start, inj.content.end)?;
    let paragraph = node.parent()?;
    if node.kind() != "inline"
        || node.byte_range() != inj.content
        || paragraph.kind() != "paragraph"
        || paragraph.has_error()
    {
        return None;
    }
    // `[label]: …` at its start would be a definition.
    if b[inj.content.start..start].trim_ascii_start().first() == Some(&b'[') {
        return None;
    }
    // The line, after the markers (`>`) and indents of the blocks around.
    let line = b[..start]
        .iter()
        .rposition(|&c| matches!(c, b'\n' | b'\r'))
        .map_or(0, |i| i + 1)
        .max(inj.content.start);
    let marks = b[line..start]
        .iter()
        .take_while(|&&c| matches!(c, b' ' | b'\t' | b'>'))
        .count();
    let len = b[end..]
        .iter()
        .position(|&c| matches!(c, b'\n' | b'\r'))
        .unwrap_or(b.len() - end);
    let kept = old.get(line + marks..start)?;
    let rest = old.get(end..end + len)?;
    let replaced = old.get(start..end)?;
    for middle in [replaced, typed] {
        let head = [kept, middle, rest].into_iter().flat_map(str::chars);
        if !starts_text(head) {
            return None;
        }
    }
    // A next line that may be a table's delimiter row would make this one
    // the table's header, by its number of cells.
    let after = &b[end..];
    let next = match after.iter().position(|&c| matches!(c, b'\n' | b'\r')) {
        Some(i) if after[i..].starts_with(b"\r\n") => &after[i + 2..],
        Some(i) => &after[i + 1..],
        None => &[],
    };
    let row = next
        .iter()
        .take_while(|&&c| !matches!(c, b'\n' | b'\r'))
        .try_fold(false, |dash, &c| match c {
            b'-' => Some(true),
            b'|' | b':' | b' ' | b'\t' | b'>' => Some(dash),
            _ => None,
        });
    (row != Some(true)).then_some(k)
}

/// The bytes `around` each way of `edit` (of the new text): in whole lines,
/// or in a line reaching much further cut after a blank near there.
fn window(source: &[u8], edit: &InputEdit, around: usize) -> Range<usize> {
    let raw = edit.start_byte.saturating_sub(around)
        ..edit.new_end_byte.saturating_add(around).min(source.len());
    let lines = whole_lines(source, raw.clone());
    // Where a long line is cut: UTF-8 characters stay whole.
    let blank = |b: &u8| matches!(b, b' ' | b'\t' | b'\n');
    let boundary = |b: &u8| b & 0xc0 != 0x80;
    let start = if raw.start - lines.start <= around / 2 {
        lines.start
    } else {
        let near = &source[raw.start..edit.start_byte];
        near.iter()
            .take(around / 4)
            .position(blank)
            .map(|i| i + 1)
            .or_else(|| near.iter().position(boundary))
            .map_or(edit.start_byte, |i| raw.start + i)
    };
    let end = if lines.end - raw.end <= around / 2 {
        lines.end
    } else {
        let near = &source[edit.new_end_byte..=raw.end];
        let far = near.len().saturating_sub(around / 4);
        near[far..]
            .iter()
            .rposition(blank)
            .map(|i| far + i)
            .or_else(|| near.iter().rposition(boundary))
            .map_or(edit.new_end_byte, |i| edit.new_end_byte + i)
    };
    start..end
}

/// `top` ([`paragraph_of`] gave `k` for `edit`) updated without the block
/// grammar (#760): its tree and what is injected are moved, and only the
/// paragraph's inline text is parsed again, from scratch, all of it or, in
/// a huge one, twice `around` each way of the edit. The bytes to highlight
/// again, and whether that leaves some of the paragraph out. `None` when
/// Tree-sitter refuses the ranges (`top` is then of no use).
pub(crate) fn update_paragraph(
    hl: &mut Highlighter,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
    top: &mut Layer,
    k: usize,
    edit: &InputEdit,
    around: Option<usize>,
) -> Result<Option<(Range<usize>, bool)>, HighlightError> {
    let Some(tree) = &mut top.tree else {
        return Ok(None);
    };
    // Tree-sitter takes text put in where a node ends for that node's: a
    // `>` marker would grow. The tree is told that it came after the next
    // character instead (there is one: the line has text after the edit);
    // nodes end up at the same places, and the text there counts as
    // changed for the next parse all the same.
    let mut told = *edit;
    if edit.old_end_byte == edit.start_byte {
        let next = source.get(edit.new_end_byte..).unwrap_or_default();
        let n = 1 + next
            .iter()
            .skip(1)
            .take_while(|&&b| b & 0xc0 == 0x80)
            .count();
        if !matches!(next.first(), None | Some(b'\n' | b'\r')) {
            told.start_byte += n;
            told.old_end_byte += n;
            told.new_end_byte += n;
            told.start_position.column += n;
            told.old_end_position.column += n;
            told.new_end_position.column += n;
        }
    }
    tree.edit(&told);
    for (i, inj) in top.injections.iter_mut().enumerate() {
        if i != k {
            shift_injection(inj, edit);
        }
    }
    for c in &mut top.combined {
        for n in &mut c.nodes {
            shift_node(n, edit);
        }
        if let Some(l) = &mut c.layer {
            shift_layer(l, edit);
        }
    }
    let Some(inj) = top.injections.get_mut(k) else {
        return Ok(None);
    };
    inj.root = map_range(&inj.root, edit);
    inj.content = map_range(&inj.content, edit);
    let content = inj.content.clone();
    let lines = whole_lines(source, content.clone());
    let within = |r: Range<usize>| r.start.max(content.start)..r.end.min(content.end);
    // What to parse, and what to highlight.
    let (parse, region) = match around {
        Some(a) => {
            let near = window(source, edit, a);
            let region = near.start.max(lines.start)..near.end.min(lines.end);
            if content.len() <= 4 * a {
                (content.clone(), region)
            } else {
                let parse = within(window(source, edit, 2 * a));
                (parse, region)
            }
        }
        None => (content.clone(), lines.clone()),
    };
    let partial = parse != content;
    let region = if partial {
        // Not before or after what is parsed, but for the paragraph's
        // first and last lines, which its markers are on.
        let from = if parse.start == content.start {
            lines.start
        } else {
            parse.start
        };
        let to = if parse.end == content.end {
            lines.end
        } else {
            parse.end
        };
        region.start.max(from)..region.end.min(to)
    } else {
        region
    };
    // The inline text as `Ctx::refresh` takes it (with the block grammar's
    // nodes in it), as far as it is parsed.
    let Some(node) = tree
        .root_node()
        .descendant_for_byte_range(content.start, content.end)
        .filter(|n| n.byte_range() == content)
    else {
        return Ok(None);
    };
    let ranges = clip_ranges(source, &[node.range()], &parse);
    let mut ctx = Ctx {
        hl,
        source,
        cancel,
        host_name: Lang::Markdown.name(),
        spots: Vec::new(),
        changed: HashSet::new(),
        window: None,
        partial: false,
    };
    let config = inj.layer.config.clone();
    let html_in = partial.then(|| region.clone());
    let Some(mut layer) = ctx.build_in(config, Grammar::MdInline, ranges, html_in)? else {
        return Ok(None);
    };
    layer.partial = partial;
    layer.incremental = partial;
    *inj.layer = layer;
    let cut = partial || region != lines;
    Ok(Some((region, cut)))
}

/// Whether a node of the Markdown block grammar is one its queries do not
/// match, but may hold others: they name neither tables nor their parts.
fn only_holds(node: &Node<'_>) -> bool {
    let kind = node.kind();
    node.is_error() || matches!(kind, "document" | "section") || kind.starts_with("pipe_table")
}

/// Where the last node of a Markdown block `tree` ends that a pattern of
/// the block grammar's queries can match (they are all of named nodes).
/// After a syntax error in a table, Tree-sitter often reads every line of
/// the rest of the document as a table row: nothing to highlight, but
/// running both queries over it took about as long as half the parse
/// (#577).
fn highlights_end(tree: &Tree) -> usize {
    let mut end = 0;
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.is_named() {
            if !only_holds(&node) {
                end = end.max(node.end_byte());
            } else if cursor.goto_first_child() {
                continue;
            }
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return end;
            }
        }
    }
}

/// The highlights of `region` from the Markdown block grammar's `tree` of
/// `ranges` ([`FULL`] alone for all of the text), with what is injected
/// there (#577).
pub(crate) fn highlight_tree(
    hl: &mut Highlighter,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
    ranges: Vec<TsRange>,
    tree: Tree,
    region: Range<usize>,
) -> Result<Vec<Span>, HighlightError> {
    let region = region.start..region.end.min(highlights_end(&tree));
    if region.is_empty() {
        return Ok(Vec::new());
    }
    let grammar = Grammar::Lang(Lang::Markdown);
    let config = hl
        .config(grammar)
        .ok_or_else(|| HighlightError::Failed("Markdown query did not compile".into()))?;
    let mut ctx = Ctx {
        hl,
        source,
        cancel,
        host_name: Lang::Markdown.name(),
        spots: Vec::new(),
        changed: HashSet::new(),
        window: None,
        partial: false,
    };
    let mut top = ctx.layer_of(config, grammar, ranges, tree, Some(region.clone()))?;
    let (parser, cursor) = (&mut hl.parser, &mut hl.cursor);
    Ok(highlight(&mut top, parser, cursor, source, region, None, cancel)?.0)
}

/// A Markdown chunk holding a fenced block too large for a chunk (#716):
/// the block grammar parsed over `md` (the chunk without the block's
/// content), with what it injects. `None` when Tree-sitter refuses the
/// ranges. [`inject_fence`] adds the content's layer.
pub(crate) fn build_fence_chunk(
    hl: &mut Highlighter,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
    md: Vec<TsRange>,
) -> Result<Option<Layer>, HighlightError> {
    let grammar = Grammar::Lang(Lang::Markdown);
    let config = hl
        .config(grammar)
        .ok_or_else(|| HighlightError::Failed("Markdown query did not compile".into()))?;
    let mut ctx = Ctx {
        hl,
        source,
        cancel,
        host_name: Lang::Markdown.name(),
        spots: Vec::new(),
        changed: HashSet::new(),
        window: None,
        partial: false,
    };
    ctx.build(config, grammar, md)
}

/// Inject the fenced block's `content` into `top` ([`build_fence_chunk`])
/// as the whole document's fence injection would: parsed by the language
/// its info string names, over one range (the injection includes the
/// content's children). Whether Tree-sitter took the range.
pub(crate) fn inject_fence(
    hl: &mut Highlighter,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
    top: &mut Layer,
    content: TsRange,
    fence: Range<usize>,
    language: &str,
) -> Result<bool, HighlightError> {
    let Some((grammar, sub)) = hl.resolve(language) else {
        return Ok(true);
    };
    let mut ctx = Ctx {
        hl,
        source,
        cancel,
        host_name: Lang::Markdown.name(),
        spots: Vec::new(),
        changed: HashSet::new(),
        window: None,
        partial: false,
    };
    let Some(layer) = ctx.build(sub, grammar, vec![content])? else {
        return Ok(false);
    };
    top.injections.push(Injection {
        // The fence pattern, first in the Markdown injection query; used
        // only when injections are looked for again, which a fence
        // chunk's are not.
        pattern: 0,
        root: fence,
        content: content.start_byte..content.end_byte,
        layer: Box::new(layer),
    });
    top.injections
        .sort_by_key(|i| (i.content.start, i.content.end));
    Ok(true)
}

/// Inject into `top` ([`build_fence_chunk`]) the content's layer of
/// `old`, an earlier fence chunk's layers, shifted for `edit` (which
/// lies outside the content), when it now covers `content` and is of the
/// language its info string names. Whether it was.
pub(crate) fn reuse_fence(
    hl: &mut Highlighter,
    top: &mut Layer,
    old: &Layer,
    edit: &InputEdit,
    content: TsRange,
    language: &str,
) -> bool {
    let Some((grammar, _)) = hl.resolve(language) else {
        return false;
    };
    // The injection whose content, shifted, is the block's content now.
    let wanted = content.start_byte..content.end_byte;
    let Some(i) = old.injections.iter().find_map(|i| {
        let mut i = i.clone();
        shift_injection(&mut i, edit);
        (i.content == wanted && i.layer.grammar == grammar && i.layer.ranges == [content])
            .then_some(i)
    }) else {
        return false;
    };
    top.injections.push(i);
    top.injections
        .sort_by_key(|i| (i.content.start, i.content.end));
    true
}

/// A fence chunk's layers ([`build_fence_chunk`]) after `edit`, which lies
/// inside the fenced block's content and adds no line that could close
/// it: the Markdown tree edited (nothing in it changes but positions),
/// the content's layer parsed again from its tree, over the content
/// between the Markdown layer's two ranges.
/// The byte ranges whose highlights may have changed.
pub(crate) fn update_fence_chunk(
    hl: &mut Highlighter,
    source: &[u8],
    cancel: Option<&AtomicUsize>,
    top: &mut Layer,
    edit: &InputEdit,
) -> Result<Option<Vec<Range<usize>>>, HighlightError> {
    // The content's own layer: the one injected from where the content
    // starts. Another layer whose text the edit reaches (one injected into
    // the whole chunk, #728 review) would need parsing again too: not an
    // edit in the content alone, then (`None`).
    let Some(hole_start) = top.ranges.first().map(|r| r.end_byte) else {
        return Err(HighlightError::Failed("not a fence chunk".into()));
    };
    let reaches =
        |i: &Injection| i.content.start <= edit.old_end_byte && edit.start_byte <= i.content.end;
    if top
        .injections
        .iter()
        .any(|i| i.content.start != hole_start && reaches(i))
    {
        return Ok(None);
    }
    normalize(top);
    let Some(tree) = &mut top.tree else {
        return Err(HighlightError::Failed("no syntax tree".into()));
    };
    tree.edit(edit);
    // The range before the content ends where the edit may start: it
    // stays; the one after it moves.
    for r in &mut top.ranges {
        if r.end_byte > edit.start_byte {
            *r = shift_ts_range(r, edit);
        }
    }
    top.anchor = top
        .ranges
        .first()
        .map_or((0, Point::new(0, 0)), |r| (r.start_byte, r.start_point));
    // The content: between the block grammar's two ranges.
    let (Some(before), Some(after)) = (top.ranges.first(), top.ranges.get(1)) else {
        return Err(HighlightError::Failed("not a fence chunk".into()));
    };
    let content = TsRange {
        start_byte: before.end_byte,
        end_byte: after.start_byte,
        start_point: before.end_point,
        end_point: after.start_point,
    };
    let fence = top.injections.iter().position(|i| {
        i.content.start == hole_start
            && i.content.start <= edit.start_byte
            && edit.old_end_byte <= i.content.end
    });
    let mut fence = fence.map(|k| top.injections.remove(k));
    for i in &mut top.injections {
        shift_injection(i, edit);
    }
    let mut ctx = Ctx {
        hl,
        source,
        cancel,
        host_name: Lang::Markdown.name(),
        spots: Vec::new(),
        changed: HashSet::new(),
        window: None,
        partial: false,
    };
    ctx.spots.push(edit.start_byte..edit.new_end_byte);
    if let Some(mut f) = fence.take() {
        f.root = map_range(&f.root, edit);
        f.content = content.start_byte..content.end_byte;
        if let Some(layer) = ctx.reparse(*f.layer, vec![content], edit)? {
            f.layer = Box::new(layer);
            top.injections.push(f);
            top.injections
                .sort_by_key(|i| (i.content.start, i.content.end));
        }
    }
    Ok(Some(ctx.spots))
}

/// Shift a layer that `edit` does not reach (it is before or after it).
pub(crate) fn shift(layer: &mut Layer, edit: &InputEdit) {
    shift_layer(layer, edit);
}

/// A highlight a layer would start: a captured node and its style.
struct Candidate {
    start: usize,
    end: usize,
    style: Style,
}

/// The highlights of `layer` intersecting `region`, in the order
/// `tree_sitter_highlight` processes them: captures in document order,
/// injection matches skipped, and of several patterns capturing one node
/// the last wins (the earlier matches are dropped).
fn candidates(
    cursor: &mut QueryCursor,
    layer: &Layer,
    source: &[u8],
    region: Range<usize>,
    cancel: Option<&AtomicUsize>,
) -> Result<Vec<Candidate>, HighlightError> {
    let config = &layer.config;
    // `restore_trees_in` gave every layer reaching the region its tree.
    debug_assert!(layer.tree.is_some(), "candidates of a layer without a tree");
    let Some(tree) = &layer.tree else {
        return Ok(Vec::new());
    };
    cursor.set_byte_range(region);
    let mut captures = cursor.captures(&config.hc.query, tree.root_node(), source);
    let mut out = Vec::new();
    let mut removed: HashSet<u32> = HashSet::new();
    // The node being captured and the capture that currently wins for it.
    let mut group: Option<(Node<'_>, u32)> = None;
    let mut group_match = 0u32;
    let mut finish = |group: &mut Option<(Node<'_>, u32)>| {
        if let Some((node, capture)) = group.take()
            && let Some(style) = config.styles.get(capture as usize).copied().flatten()
        {
            out.push(Candidate {
                start: node.start_byte(),
                end: node.end_byte(),
                style,
            });
        }
    };
    let mut count = 0usize;
    while let Some((m, index)) = captures.next() {
        count += 1;
        if count.is_multiple_of(CANCEL_INTERVAL) && cancelled(cancel) {
            return Err(HighlightError::Cancelled);
        }
        if m.pattern_index < config.injection_patterns {
            // Injections are layers of their own.
            m.remove();
            finish(&mut group);
            continue;
        }
        if removed.contains(&m.id()) {
            continue;
        }
        let Some(capture) = m.captures().get(*index) else {
            continue;
        };
        match group {
            Some((node, _)) if node == capture.node => {
                // A later pattern for the same node replaces the earlier
                // one, whose match is dropped.
                removed.insert(group_match);
            }
            Some(_) => finish(&mut group),
            None => {}
        }
        group = Some((capture.node, capture.index));
        group_match = m.id();
    }
    finish(&mut group);
    Ok(out)
}

/// Bring the trees of the layers reaching `region` up to date.
fn normalize_in(layer: &mut Layer, region: &Range<usize>) {
    normalize(layer);
    for i in &mut layer.injections {
        if touches(&hull(&i.layer.ranges), region) {
            normalize_in(&mut i.layer, region);
        }
    }
    for c in &mut layer.combined {
        if let Some(l) = &mut c.layer
            && touches(&hull(&l.ranges), region)
        {
            normalize_in(l, region);
        }
    }
}

/// The layers reaching `region` with their depth, outer layers first.
fn reaching<'l>(
    layer: &'l Layer,
    depth: usize,
    region: &Range<usize>,
    out: &mut Vec<(&'l Layer, usize)>,
) {
    out.push((layer, depth));
    for c in &layer.combined {
        if let Some(l) = &c.layer
            && touches(&hull(&l.ranges), region)
        {
            reaching(l, depth + 1, region, out);
        }
    }
    for i in &layer.injections {
        if touches(&hull(&i.layer.ranges), region) {
            reaching(&i.layer, depth + 1, region, out);
        }
    }
}

/// Highlight spans of `region` from all layers, merged like
/// `tree_sitter_highlight` merges their events, and the extent of the
/// highlighted nodes that intersect `region` in the `changed` layers
/// (all layers when `None`); a node of another layer is highlighted as
/// before the edit outside `region`.
/// Small leaf layers reaching it get their trees back for the time being
/// and lose them again afterwards ([`DROP_TREE_MAX`]), as do the layers
/// the last update parsed there.
pub(crate) fn highlight(
    top: &mut Layer,
    parser: &mut Parser,
    cursor: &mut QueryCursor,
    source: &[u8],
    region: Range<usize>,
    changed: Option<&HashSet<LayerKey>>,
    cancel: Option<&AtomicUsize>,
) -> Result<(Vec<Span>, Range<usize>), HighlightError> {
    normalize_in(top, &region);
    restore_trees_in(top, parser, source, &region, cancel)?;
    let mut extent = region.clone();
    let streams = {
        let mut layers = Vec::new();
        reaching(top, 0, &region, &mut layers);
        let mut streams = Vec::with_capacity(layers.len());
        for (layer, depth) in &layers {
            let found = candidates(cursor, layer, source, region.clone(), cancel)?;
            if changed.is_none_or(|c| c.contains(&layer.key())) {
                for c in &found {
                    extent.start = extent.start.min(c.start);
                    extent.end = extent.end.max(c.end);
                }
            }
            streams.push((*depth, found));
        }
        streams
    };
    drop_trees_in(top, &region);
    Ok((merge(&streams, region), extent))
}

/// [`highlight`] for a fence chunk updated by [`update_fence_chunk`]: the
/// extent only of the injected layers' highlighted nodes, as the block
/// grammar's tree did not change but for positions (#716).
pub(crate) fn highlight_injected(
    top: &mut Layer,
    parser: &mut Parser,
    cursor: &mut QueryCursor,
    source: &[u8],
    region: Range<usize>,
    cancel: Option<&AtomicUsize>,
) -> Result<(Vec<Span>, Range<usize>), HighlightError> {
    normalize_in(top, &region);
    restore_trees_in(top, parser, source, &region, cancel)?;
    let streams = {
        let mut layers = Vec::new();
        reaching(top, 0, &region, &mut layers);
        let mut streams = Vec::with_capacity(layers.len());
        for (layer, depth) in &layers {
            streams.push((
                *depth,
                candidates(cursor, layer, source, region.clone(), cancel)?,
            ));
        }
        streams
    };
    drop_trees_in(top, &region);
    let extent = streams
        .iter()
        .filter(|(depth, _)| *depth > 0)
        .flat_map(|(_, c)| c)
        .fold(region.clone(), |e, c| {
            e.start.min(c.start)..e.end.max(c.end)
        });
    Ok((merge(&streams, region), extent))
}

/// Grammars whose results are always settled (#577 review): Tree-sitter
/// quirks can give their incremental results other colours or folds than
/// a fresh analysis even in code that never had a syntax error.
/// JavaScript: a comment's placement (#594) and a `<!--` line. Tree-sitter
/// 0.27.3 no longer reproduces either (#851; the release stress test finds
/// no JavaScript tree unlike a fresh parse), so the tests no longer
/// tolerate them; trusting JavaScript is left for a separate change. The
/// quirks of Diff (and Tsx before 0.27.3) follow a syntax
/// error and are covered by [`after_error_quirk`] (#626). The stress test
/// fails on any other difference.
fn untrusted(grammar: Grammar) -> bool {
    grammar == Grammar::Lang(Lang::JavaScript)
}

/// Grammars whose incremental trees can keep what Tree-sitter's error
/// recovery built after the error is fixed, with other colours or folds
/// than a fresh parse (#626): settled while [`Layer::errored`]. Other
/// grammars are settled only while a layer has an error now (the release
/// stress test finds no difference after a fix), so a typo fixed in Rust
/// costs no settling.
fn after_error_quirk(grammar: Grammar) -> bool {
    matches!(grammar, Grammar::Lang(Lang::Diff | Lang::Tsx))
}

/// Whether `layer` has an error now, or had one since its last parse from
/// scratch in a grammar where that matters ([`after_error_quirk`]).
fn error_may_linger(layer: &Layer) -> bool {
    layer.error || (layer.errored && after_error_quirk(layer.grammar))
}

/// Forget that `layer` and what is injected into it were updated from
/// older trees, after a fresh analysis found the same colours and folds.
/// Whether nothing is left to settle for errors: no layer has one now or,
/// in an [`after_error_quirk`] grammar, had one since its last parse from
/// scratch ([`Layer::errored`], which this cannot clear).
pub(crate) fn clear_incremental(layer: &mut Layer) -> bool {
    layer.incremental = false;
    let mut clean = !error_may_linger(layer);
    for i in &mut layer.injections {
        clean &= clear_incremental(&mut i.layer);
    }
    for c in &mut layer.combined {
        if let Some(l) = &mut c.layer {
            clean &= clear_incremental(l);
        }
    }
    clean
}

/// Whether an incremental update of `layer` (and what is injected into
/// it) can have other colours or folds than a fresh analysis: a layer has
/// a syntax error (Tree-sitter's changed ranges can miss changes inside
/// error nodes) or, in an [`after_error_quirk`] grammar, had one since its
/// last parse from scratch (what the error recovery built can outlast the
/// error, #626), an [`untrusted`] grammar, or is a Markdown inline layer
/// updated from an older tree since its last fresh parse, which can find
/// emphasis a fresh parse does not (#594). Otherwise the stress test finds
/// the colours and folds equal to fresh ones (#577).
pub(crate) fn may_differ_from_fresh(layer: &Layer) -> bool {
    error_may_linger(layer)
        || untrusted(layer.grammar)
        || (layer.grammar == Grammar::MdInline && layer.incremental)
        || layer
            .injections
            .iter()
            .any(|i| may_differ_from_fresh(&i.layer))
        || layer
            .combined
            .iter()
            .any(|c| c.layer.as_deref().is_some_and(may_differ_from_fresh))
}

/// Whether `layer`, an injected one, keeps no tree between analyses.
fn drops_tree(layer: &Layer) -> bool {
    layer.injections.is_empty()
        && layer.combined.iter().all(|c| c.layer.is_none())
        && hull(&layer.ranges).len() <= DROP_TREE_MAX
}

/// Parse again the injected layers reaching `region` that have no tree.
fn restore_trees_in(
    layer: &mut Layer,
    parser: &mut Parser,
    source: &[u8],
    region: &Range<usize>,
    cancel: Option<&AtomicUsize>,
) -> Result<(), HighlightError> {
    for i in &mut layer.injections {
        let l = &mut i.layer;
        if !touches(&hull(&l.ranges), region) {
            continue;
        }
        if l.tree.is_none() {
            let language = &l.config.hc.language;
            l.tree = crate::incremental::parse(parser, language, source, &l.ranges, None, cancel)?;
            l.anchor = l
                .ranges
                .first()
                .map_or((0, Point::new(0, 0)), |r| (r.start_byte, r.start_point));
            // Parsed from scratch: nothing left from an earlier error.
            l.errored = l.error;
        }
        restore_trees_in(l, parser, source, region, cancel)?;
    }
    for c in &mut layer.combined {
        if let Some(l) = &mut c.layer
            && touches(&hull(&l.ranges), region)
        {
            restore_trees_in(l, parser, source, region, cancel)?;
        }
    }
    Ok(())
}

/// Drop the trees of the small leaf layers reaching `region`
/// ([`DROP_TREE_MAX`]).
fn drop_trees_in(layer: &mut Layer, region: &Range<usize>) {
    for i in &mut layer.injections {
        let l = &mut i.layer;
        if !touches(&hull(&l.ranges), region) {
            continue;
        }
        if drops_tree(l) {
            l.tree = None;
        } else {
            drop_trees_in(l, region);
        }
    }
    for c in &mut layer.combined {
        if let Some(l) = &mut c.layer
            && touches(&hull(&l.ranges), region)
        {
            drop_trees_in(l, region);
        }
    }
}

/// Merge the highlights of several layers (each with its depth): at each
/// position, ends before starts and deeper layers first; a highlight of
/// the same node as the one just started in a deeper layer is skipped;
/// the text between events has the style of the most recently started
/// highlight still open.
fn merge(layers: &[(usize, Vec<Candidate>)], region: Range<usize>) -> Vec<Span> {
    struct Out {
        spans: Vec<Span>,
        pos: usize,
        end: usize,
    }
    impl Out {
        /// Style the source from the current position up to `to`.
        fn emit(&mut self, to: usize, style: Option<Style>) {
            let to = to.min(self.end);
            if to <= self.pos {
                return;
            }
            if let Some(style) = style {
                match self.spans.last_mut() {
                    Some(last) if last.style == style && last.range.end == self.pos => {
                        last.range.end = to;
                    }
                    _ => self.spans.push(Span {
                        range: self.pos..to,
                        style,
                    }),
                }
            }
            self.pos = to;
        }
    }
    struct State {
        next: usize,
        ends: Vec<usize>,
    }
    // (position, end 0 / start 1, deeper first, layer order)
    type Key = (usize, u8, usize, usize);
    let key = |i: usize, s: &State| -> Option<Key> {
        let (depth, cands) = &layers[i];
        let rank = usize::MAX - depth;
        match (cands.get(s.next), s.ends.last()) {
            (Some(c), Some(&e)) if c.start < e => Some((c.start, 1, rank, i)),
            (_, Some(&e)) => Some((e, 0, rank, i)),
            (Some(c), None) => Some((c.start, 1, rank, i)),
            (None, None) => None,
        }
    };
    let mut states: Vec<State> = layers
        .iter()
        .map(|_| State {
            next: 0,
            ends: Vec::new(),
        })
        .collect();
    let mut heap: BinaryHeap<Reverse<Key>> = states
        .iter()
        .enumerate()
        .filter_map(|(i, s)| key(i, s).map(Reverse))
        .collect();
    let mut out = Out {
        spans: Vec::new(),
        pos: region.start,
        end: region.end,
    };
    let mut stack: Vec<Style> = Vec::new();
    let mut last: Option<(usize, usize, usize)> = None;
    while let Some(Reverse((pos, kind, _, i))) = heap.pop() {
        let depth = layers[i].0;
        let s = &mut states[i];
        if kind == 0 {
            s.ends.pop();
            out.emit(pos, stack.last().copied());
            stack.pop();
        } else {
            let c = &layers[i].1[s.next];
            s.next += 1;
            let same = matches!(last, Some((a, b, d)) if a == c.start && b == c.end && depth < d);
            if !same {
                last = Some((c.start, c.end, depth));
                s.ends.push(c.end);
                out.emit(c.start, stack.last().copied());
                stack.push(c.style);
            }
        }
        if let Some(k) = key(i, &states[i]) {
            heap.push(Reverse(k));
        }
    }
    let end = out.end;
    out.emit(end, stack.last().copied());
    out.spans
}

/// A node's kind and byte range.
#[cfg(test)]
pub(crate) type RangedNode = (String, usize, usize);

/// A layer's grammar and its nodes ([`ranged_nodes`]).
#[cfg(test)]
pub(crate) type RangedLayer = (Grammar, Vec<RangedNode>);

/// Every node under `node`, named or not: kind and byte range.
#[cfg(test)]
pub(crate) fn ranged_nodes(node: Node<'_>, out: &mut Vec<RangedNode>) {
    out.push((node.kind().to_owned(), node.start_byte(), node.end_byte()));
    let mut walk = node.walk();
    for child in node.children(&mut walk) {
        ranged_nodes(child, out);
    }
}

#[cfg(test)]
impl Layer {
    /// Each layer's grammar, ranges, tree and whether it has syntax
    /// errors, outer layers first.
    /// A layer without a tree is parsed from `source` for it, as it
    /// would be when used.
    pub(crate) fn fingerprint(&self, source: &[u8]) -> Vec<(Grammar, Vec<Range<usize>>, String)> {
        let mut out = Vec::new();
        self.collect_fingerprint(source, &mut out);
        out
    }

    /// The layer's tree, or one parsed from `source` when it has none.
    fn tree_or_parsed(&self, source: &[u8]) -> Tree {
        if let Some(t) = &self.tree {
            return t.clone();
        }
        let mut parser = Parser::new();
        crate::incremental::parse(
            &mut parser,
            &self.config.hc.language,
            source,
            &self.ranges,
            None,
            None,
        )
        .unwrap()
        .unwrap()
    }

    fn collect_fingerprint(
        &self,
        source: &[u8],
        out: &mut Vec<(Grammar, Vec<Range<usize>>, String)>,
    ) {
        out.push((
            self.grammar,
            self.ranges
                .iter()
                .map(|r| r.start_byte..r.end_byte)
                .collect(),
            self.tree_or_parsed(source).root_node().to_sexp(),
        ));
        for c in &self.combined {
            if let Some(l) = &c.layer {
                l.collect_fingerprint(source, out);
            }
        }
        for i in &self.injections {
            i.layer.collect_fingerprint(source, out);
        }
    }

    /// Whether any layer has a syntax error.
    pub(crate) fn has_error(&self, source: &[u8]) -> bool {
        self.tree_or_parsed(source).root_node().has_error()
            || self.injections.iter().any(|i| i.layer.has_error(source))
            || self
                .combined
                .iter()
                .any(|c| c.layer.as_ref().is_some_and(|l| l.has_error(source)))
    }

    /// Each injected layer's grammar and whether it has a tree, outer
    /// layers first.
    pub(crate) fn injected_trees(&self) -> Vec<(Grammar, bool)> {
        let mut out = Vec::new();
        for c in &self.combined {
            if let Some(l) = &c.layer {
                out.push((l.grammar, l.tree.is_some()));
                out.extend(l.injected_trees());
            }
        }
        for i in &self.injections {
            out.push((i.layer.grammar, i.layer.tree.is_some()));
            out.extend(i.layer.injected_trees());
        }
        out
    }

    /// Each layer's grammar and every node, named or not, with its kind
    /// and byte range, outer layers first; a layer without a tree is
    /// parsed from `source`.
    pub(crate) fn ranged_dump(&self, source: &[u8]) -> Vec<RangedLayer> {
        let mut nodes = Vec::new();
        ranged_nodes(self.tree_or_parsed(source).root_node(), &mut nodes);
        let mut out = vec![(self.grammar, nodes)];
        for c in &self.combined {
            if let Some(l) = &c.layer {
                out.extend(l.ranged_dump(source));
            }
        }
        for i in &self.injections {
            out.extend(i.layer.ranged_dump(source));
        }
        out
    }

    /// How many layers (this and injected ones) were parsed over a window
    /// only ([`Layer::partial`]).
    #[cfg(test)]
    pub(crate) fn partial_layers(&self) -> usize {
        usize::from(self.partial)
            + self
                .injections
                .iter()
                .map(|i| i.layer.partial_layers())
                .sum::<usize>()
    }

    /// The number of layers and of those without a tree.
    pub(crate) fn tree_counts(&self) -> (usize, usize) {
        let mut n = (1, usize::from(self.tree.is_none()));
        for c in &self.combined {
            if let Some(l) = &c.layer {
                let (a, b) = l.tree_counts();
                n = (n.0 + a, n.1 + b);
            }
        }
        for i in &self.injections {
            let (a, b) = i.layer.tree_counts();
            n = (n.0 + a, n.1 + b);
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pattern of Markdown's block queries is of named nodes, and of
    /// none that [`super::highlights_end`] passes over (#577); `document`
    /// and `section` only around a thematic break.
    #[test]
    fn markdown_block_patterns_are_of_named_nodes() {
        let (language, highlights) = Lang::Markdown.grammar().unwrap();
        let injections = tree_sitter_md::INJECTION_QUERY_BLOCK;
        let mut seen = 0;
        for query in [highlights.as_ref(), injections] {
            let (_, kinds) = super::pattern_kinds(query);
            for kind in kinds.iter().filter(|k| *k != "_") {
                assert!(kind != "ERROR" && !kind.starts_with("pipe_table"), "{kind}");
                assert_ne!(language.id_for_node_kind(kind, true), 0, "{kind}");
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen} node kinds");
    }

    #[test]
    fn content_depth_of_injection_patterns() {
        assert_eq!(
            content_depth("((inline) @injection.content\n (#set! injection.language \"x\"))"),
            Some(0)
        );
        assert_eq!(
            content_depth(
                "(fenced_code_block\n  (info_string\n    (language) @injection.language)\n  (code_fence_content) @injection.content)"
            ),
            Some(1)
        );
        assert_eq!(
            content_depth(
                "(document\n  .\n  (section\n    .\n    (thematic_break)\n    (_) @injection.content\n    (thematic_break))\n  (#set! injection.language \"yaml\"))"
            ),
            Some(2)
        );
        assert_eq!(
            content_depth(
                "(call_expression\n  function: [\n    (identifier) @injection.language\n    (member_expression\n      property: (property_identifier) @injection.language)\n  ]\n  arguments: (template_string (string_fragment) @injection.content)\n  (#set! injection.combined))"
            ),
            Some(2)
        );
        assert_eq!(
            content_depth("(x (#eq? @injection.content \"a\"))"),
            None,
            "a predicate is not a capture"
        );
    }

    #[test]
    fn every_injection_pattern_is_understood() {
        let mut h = Highlighter::new();
        let mut grammars: Vec<Grammar> = Lang::ALL
            .into_iter()
            .filter(|l| l.lexer().is_none())
            .map(Grammar::Lang)
            .collect();
        grammars.push(Grammar::MdInline);
        for g in grammars {
            let c = h.config(g).unwrap();
            if let Some(inj) = &c.injections {
                for (i, p) in inj.patterns.iter().enumerate() {
                    // The Glimmer pattern of JavaScript has no content.
                    let has_content = inj.query.capture_names().contains(&"injection.content") && {
                        let s = inj.query.start_byte_for_pattern(i);
                        let e = inj.query.end_byte_for_pattern(i);
                        let src = match g {
                            Grammar::Lang(l) => l.injections_query(),
                            Grammar::MdInline => crate::MARKDOWN_INLINE_INJECTIONS.as_str(),
                        };
                        src[s..e].contains("@injection.content")
                    };
                    if has_content {
                        assert!(p.depth.is_some(), "{g:?} pattern {i}");
                    }
                }
            }
        }
    }

    #[test]
    fn pattern_kinds_of_text_predicates() {
        let kinds = |p: &str| pattern_kinds(p);
        assert_eq!(
            kinds("((name) @constant\n (#match? @constant \"^_?[A-Z][A-Z\\\\d_]+$\"))"),
            (true, vec!["name".to_owned()])
        );
        assert_eq!(
            kinds(
                "(method_declaration name: (name) @constructor\n  (#eq? @constructor \"__construct\"))"
            ),
            (
                true,
                vec!["method_declaration".to_owned(), "name".to_owned()]
            )
        );
        assert_eq!(
            kinds("(call function: (_) @f (#any-of? @f \"a\" \"b\"))").1,
            vec!["call".to_owned(), "_".to_owned()]
        );
        assert_eq!(
            kinds("[\"if\" \"else\"] @keyword ; (#eq? x)"),
            (false, vec!["if".to_owned(), "else".to_owned()]),
            "a comment is not a predicate"
        );
        assert!(!kinds("((identifier) @x (#is-not? local))").0);
        assert!(!kinds("((inline) @injection.content (#set! injection.language \"x\"))").0);
    }

    /// Every kind a text predicate's pattern names is one the grammar
    /// has, so `text_sensitive` cannot miss one that the parser of
    /// patterns misread. Grammars without such patterns never widen an
    /// edit inside one node (#685).
    #[test]
    fn text_kinds_are_node_kinds() {
        let mut h = Highlighter::new();
        let mut grammars: Vec<Grammar> = Lang::ALL
            .into_iter()
            .filter(|l| l.lexer().is_none())
            .map(Grammar::Lang)
            .collect();
        grammars.push(Grammar::MdInline);
        for g in grammars {
            let c = h.config(g).unwrap();
            let language = &c.hc.language;
            for kind in &c.text_kinds.kinds {
                assert!(
                    language.id_for_node_kind(kind, true) != 0
                        || language.id_for_node_kind(kind, false) != 0,
                    "{g:?}: {kind:?}"
                );
            }
            eprintln!("{g:?}: any {} {:?}", c.text_kinds.any, {
                let mut k: Vec<_> = c.text_kinds.kinds.iter().collect();
                k.sort();
                k
            });
        }
        let mut none = |g| h.config(g).unwrap().text_kinds.is_empty();
        assert!(none(Grammar::Lang(Lang::Html)));
        assert!(none(Grammar::Lang(Lang::Markdown)));
        assert!(!none(Grammar::Lang(Lang::Php)));
    }

    #[test]
    fn intersect_ranges_leaves_out_children_and_gaps() {
        let r = |a: usize, b: usize| TsRange {
            start_byte: a,
            end_byte: b,
            start_point: Point::new(0, a),
            end_point: Point::new(0, b),
        };
        let parent = [r(0, 10), r(20, 30)];
        assert_eq!(
            intersect_ranges(&parent, &[(r(5, 25), &[r(7, 8)])]),
            vec![r(5, 7), r(8, 10), r(20, 25)]
        );
        assert_eq!(
            ranges_diff(&[r(0, 1), r(2, 3)], &[r(0, 1), r(2, 4)]),
            Some(2..4)
        );
        assert_eq!(ranges_diff(&[r(0, 1)], &[r(0, 1)]), None);
    }
}
