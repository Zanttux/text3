//! Mermaid `pie` charts: `pie [showData]`, an optional `title …` and
//! `"Label" : value` rows. Slices with zero or negative values are left
//! out (the preview says so).

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

/// At most this many slices.
pub const MAX_SLICES: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct Pie {
    pub title: Option<String>,
    pub show_data: bool,
    /// (label, value, value as written), in source order; all positive.
    pub slices: Vec<(String, f64, String)>,
    /// Rows with zero or negative values were left out.
    pub ignored: bool,
}

impl Pie {
    pub fn total(&self) -> f64 {
        self.slices.iter().map(|s| s.1).sum()
    }
}

fn label(s: &str) -> String {
    let s: String = s.chars().take(MAX_LABEL_CHARS).collect();
    if s.chars().count() < MAX_LABEL_CHARS {
        s
    } else {
        format!("{}…", s.trim_end())
    }
}

pub fn parse(src: &str) -> Result<Pie, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    let mut words = head.split_whitespace();
    if words.next() != Some("pie") {
        return Err(Error::UnsupportedType);
    }
    let mut pie = Pie {
        title: None,
        show_data: false,
        slices: Vec::new(),
        ignored: false,
    };
    match words.next() {
        None => {}
        Some("showData") if words.next().is_none() => pie.show_data = true,
        Some(_) => {
            return Err(Error::Unsupported {
                line: head_line + 1,
            });
        }
    }
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        if let Some(t) = line.strip_prefix("title") {
            if !t.is_empty() && !t.starts_with(char::is_whitespace) {
                return Err(bad);
            }
            pie.title = Some(label(t.trim())).filter(|t| !t.is_empty());
            continue;
        }
        let Some(rest) = line.strip_prefix('"') else {
            return Err(bad);
        };
        let Some(end) = rest.find('"') else {
            return Err(bad);
        };
        let name = &rest[..end];
        let Some(value) = rest[end + 1..].trim_start().strip_prefix(':') else {
            return Err(bad);
        };
        let written = value.trim();
        let v: f64 = written.parse().map_err(|_| bad)?;
        if !v.is_finite() {
            return Err(bad);
        }
        if v <= 0.0 {
            pie.ignored = true;
            continue;
        }
        pie.slices.push((label(name), v, written.to_owned()));
        if pie.slices.len() > MAX_SLICES {
            return Err(Error::TooLarge);
        }
    }
    if pie.slices.is_empty() || !pie.total().is_finite() {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    Ok(pie)
}

/// Whole-number percentages of each slice; `None` for one that rounds to
/// zero (shown as "<1%").
pub fn percents(pie: &Pie) -> Vec<Option<u32>> {
    let total = pie.total();
    pie.slices
        .iter()
        .map(|s| {
            let p = (s.1 / total * 100.0).round() as u32;
            (p > 0).then_some(p)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_title_rows_and_show_data() {
        let p = parse("pie showData\n  title Pets\n  \"Dogs\" : 386\n  \"Cats\" : 85.5 %% note\n")
            .unwrap();
        assert_eq!(p.title.as_deref(), Some("Pets"));
        assert!(p.show_data);
        assert_eq!(p.slices.len(), 2);
        assert_eq!(p.slices[1].2, "85.5");
        assert_eq!(percents(&p), [Some(82), Some(18)]);
    }

    #[test]
    fn ignores_non_positive_and_rejects_the_rest() {
        let p = parse("pie\n\"A\" : 10\n\"B\" : 0\n\"C\" : -2\n\"D\" : 1000000\n").unwrap();
        assert!(p.ignored);
        assert_eq!(p.slices.len(), 2);
        assert_eq!(percents(&p)[0], None, "rounds to <1%");
        assert_eq!(
            parse("pie\n\"A\" : 0\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(parse("pie\nA : 1\n"), Err(Error::Unsupported { line: 2 }));
        assert_eq!(
            parse("pie\n\"A\" : x\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("pie wrong\n\"A\" : 1\n"),
            Err(Error::Unsupported { line: 1 })
        );
        let many: String = (0..51).map(|i| format!("\"s{i}\" : 1\n")).collect();
        assert_eq!(parse(&format!("pie\n{many}")), Err(Error::TooLarge));
        assert_eq!(parse("graph TD\nA-->B"), Err(Error::UnsupportedType));
    }
}
