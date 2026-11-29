//! Mermaid `journey` (user journey): `title …`, `section …` and tasks
//! `Task name: score: Actor, Actor` with a score from 1 to 5.

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

pub const MAX_TASKS: usize = 100;
pub const MAX_SECTIONS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    /// 1 to 5, higher is better.
    pub score: u8,
    pub actors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub name: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Journey {
    pub title: Option<String>,
    pub sections: Vec<Section>,
}

impl Journey {
    pub fn tasks(&self) -> usize {
        self.sections.iter().map(|s| s.tasks.len()).sum()
    }

    /// Every actor once, in order of first appearance.
    pub fn actors(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in self.sections.iter().flat_map(|s| &s.tasks) {
            for a in &t.actors {
                if !out.contains(a) {
                    out.push(a.clone());
                }
            }
        }
        out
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

pub fn parse(src: &str) -> Result<Journey, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head != "journey" {
        return Err(if head.split_whitespace().next() == Some("journey") {
            Error::Unsupported {
                line: head_line + 1,
            }
        } else {
            Error::UnsupportedType
        });
    }
    let mut j = Journey {
        title: None,
        sections: Vec::new(),
    };
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        if let Some(t) = line.strip_prefix("title ") {
            j.title = Some(cut(t)).filter(|t| !t.is_empty());
            continue;
        }
        if let Some(s) = line.strip_prefix("section ") {
            if j.sections.len() >= MAX_SECTIONS {
                return Err(Error::TooLarge);
            }
            j.sections.push(Section {
                name: cut(s),
                tasks: Vec::new(),
            });
            continue;
        }
        let mut parts = line.splitn(3, ':');
        let (Some(name), Some(score)) = (parts.next(), parts.next()) else {
            return Err(bad);
        };
        let score: u8 = score.trim().parse().map_err(|_| bad)?;
        if !(1..=5).contains(&score) || name.trim().is_empty() {
            return Err(bad);
        }
        let actors = parts
            .next()
            .map(|a| a.split(',').map(cut).filter(|a| !a.is_empty()).collect())
            .unwrap_or_default();
        if j.sections.is_empty() {
            // Tasks before any section get an untitled one.
            j.sections.push(Section {
                name: String::new(),
                tasks: Vec::new(),
            });
        }
        if j.tasks() >= MAX_TASKS {
            return Err(Error::TooLarge);
        }
        if let Some(s) = j.sections.last_mut() {
            s.tasks.push(Task {
                name: cut(name),
                score,
                actors,
            });
        }
    }
    if j.tasks() == 0 {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    Ok(j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_tasks_and_actors() {
        let j = parse(
            "journey\n  title My working day\n  section Go to work\n    Make tea: 5: Me\n    Go upstairs: 3: Me, Cat\n  section Go home\n    Sit down: 5: Me\n",
        )
        .unwrap();
        assert_eq!(j.title.as_deref(), Some("My working day"));
        assert_eq!(j.sections.len(), 2);
        assert_eq!(j.tasks(), 3);
        assert_eq!(j.sections[0].tasks[1].actors, ["Me", "Cat"]);
        assert_eq!(j.actors(), ["Me", "Cat"]);
    }

    #[test]
    fn rejects_bad_scores_and_empty_journeys() {
        assert_eq!(
            parse("journey\nsection A\nT: 6: Me\n"),
            Err(Error::Unsupported { line: 3 })
        );
        assert_eq!(
            parse("journey\nsection A\nT: x\n"),
            Err(Error::Unsupported { line: 3 })
        );
        assert_eq!(
            parse("journey\ntitle Only\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert_eq!(parse("journey\nT: 2\n").unwrap().sections[0].name, "");
        assert_eq!(parse("pie\n\"a\": 1"), Err(Error::UnsupportedType));
    }
}
