//! Mermaid `mindmap`: a tree written by indentation. Nodes are plain text
//! or `id[square]`, `id(rounded)`, `id((circle))`, `id{{hexagon}}`,
//! `id))bang((` and `id)cloud(` (the last two are drawn rounded).
//! `::icon(…)` and `:::class` lines or suffixes are ignored.
//!
//! [`layout`] puts the root in the middle and the first-level branches to
//! its right and left (alternating, so both sides get about as many), each
//! side a tidy tree: depth sets x, leaves stack top to bottom.

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

pub const MAX_NODES: usize = 150;
pub const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Plain text: drawn as a rounded box like `(text)`.
    Default,
    Square,
    Rounded,
    Circle,
    Hexagon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub text: String,
    pub shape: Shape,
    /// Index of the parent; `None` for the root (node 0).
    pub parent: Option<usize>,
    pub depth: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mindmap {
    /// Node 0 is the root; parents come before their children.
    pub nodes: Vec<Node>,
}

impl Mindmap {
    pub fn children(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter(move |(_, c)| c.parent == Some(n))
            .map(|(i, _)| i)
    }

    /// The first-level branch a node belongs to (`None` for the root).
    pub fn branch(&self, mut n: usize) -> Option<usize> {
        while let Some(p) = self.nodes[n].parent {
            if p == 0 {
                return Some(n);
            }
            n = p;
        }
        None
    }
}

fn cut(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= MAX_LABEL_CHARS {
        s.to_owned()
    } else {
        let t: String = s.chars().take(MAX_LABEL_CHARS).collect();
        format!("{}…", t.trim_end())
    }
}

/// Text and shape of one node line (`None` when it is not a node).
fn node(text: &str) -> Option<(String, Shape)> {
    // `:::class` styling is ignored.
    let text = match text.find(":::") {
        Some(i) => text[..i].trim(),
        None => text.trim(),
    };
    if text.is_empty() {
        return None;
    }
    let pairs: [(&str, &str, Shape); 6] = [
        ("((", "))", Shape::Circle),
        ("))", "((", Shape::Rounded),
        ("{{", "}}", Shape::Hexagon),
        ("[", "]", Shape::Square),
        ("(", ")", Shape::Rounded),
        (")", "(", Shape::Rounded),
    ];
    for (open, close, shape) in pairs {
        if let Some(i) = text.find(open)
            && text.ends_with(close)
            && text.len() >= i + open.len() + close.len()
        {
            let inner = &text[i + open.len()..text.len() - close.len()];
            let inner = inner.trim().trim_matches('"').trim();
            if inner.is_empty() {
                return None;
            }
            return Some((cut(inner), shape));
        }
    }
    Some((cut(text.trim_matches('"')), Shape::Default))
}

pub fn parse(src: &str) -> Result<Mindmap, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head != "mindmap" {
        return Err(if head.split_whitespace().next() == Some("mindmap") {
            Error::Unsupported {
                line: head_line + 1,
            }
        } else {
            Error::UnsupportedType
        });
    }
    let mut nodes: Vec<Node> = Vec::new();
    // (indent, node) for the open path from the root.
    let mut path: Vec<(usize, usize)> = Vec::new();
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw);
        let text = line.trim();
        if text.is_empty() || text.starts_with("::icon(") || text.starts_with(":::") {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        // Tabs count as four columns, like Mermaid's own indentation.
        let indent: usize = line
            .chars()
            .take_while(|c| c.is_whitespace())
            .map(|c| if c == '\t' { 4 } else { 1 })
            .sum();
        let (text, shape) = node(text).ok_or(bad)?;
        if nodes.len() >= MAX_NODES {
            return Err(Error::TooLarge);
        }
        let parent = if nodes.is_empty() {
            None
        } else {
            while path.last().is_some_and(|&(ind, _)| ind >= indent) {
                path.pop();
            }
            // A second line at or left of the root's indentation would be
            // a second root.
            match path.last() {
                Some(&(_, p)) => Some(p),
                None => return Err(bad),
            }
        };
        let depth = parent.map_or(0, |p| nodes[p].depth + 1);
        if depth > MAX_DEPTH {
            return Err(Error::TooLarge);
        }
        path.push((indent, nodes.len()));
        nodes.push(Node {
            text,
            shape,
            parent,
            depth,
        });
    }
    if nodes.is_empty() {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    Ok(Mindmap { nodes })
}

/// Node boxes in layout units: (centre x, centre y, width, height) per
/// node, and the drawing's width and height. Deterministic.
#[derive(Debug, Clone, PartialEq)]
pub struct MindLayout {
    pub boxes: Vec<(f32, f32, f32, f32)>,
    pub width: f32,
    pub height: f32,
}

/// Lay out `m` with node sizes from `size(node) -> (w, h)`; `gap_x`
/// between depths, `gap_y` between neighbouring leaves.
pub fn layout(
    m: &Mindmap,
    size: &mut dyn FnMut(&Node) -> (f32, f32),
    gap_x: f32,
    gap_y: f32,
) -> MindLayout {
    let n = m.nodes.len();
    let sizes: Vec<(f32, f32)> = m.nodes.iter().map(&mut *size).collect();
    let kids: Vec<Vec<usize>> = (0..n).map(|i| m.children(i).collect()).collect();
    // Height a subtree needs.
    let mut need = vec![0.0_f32; n];
    for i in (0..n).rev() {
        let below: f32 = kids[i].iter().map(|&k| need[k]).sum::<f32>()
            + gap_y * kids[i].len().saturating_sub(1) as f32;
        need[i] = sizes[i].1.max(below);
    }
    // Widest node per depth, so each depth is one column.
    let mut col_w = [0.0_f32; MAX_DEPTH + 1];
    for (i, nd) in m.nodes.iter().enumerate() {
        col_w[nd.depth] = col_w[nd.depth].max(sizes[i].0);
    }
    // Right side: even-numbered branches, left side: odd ones.
    let first = &kids[0];
    let right: Vec<usize> = first.iter().copied().step_by(2).collect();
    let left: Vec<usize> = first.iter().copied().skip(1).step_by(2).collect();
    let side_h = |side: &[usize]| {
        side.iter().map(|&k| need[k]).sum::<f32>() + gap_y * side.len().saturating_sub(1) as f32
    };
    let height = side_h(&right).max(side_h(&left)).max(sizes[0].1);
    let mut boxes = vec![(0.0, 0.0, 0.0, 0.0); n];
    // x of a column's centre, measured from the root's centre.
    let offset = |depth: usize| -> f32 {
        let mut x = col_w[0] / 2.0;
        for w in col_w.iter().take(depth).skip(1) {
            x += gap_x + w;
        }
        x + gap_x + col_w[depth] / 2.0
    };
    #[allow(clippy::too_many_arguments)]
    fn place(
        i: usize,
        top: f32,
        dir: f32,
        kids: &[Vec<usize>],
        need: &[f32],
        sizes: &[(f32, f32)],
        gap_y: f32,
        depth_x: &dyn Fn(usize) -> f32,
        depth: usize,
        boxes: &mut [(f32, f32, f32, f32)],
    ) {
        boxes[i] = (
            dir * depth_x(depth),
            top + need[i] / 2.0,
            sizes[i].0,
            sizes[i].1,
        );
        let below: f32 = kids[i].iter().map(|&k| need[k]).sum::<f32>()
            + gap_y * kids[i].len().saturating_sub(1) as f32;
        let mut y = top + (need[i] - below) / 2.0;
        for &k in &kids[i] {
            place(
                k,
                y,
                dir,
                kids,
                need,
                sizes,
                gap_y,
                depth_x,
                depth + 1,
                boxes,
            );
            y += need[k] + gap_y;
        }
    }
    for (side, dir) in [(&right, 1.0), (&left, -1.0)] {
        let mut y = (height - side_h(side)) / 2.0;
        for &k in side.iter() {
            place(
                k, y, dir, &kids, &need, &sizes, gap_y, &offset, 1, &mut boxes,
            );
            y += need[k] + gap_y;
        }
    }
    boxes[0] = (0.0, height / 2.0, sizes[0].0, sizes[0].1);
    // Shift so the leftmost box starts at x = 0.
    let min_x = boxes
        .iter()
        .map(|b| b.0 - b.2 / 2.0)
        .fold(f32::INFINITY, f32::min);
    let max_x = boxes
        .iter()
        .map(|b| b.0 + b.2 / 2.0)
        .fold(f32::NEG_INFINITY, f32::max);
    for b in &mut boxes {
        b.0 -= min_x;
    }
    MindLayout {
        boxes,
        width: max_x - min_x,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "mindmap\n  root((mindmap))\n    Origins\n      Long history\n      ::icon(fa fa-book)\n      Popularisation\n    Research\n      On effectiveness\n      On automatic creation\n    Tools\n      Pen and paper\n      id[Mermaid]:::urgent\n";

    #[test]
    fn parses_indentation_shapes_and_ignores_icons_and_classes() {
        let m = parse(SAMPLE).unwrap();
        assert_eq!(m.nodes.len(), 10);
        assert_eq!(m.nodes[0].text, "mindmap");
        assert_eq!(m.nodes[0].shape, Shape::Circle);
        assert_eq!(m.children(0).count(), 3);
        let mermaid = m.nodes.iter().position(|n| n.text == "Mermaid").unwrap();
        assert_eq!(m.nodes[mermaid].shape, Shape::Square);
        assert_eq!(m.nodes[mermaid].depth, 2);
        assert_eq!(
            m.branch(mermaid).map(|b| m.nodes[b].text.as_str()),
            Some("Tools")
        );
        assert_eq!(m.branch(0), None);
        assert_eq!(node("a{{hex}}"), Some(("hex".into(), Shape::Hexagon)));
        assert_eq!(node("b))bang(("), Some(("bang".into(), Shape::Rounded)));
        assert_eq!(node("c)cloud("), Some(("cloud".into(), Shape::Rounded)));
        assert_eq!(node("d(round)"), Some(("round".into(), Shape::Rounded)));
        assert_eq!(
            node("Plain words"),
            Some(("Plain words".into(), Shape::Default))
        );
    }

    #[test]
    fn rejects_second_roots_empty_maps_and_oversized_ones() {
        assert_eq!(
            parse("mindmap\n  a\n  b\n"),
            Err(Error::Unsupported { line: 3 })
        );
        assert_eq!(parse("mindmap\n"), Err(Error::Unsupported { line: 1 }));
        assert_eq!(
            parse("mindmap\n  a[]\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(parse("pie\n\"a\": 1"), Err(Error::UnsupportedType));
        let many: String = (0..MAX_NODES).map(|i| format!("    n{i}\n")).collect();
        assert_eq!(
            parse(&format!("mindmap\n  root\n{many}")),
            Err(Error::TooLarge)
        );
        let deep: String = (0..=MAX_DEPTH + 1)
            .map(|d| format!("{}n{d}\n", "  ".repeat(d + 1)))
            .collect();
        assert_eq!(parse(&format!("mindmap\n{deep}")), Err(Error::TooLarge));
    }

    #[test]
    fn layout_puts_branches_on_both_sides_without_overlap() {
        let m = parse(SAMPLE).unwrap();
        let mut size = |n: &Node| (n.text.chars().count() as f32 * 7.0 + 16.0, 24.0);
        let l = layout(&m, &mut size, 30.0, 10.0);
        let root = l.boxes[0];
        let kids: Vec<usize> = m.children(0).collect();
        assert!(l.boxes[kids[0]].0 > root.0, "first branch to the right");
        assert!(l.boxes[kids[1]].0 < root.0, "second branch to the left");
        assert!(l.boxes[kids[2]].0 > root.0, "third branch to the right");
        for (i, a) in l.boxes.iter().enumerate() {
            assert!(a.0 - a.2 / 2.0 >= -0.01 && a.0 + a.2 / 2.0 <= l.width + 0.01);
            assert!(a.1 - a.3 / 2.0 >= -0.01 && a.1 + a.3 / 2.0 <= l.height + 0.01);
            for b in &l.boxes[i + 1..] {
                let apart = (a.0 - b.0).abs() >= (a.2 + b.2) / 2.0
                    || (a.1 - b.1).abs() >= (a.3 + b.3) / 2.0;
                assert!(apart, "{a:?} overlaps {b:?}");
            }
        }
        // Same input, same picture.
        assert_eq!(layout(&m, &mut size, 30.0, 10.0), l);
    }
}
