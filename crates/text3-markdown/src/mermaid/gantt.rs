//! Mermaid `gantt` charts, a subset: `title`, `dateFormat YYYY-MM-DD`
//! (only that format), `section`, and tasks `Name :[crit,] [active,]
//! [done,] [milestone,] [id,] start, end` where the start is a date or
//! `after id …` and the end a date or a duration in days (`3d`) or weeks
//! (`2w`). A task with only a duration starts when the previous one
//! ends. `axisFormat`, `todayMarker`, `tickInterval` and `excludes` are
//! read and ignored (`excludes` is reported, since it shifts dates);
//! `inclusiveEndDates` is unsupported.

use super::{Error, MAX_LABEL_CHARS, header_line, strip_comment};

pub const MAX_TASKS: usize = 200;
/// Longest span shown, in days (about ten years).
pub const MAX_SPAN_DAYS: i64 = 3653;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub section: usize,
    /// Days since 1970-01-01; `end` is exclusive (a one-day task ends the
    /// next day). Milestones have `start == end`.
    pub start: i64,
    pub end: i64,
    pub crit: bool,
    pub active: bool,
    pub done: bool,
    pub milestone: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gantt {
    pub title: Option<String>,
    pub sections: Vec<String>,
    pub tasks: Vec<Task>,
    /// `excludes` was given: weekends and holidays are not skipped here.
    pub excludes_ignored: bool,
}

impl Gantt {
    pub fn span(&self) -> (i64, i64) {
        let start = self.tasks.iter().map(|t| t.start).min().unwrap_or(0);
        let end = self.tasks.iter().map(|t| t.end).max().unwrap_or(0);
        (start, end)
    }
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of `days` since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `YYYY-MM-DD` as written in ISO dates.
pub fn iso(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn parse_date(s: &str) -> Option<i64> {
    let mut it = s.trim().split('-');
    let (y, m, d) = (it.next()?, it.next()?, it.next()?);
    if it.next().is_some() || y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i64, u32, u32) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    let days = days_from_civil(y, m, d);
    // Rejects 2026-02-30 and the like.
    (civil_from_days(days) == (y, m, d)).then_some(days)
}

fn parse_duration(s: &str) -> Option<i64> {
    let s = s.trim();
    let (n, unit) = s.split_at(s.len().checked_sub(1)?);
    let n: i64 = n.parse().ok()?;
    match unit {
        "d" => Some(n),
        "w" => Some(n * 7),
        _ => None,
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

pub fn parse(src: &str) -> Result<Gantt, Error> {
    let Some((head_line, head)) = header_line(src) else {
        return Err(Error::UnsupportedType);
    };
    if head.split_whitespace().next() != Some("gantt") {
        return Err(Error::UnsupportedType);
    }
    if head != "gantt" {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    let mut g = Gantt {
        title: None,
        sections: Vec::new(),
        tasks: Vec::new(),
        excludes_ignored: false,
    };
    let mut ids: Vec<(String, i64)> = Vec::new();
    for (i, raw) in src.lines().enumerate().skip(head_line + 1) {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let bad = Error::Unsupported { line: i + 1 };
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match word {
            "title" => {
                g.title = Some(cut(rest)).filter(|t| !t.is_empty());
                continue;
            }
            "dateFormat" => {
                if rest.trim() != "YYYY-MM-DD" {
                    return Err(bad);
                }
                continue;
            }
            "axisFormat" | "todayMarker" | "tickInterval" | "weekday" => continue,
            // It moves end dates; drawn wrong would be worse than the source.
            "inclusiveEndDates" => return Err(bad),
            "excludes" => {
                g.excludes_ignored = true;
                continue;
            }
            "section" => {
                g.sections.push(cut(rest));
                continue;
            }
            _ => {}
        }
        let Some((name, meta)) = line.split_once(':') else {
            return Err(bad);
        };
        let mut items: Vec<&str> = meta.split(',').map(str::trim).collect();
        let mut task = Task {
            name: cut(name),
            section: g.sections.len().saturating_sub(1),
            start: 0,
            end: 0,
            crit: false,
            active: false,
            done: false,
            milestone: false,
        };
        while let Some(first) = items.first() {
            match *first {
                "crit" => task.crit = true,
                "active" => task.active = true,
                "done" => task.done = true,
                "milestone" => task.milestone = true,
                _ => break,
            }
            items.remove(0);
        }
        let prev_end = g.tasks.last().map(|t| t.end);
        let start_of = |s: &str| -> Option<i64> {
            if let Some(after) = s.strip_prefix("after ") {
                let ends: Vec<i64> = after
                    .split_whitespace()
                    .map(|id| ids.iter().find(|(x, _)| x == id).map(|(_, e)| *e))
                    .collect::<Option<_>>()?;
                ends.into_iter().max()
            } else {
                parse_date(s)
            }
        };
        let (id, start, end) = match items.as_slice() {
            [end] => (None, prev_end.ok_or(bad)?, *end),
            [start, end] => (None, start_of(start).ok_or(bad)?, *end),
            [id, start, end] => (Some(*id), start_of(start).ok_or(bad)?, *end),
            _ => return Err(bad),
        };
        let end = match parse_duration(end) {
            Some(d) if d >= 0 => start + d,
            Some(_) => return Err(bad),
            // An end date includes its day.
            None => parse_date(end).ok_or(bad)? + 1,
        };
        if end < start {
            return Err(bad);
        }
        task.start = start;
        task.end = if task.milestone { start } else { end };
        if let Some(id) = id {
            ids.push((id.to_owned(), task.end));
        }
        if g.tasks.len() >= MAX_TASKS {
            return Err(Error::TooLarge);
        }
        g.tasks.push(task);
    }
    if g.tasks.is_empty() {
        return Err(Error::Unsupported {
            line: head_line + 1,
        });
    }
    let (s, e) = g.span();
    if e - s > MAX_SPAN_DAYS {
        return Err(Error::TooLarge);
    }
    Ok(g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(iso(days_from_civil(2024, 2, 29)), "2024-02-29");
        assert_eq!(iso(days_from_civil(2026, 11, 29) + 3), "2026-12-02");
        assert_eq!(parse_date("2026-02-30"), None);
    }

    #[test]
    fn tasks_with_dates_durations_and_after() {
        let g = parse(
            "gantt\n  title Plan\n  dateFormat YYYY-MM-DD\n  section A\n    Design :done, des, 2026-01-05, 3d\n    Build :active, b, after des, 2w\n    Review :crit, 4d\n  section B\n    Ship :milestone, after b, 0d\n    Docs : 2026-01-10, 2026-01-12\n",
        )
        .unwrap();
        assert_eq!(g.sections, ["A", "B"]);
        let t = &g.tasks;
        assert_eq!(iso(t[0].start), "2026-01-05");
        assert_eq!(t[1].start, t[0].end);
        assert_eq!(t[1].end - t[1].start, 14);
        assert_eq!(t[2].start, t[1].end, "duration only: after the previous");
        assert!(t[3].milestone && t[3].start == t[3].end && t[3].section == 1);
        assert_eq!(t[4].end - t[4].start, 3, "end dates include their day");
        assert!(t[0].done && t[1].active && t[2].crit);
    }

    #[test]
    fn rejects_other_formats_and_bad_rows() {
        assert_eq!(
            parse("gantt\ndateFormat DD-MM-YYYY\nA : 2026-01-01, 1d\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("gantt\nA : after x, 1d\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("gantt\nA : 2026-01-01, 2h\n"),
            Err(Error::Unsupported { line: 2 })
        );
        assert_eq!(
            parse("gantt\ntitle T\n"),
            Err(Error::Unsupported { line: 1 })
        );
        assert!(
            parse("gantt\nexcludes weekends\nA : 2026-01-01, 1d\n")
                .unwrap()
                .excludes_ignored
        );
        assert_eq!(
            parse("gantt\nA : 2000-01-01, 2020-01-01\n"),
            Err(Error::TooLarge)
        );
    }
}
