//! Mermaid `timeline`: an optional `title …`, optional `section …` lines
//! and periods `Period : event : event`; a line starting with `:` adds
//! events to the period above.

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

pub const MAX_PERIODS: usize = 60;
pub const MAX_EVENTS: usize = 200;
pub const MAX_SECTIONS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Period {
    pub name: String,
    pub events: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Empty for periods before the first `section` line.
    pub name: String,
    pub periods: Vec<Period>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    pub title: Option<String>,
    pub sections: Vec<Section>,
}

impl Timeline {
    pub fn periods(&self) -> usize {
        self.sections.iter().map(|s| s.periods.len()).sum()
    }

    pub fn events(&self) -> usize {
        self.sections
            .iter()
            .flat_map(|s| &s.periods)
            .map(|p| p.events.len())
            .sum()
    }

    /// Sections were named (a band is drawn for each).
    pub fn has_sections(&self) -> bool {
        self.sections.iter().any(|s| !s.name.is_empty())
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

pub fn parse(src: &str) -> Result<Timeline, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head != "timeline" {
        return Err(if head.split_whitespace().next() == Some("timeline") {
            // `timeline LR` and other options are outside the subset.
            Error::Unsupported {
                line: head_line + 1,
            }
        } else {
            Error::UnsupportedType
        });
    }
    let mut t = Timeline {
        title: None,
        sections: Vec::new(),
    };
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        if let Some(title) = line.strip_prefix("title ") {
            t.title = Some(cut(title)).filter(|t| !t.is_empty());
            continue;
        }
        if let Some(s) = line.strip_prefix("section ") {
            if t.sections.len() >= MAX_SECTIONS {
                return Err(Error::TooLarge);
            }
            t.sections.push(Section {
                name: cut(s),
                periods: Vec::new(),
            });
            continue;
        }
        let mut parts = line.split(':');
        let first = parts.next().unwrap_or("").trim();
        let events: Vec<String> = parts.map(cut).filter(|e| !e.is_empty()).collect();
        if t.events() + events.len() > MAX_EVENTS {
            return Err(Error::TooLarge);
        }
        if first.is_empty() {
            // `: event` continues the period above.
            let Some(p) = t.sections.last_mut().and_then(|s| s.periods.last_mut()) else {
                return Err(bad);
            };
            if events.is_empty() {
                return Err(bad);
            }
            p.events.extend(events);
            continue;
        }
        if t.periods() >= MAX_PERIODS {
            return Err(Error::TooLarge);
        }
        if t.sections.is_empty() {
            t.sections.push(Section {
                name: String::new(),
                periods: Vec::new(),
            });
        }
        if let Some(s) = t.sections.last_mut() {
            s.periods.push(Period {
                name: cut(first),
                events,
            });
        }
    }
    // Sections without periods add nothing to draw.
    t.sections.retain(|s| !s.periods.is_empty());
    if t.periods() == 0 {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_periods_events_continuations_and_sections() {
        let t = parse(
            "timeline\n  title History of Social Media\n  2002 : LinkedIn\n  2004 : Facebook : Google\n       : Orkut\n  section Later\n  2005 : YouTube\n",
        )
        .unwrap();
        assert_eq!(t.title.as_deref(), Some("History of Social Media"));
        assert_eq!(t.sections.len(), 2);
        assert_eq!(t.sections[0].name, "");
        assert_eq!(t.sections[1].name, "Later");
        assert_eq!(t.periods(), 3);
        assert_eq!(t.events(), 5);
        assert_eq!(
            t.sections[0].periods[1].events,
            ["Facebook", "Google", "Orkut"]
        );
        assert!(t.has_sections());
        // A period with no events is allowed.
        assert_eq!(parse("timeline\n2020\n").unwrap().events(), 0);
    }

    #[test]
    fn rejects_malformed_and_oversized_timelines() {
        assert_eq!(
            parse("timeline\n: orphan event\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("timeline\ntitle Only\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(
            parse("timeline LR\n2020 : a\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(parse("pie\n\"a\": 1"), Err(Error::UnsupportedType));
        let many: String = (0..=MAX_PERIODS).map(|i| format!("{i} : e\n")).collect();
        assert_eq!(parse(&format!("timeline\n{many}")), Err(Error::TooLarge));
        let events: String = (0..=MAX_EVENTS).map(|i| format!(": e{i}\n")).collect();
        assert_eq!(
            parse(&format!("timeline\n2020 : start\n{events}")),
            Err(Error::TooLarge)
        );
    }

    #[test]
    fn long_labels_are_cut() {
        let long = "x".repeat(MAX_LABEL_CHARS + 10);
        let t = parse(&format!("timeline\n{long} : {long}\n")).unwrap();
        assert!(t.sections[0].periods[0].name.ends_with('…'));
        assert!(t.sections[0].periods[0].events[0].ends_with('…'));
    }
}
