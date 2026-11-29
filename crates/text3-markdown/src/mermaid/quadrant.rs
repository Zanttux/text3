//! Mermaid `quadrantChart`: `title …`, `x-axis Low --> High`,
//! `y-axis Low --> High` (the `--> High` part optional), `quadrant-1` to
//! `quadrant-4` labels and points `Name: [x, y]` with x and y from 0 to 1.
//! Point styling after the brackets (`radius: 10, color: #f00`) and
//! `classDef` lines are ignored: colours come from the theme.

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

pub const MAX_POINTS: usize = 100;

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Quadrant {
    pub title: Option<String>,
    /// (low end, high end) labels of the x axis.
    pub x_axis: (String, String),
    pub y_axis: (String, String),
    /// Labels of quadrants 1 (top right), 2 (top left), 3 (bottom left)
    /// and 4 (bottom right), as Mermaid numbers them.
    pub quadrants: [String; 4],
    pub points: Vec<Point>,
}

fn cut(s: &str) -> String {
    let s = s.trim().trim_matches('"').trim();
    if s.chars().count() <= MAX_LABEL_CHARS {
        s.to_owned()
    } else {
        let t: String = s.chars().take(MAX_LABEL_CHARS).collect();
        format!("{}…", t.trim_end())
    }
}

fn axis(s: &str) -> (String, String) {
    match s.split_once("-->") {
        Some((lo, hi)) => (cut(lo), cut(hi)),
        None => (cut(s), String::new()),
    }
}

/// `[x, y]` at the start of `s`; both from 0 to 1.
fn coords(s: &str) -> Option<(f32, f32)> {
    let s = s.trim().strip_prefix('[')?;
    let (inside, _style) = s.split_once(']')?;
    let (x, y) = inside.split_once(',')?;
    let x: f32 = x.trim().parse().ok()?;
    let y: f32 = y.trim().parse().ok()?;
    ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some((x, y))
}

pub fn parse(src: &str) -> Result<Quadrant, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head != "quadrantChart" {
        return Err(if head.split_whitespace().next() == Some("quadrantChart") {
            Error::Unsupported {
                line: head_line + 1,
            }
        } else {
            Error::UnsupportedType
        });
    }
    let mut q = Quadrant::default();
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() || line.starts_with("classDef ") {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        if let Some(t) = line.strip_prefix("title ") {
            q.title = Some(cut(t)).filter(|t| !t.is_empty());
        } else if let Some(a) = line.strip_prefix("x-axis ") {
            q.x_axis = axis(a);
        } else if let Some(a) = line.strip_prefix("y-axis ") {
            q.y_axis = axis(a);
        } else if let Some(rest) = line.strip_prefix("quadrant-") {
            let (n, label) = rest.split_once(' ').ok_or(bad)?;
            let n: usize = n.parse().map_err(|_| bad)?;
            if !(1..=4).contains(&n) {
                return Err(bad);
            }
            q.quadrants[n - 1] = cut(label);
        } else {
            let (name, rest) = line.split_once(':').ok_or(bad)?;
            // `Name:::class: [x, y]` names a style class: ignored.
            let name = name.split(":::").next().unwrap_or(name);
            let rest = rest.trim_start_matches([':', ' ']);
            let rest = match rest.find('[') {
                Some(i) if rest[..i].trim().is_empty() || rest[..i].trim_end().ends_with(':') => {
                    &rest[i..]
                }
                _ => rest,
            };
            let (x, y) = coords(rest).ok_or(bad)?;
            if name.trim().is_empty() {
                return Err(bad);
            }
            if q.points.len() >= MAX_POINTS {
                return Err(Error::TooLarge);
            }
            q.points.push(Point {
                name: cut(name),
                x,
                y,
            });
        }
    }
    let labelled = q.quadrants.iter().any(|l| !l.is_empty());
    if q.points.is_empty() && !labelled {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    Ok(q)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "quadrantChart\n    title Reach and engagement of campaigns\n    x-axis Low Reach --> High Reach\n    y-axis Low Engagement --> High Engagement\n    quadrant-1 We should expand\n    quadrant-2 Need to promote\n    quadrant-3 Re-evaluate\n    quadrant-4 May be improved\n    Campaign A: [0.3, 0.6]\n    Campaign B: [0.45, 0.23] radius: 10, color: #ff3300\n    Campaign C:::hot: [0.57, 0.69]\n";

    #[test]
    fn parses_axes_quadrants_and_points_ignoring_styles() {
        let q = parse(SAMPLE).unwrap();
        assert_eq!(
            q.title.as_deref(),
            Some("Reach and engagement of campaigns")
        );
        assert_eq!(q.x_axis, ("Low Reach".into(), "High Reach".into()));
        assert_eq!(q.y_axis.1, "High Engagement");
        assert_eq!(q.quadrants[0], "We should expand");
        assert_eq!(q.quadrants[3], "May be improved");
        assert_eq!(q.points.len(), 3);
        assert_eq!(q.points[1].name, "Campaign B");
        assert!((q.points[1].x - 0.45).abs() < 1e-6);
        assert_eq!(q.points[2].name, "Campaign C");
        assert_eq!(
            parse("quadrantChart\nx-axis Effort\nP: [0, 1]\n")
                .unwrap()
                .x_axis,
            ("Effort".into(), String::new())
        );
    }

    #[test]
    fn rejects_out_of_range_malformed_and_oversized_charts() {
        assert_eq!(
            parse("quadrantChart\nP: [1.2, 0.5]\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("quadrantChart\nP: 0.2, 0.5\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("quadrantChart\nquadrant-5 Nope\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("quadrantChart\ntitle Empty\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(parse("pie\n\"a\": 1"), Err(Error::UnsupportedType));
        let many: String = (0..=MAX_POINTS)
            .map(|i| format!("p{i}: [0.5, 0.5]\n"))
            .collect();
        assert_eq!(
            parse(&format!("quadrantChart\n{many}")),
            Err(Error::TooLarge)
        );
    }
}
