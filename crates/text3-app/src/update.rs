//! Checking for a newer release on GitHub.
//!
//! This only *checks*: it never downloads or runs anything. The user is
//! shown the release page and installs it themselves. Automatic install
//! waits for signed releases and an update manifest (docs/RELEASE.md).
//!
//! Network use is opt-in or user-initiated (PRIVACY.md). The request sends
//! no identifying data beyond a generic `Text3/<version>` user agent.
//!
//! Two channels (#295, D38): stable compares version numbers with the
//! newest versioned release; nightly compares this build's commit and
//! build time with the rolling `nightly` pre-release.

use std::time::Duration;

use crate::settings::UpdateChannel;

/// All releases, newest first. Not `/releases/latest`: GitHub leaves
/// pre-releases out of it, and every release so far is a pre-release, so
/// it answered 404 ("no releases") forever.
pub const RELEASES_API: &str = "https://api.github.com/repos/Zanttux/text3/releases?per_page=30";
/// The rolling pre-release that every push to main replaces (D23).
pub const NIGHTLY_API: &str = "https://api.github.com/repos/Zanttux/text3/releases/tags/nightly";
/// Release pages we are willing to send the user to.
const RELEASE_PAGE_PREFIXES: [&str; 1] = ["https://github.com/Zanttux/text3/releases/"];
const MAX_RESPONSE: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Pre-release identifier (`-beta.1`); `None` sorts after any
    /// pre-release of the same numbers.
    pub pre: Option<String>,
}

impl Version {
    /// Parse `1.2.3`, `v1.2.3` or `1.2.3-beta.1` (build metadata ignored).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('v');
        let s = s.split('+').next()?;
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_owned())),
            Some(_) => return None,
            None => (s, None),
        };
        let mut it = core.split('.').map(|n| n.parse::<u64>().ok());
        let v = Version {
            major: it.next()??,
            minor: it.next()??,
            patch: it.next()??,
            pre,
        };
        it.next().is_none().then_some(v)
    }

    /// Semantic-version ordering: equal numbers with a pre-release sort
    /// before the release.
    pub fn is_newer_than(&self, other: &Version) -> bool {
        let nums = |v: &Version| (v.major, v.minor, v.patch);
        match nums(self).cmp(&nums(other)) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => match (&self.pre, &other.pre) {
                (None, Some(_)) => true,
                (Some(a), Some(b)) => cmp_pre(a, b) == std::cmp::Ordering::Greater,
                _ => false,
            },
        }
    }
}

/// SemVer §11 pre-release order: dot-separated identifiers, numeric ones
/// compare as numbers and sort before alphanumeric ones, and a shorter
/// list sorts first when all shared identifiers are equal.
fn cmp_pre(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let numeric = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    let mut x = a.split('.');
    let mut y = b.split('.');
    loop {
        match (x.next(), y.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(p), Some(q)) => {
                let o = match (numeric(p), numeric(q)) {
                    (true, true) => {
                        // Compare by length after trimming zeros: no overflow.
                        let (p, q) = (p.trim_start_matches('0'), q.trim_start_matches('0'));
                        p.len().cmp(&q.len()).then_with(|| p.cmp(q))
                    }
                    (true, false) => Ordering::Less,
                    (false, true) => Ordering::Greater,
                    (false, false) => p.cmp(q),
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub tag: String,
    /// The release page on github.com (validated prefix).
    pub page: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    UpToDate,
    Available(Release),
    /// A nightly build newer than this one.
    NightlyAvailable(Nightly),
    /// The project has not published a release yet.
    NoReleases,
}

/// What a published build knows about itself (set by build.rs for builds
/// that GitHub Actions makes from a push; local builds have none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Build {
    /// The full commit hash it was built from.
    pub commit: &'static str,
    /// Unix time of the build.
    pub time: u64,
    /// Built from main for the `nightly` pre-release.
    pub nightly: bool,
}

/// This executable's [`Build`], if it is a published one.
pub fn this_build() -> Option<Build> {
    Some(Build {
        commit: option_env!("TEXT3_BUILD_COMMIT")?,
        time: option_env!("TEXT3_BUILD_TIME")?.parse().ok()?,
        nightly: option_env!("TEXT3_BUILD_NIGHTLY") == Some("1"),
    })
}

/// The `nightly` pre-release as GitHub describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nightly {
    /// The commit it was built from (`target_commitish`).
    pub commit: String,
    /// Unix time it was published.
    pub published: u64,
    /// The release page on github.com (validated prefix).
    pub page: String,
}

impl Nightly {
    /// The publishing date, `YYYY-MM-DD` (UTC): nightly builds have no
    /// meaningful version, so notices name the date.
    pub fn date(&self) -> String {
        let (y, m, d) = civil_from_days((self.published / 86_400) as i64);
        format!("{y:04}-{m:02}-{d:02}")
    }
}

/// Parse GitHub's description of the `nightly` release.
pub fn parse_nightly(json: &str) -> Result<Nightly, UpdateError> {
    use text3_tools::json::{Node, tree};
    let root = tree(json).map_err(|_| UpdateError::Invalid)?;
    let Node::Object(members) = &root else {
        return Err(UpdateError::Invalid);
    };
    let string = |key: &str| {
        members.iter().find_map(|(k, v)| match v {
            Node::Scalar(s) if k == &format!("\"{key}\"") && s.starts_with('"') => {
                Some(s.trim_matches('"').to_owned())
            }
            _ => None,
        })
    };
    if string("tag_name").as_deref() != Some("nightly") {
        return Err(UpdateError::Invalid);
    }
    let commit = string("target_commitish").ok_or(UpdateError::Invalid)?;
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(UpdateError::Invalid);
    }
    let published = string("published_at")
        .or_else(|| string("created_at"))
        .as_deref()
        .and_then(parse_utc)
        .ok_or(UpdateError::Invalid)?;
    let page = string("html_url").ok_or(UpdateError::Invalid)?;
    if !RELEASE_PAGE_PREFIXES.iter().any(|p| page.starts_with(p)) || page.contains(['"', '\\', ' '])
    {
        return Err(UpdateError::Invalid);
    }
    Ok(Nightly {
        commit: commit.to_ascii_lowercase(),
        published,
        page,
    })
}

/// Compare the `nightly` release with this build. The same commit is up
/// to date; another one is newer when it was published after this build
/// was made. A build that does not know its commit (local builds) is
/// told about any nightly.
pub fn nightly_status(build: Option<Build>, nightly: Nightly) -> Status {
    match build {
        Some(b) if b.commit.eq_ignore_ascii_case(&nightly.commit) => Status::UpToDate,
        Some(b) if nightly.published <= b.time => Status::UpToDate,
        _ => Status::NightlyAvailable(nightly),
    }
}

/// `2026-12-01T10:20:30Z` → Unix time. Only the UTC form GitHub sends.
fn parse_utc(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if b.len() != 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[19] != b'Z' {
        return None;
    }
    let num = |r: std::ops::Range<usize>| s.get(r)?.parse::<u32>().ok();
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, sec) = (num(11..13)?, num(14..16)?, num(17..19)?);
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    let days = days_from_civil(y as i64, mo, d);
    u64::try_from(days * 86_400 + i64::from(h * 3600 + mi * 60 + sec)).ok()
}

/// Days since 1970-01-01 (H. Hinnant's civil calendar algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = i64::from((m + 9) % 12);
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The inverse of [`days_from_civil`].
pub(crate) fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateError {
    Network(String),
    /// The response was not the expected release information.
    Invalid,
}

/// Extract the release from one GitHub release object.
pub fn parse_release(json: &str) -> Result<Release, UpdateError> {
    let root = text3_tools::json::tree(json).map_err(|_| UpdateError::Invalid)?;
    release_from(&root)
}

/// The newest published release in GitHub's release list: drafts and
/// tags that are not versions (the rolling `nightly`) are skipped;
/// pre-releases count, since every Text³ release is one for now.
/// `Ok(None)` when the list holds no such release.
pub fn parse_releases(json: &str) -> Result<Option<Release>, UpdateError> {
    use text3_tools::json::{Node, tree};
    let root = tree(json).map_err(|_| UpdateError::Invalid)?;
    let Node::Array(items) = &root else {
        return Err(UpdateError::Invalid);
    };
    let mut best: Option<Release> = None;
    for item in items {
        if is_draft(item) {
            continue;
        }
        let Ok(r) = release_from(item) else {
            continue;
        };
        if best
            .as_ref()
            .is_none_or(|b| r.version.is_newer_than(&b.version))
        {
            best = Some(r);
        }
    }
    Ok(best)
}

fn is_draft(node: &text3_tools::json::Node) -> bool {
    use text3_tools::json::Node;
    matches!(node, Node::Object(m) if m.iter().any(|(k, v)| {
        k == "\"draft\"" && matches!(v, Node::Scalar(s) if s == "true")
    }))
}

fn release_from(root: &text3_tools::json::Node) -> Result<Release, UpdateError> {
    use text3_tools::json::Node;
    let Node::Object(members) = root else {
        return Err(UpdateError::Invalid);
    };
    let string = |key: &str| {
        members.iter().find_map(|(k, v)| match v {
            Node::Scalar(s) if k == &format!("\"{key}\"") && s.starts_with('"') => {
                Some(s.trim_matches('"').to_owned())
            }
            _ => None,
        })
    };
    let tag = string("tag_name").ok_or(UpdateError::Invalid)?;
    let page = string("html_url").ok_or(UpdateError::Invalid)?;
    let version = Version::parse(&tag).ok_or(UpdateError::Invalid)?;
    if !RELEASE_PAGE_PREFIXES.iter().any(|p| page.starts_with(p)) || page.contains(['"', '\\', ' '])
    {
        return Err(UpdateError::Invalid);
    }
    Ok(Release { version, tag, page })
}

/// Compare the published release with the running version.
pub fn status(current: &str, release: Release) -> Status {
    match Version::parse(current) {
        Some(cur) if release.version.is_newer_than(&cur) => Status::Available(release),
        _ => Status::UpToDate,
    }
}

/// Ask GitHub for the newest build on `channel` (blocking; call off the UI
/// thread). [`UpdateChannel::Off`] asks for stable releases: a manual
/// check with automatic checks turned off.
pub fn check(
    current: &str,
    channel: UpdateChannel,
    build: Option<Build>,
) -> Result<Status, UpdateError> {
    match channel {
        // No `nightly` release is a gap while main's Package run replaces
        // it (delete, then create): a network-style error, so a manual
        // check says to try again rather than "no releases".
        UpdateChannel::Nightly => {
            let body = fetch(NIGHTLY_API, current)?
                .ok_or_else(|| UpdateError::Network("HTTP 404".into()))?;
            Ok(nightly_status(build, parse_nightly(&body)?))
        }
        UpdateChannel::Stable | UpdateChannel::Off => {
            let body = fetch(RELEASES_API, current)?
                .ok_or_else(|| UpdateError::Network("HTTP 404".into()))?;
            Ok(match parse_releases(&body)? {
                Some(release) => status(current, release),
                None => Status::NoReleases,
            })
        }
    }
}

/// One GET with a 15 s limit and a 1 MiB response limit; `None` for 404.
fn fetch(url: &str, current: &str) -> Result<Option<String>, UpdateError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .http_status_as_error(false)
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .header("User-Agent", &format!("Text3/{current}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| UpdateError::Network(e.to_string()))?;
    match resp.status().as_u16() {
        200 => {}
        404 => return Ok(None),
        code => return Err(UpdateError::Network(format!("HTTP {code}"))),
    }
    resp.body_mut()
        .with_config()
        .limit(MAX_RESPONSE)
        .read_to_string()
        .map(Some)
        .map_err(|e| UpdateError::Network(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parsing_and_order() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("0.0.2").is_newer_than(&v("0.0.1")));
        assert!(v("v0.1.0").is_newer_than(&v("0.0.9")));
        assert!(v("1.0.0").is_newer_than(&v("1.0.0-rc.1")));
        assert!(!v("1.0.0-rc.1").is_newer_than(&v("1.0.0")));
        assert!(v("1.0.0-rc.2").is_newer_than(&v("1.0.0-rc.1")));
        assert!(!v("0.0.1").is_newer_than(&v("0.0.1")));
        assert_eq!(v("1.2.3+build.5"), v("1.2.3"));
        // SemVer §11: numeric identifiers compare as numbers (#925).
        assert!(v("1.0.0-nightly.10").is_newer_than(&v("1.0.0-nightly.9")));
        assert!(!v("1.0.0-nightly.9").is_newer_than(&v("1.0.0-nightly.10")));
        assert!(v("1.0.0-rc.1.1").is_newer_than(&v("1.0.0-rc.1")));
        assert!(v("1.0.0-rc.x").is_newer_than(&v("1.0.0-rc.99")));
        assert!(v("1.0.0-beta").is_newer_than(&v("1.0.0-alpha")));
        assert!(!v("1.0.0-rc.007").is_newer_than(&v("1.0.0-rc.7")));
        for bad in ["", "1", "1.2", "1.2.3.4", "a.b.c", "1.2.3-", "-1.0.0"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_github_release_json() {
        let json = r#"{"url":"x","html_url":"https://github.com/Zanttux/text3/releases/tag/v0.1.0","tag_name":"v0.1.0","draft":false,"assets":[]}"#;
        let r = parse_release(json).unwrap();
        assert_eq!(r.tag, "v0.1.0");
        assert!(matches!(status("0.0.1", r.clone()), Status::Available(_)));
        assert_eq!(status("0.1.0", r), Status::UpToDate);
    }

    /// The shape GitHub returns today: only pre-releases plus `nightly`.
    #[test]
    fn picks_the_newest_versioned_release_from_the_list() {
        let page = |t: &str| format!("https://github.com/Zanttux/text3/releases/tag/{t}");
        let item = |t: &str, pre: bool, draft: bool| {
            format!(
                r#"{{"tag_name":"{t}","html_url":"{}","prerelease":{pre},"draft":{draft}}}"#,
                page(t)
            )
        };
        let json = format!(
            "[{},{},{},{},{}]",
            item("nightly", true, false),
            item("v0.2.1", true, false),
            item("v0.3.0", true, true),
            item("v0.2.0", true, false),
            item("v0.1.0", true, false),
        );
        let r = parse_releases(&json).unwrap().unwrap();
        assert_eq!(r.tag, "v0.2.1", "drafts and nightly skipped");
        assert!(matches!(status("0.2.0", r.clone()), Status::Available(_)));
        assert_eq!(status("0.2.1", r), Status::UpToDate);
        assert_eq!(parse_releases("[]").unwrap(), None);
        let only_nightly = format!("[{}]", item("nightly", true, false));
        assert_eq!(parse_releases(&only_nightly).unwrap(), None);
        for bad in ["not json", "{}", r#"{"tag_name":"v1.0.0"}"#] {
            assert_eq!(parse_releases(bad), Err(UpdateError::Invalid), "{bad}");
        }
        let hostile = r#"[{"tag_name":"v9.0.0","html_url":"https://evil.example/releases/x"}]"#;
        assert_eq!(parse_releases(hostile).unwrap(), None, "bad page ignored");
    }

    /// Release pages under the current repository name are accepted.
    #[test]
    fn accepts_release_pages_of_the_text3_repository() {
        let json = r#"{"tag_name":"v0.3.0","html_url":"https://github.com/Zanttux/text3/releases/tag/v0.3.0"}"#;
        let r = parse_release(json).unwrap();
        assert_eq!(
            r.page,
            "https://github.com/Zanttux/text3/releases/tag/v0.3.0"
        );
    }

    const SHA_A: &str = "45a251b0123456789abcdef0123456789abcdef0";
    const SHA_B: &str = "b34ca490123456789abcdef0123456789abcdef0";

    fn nightly_json(sha: &str, published: &str) -> String {
        format!(
            r#"{{"tag_name":"nightly","target_commitish":"{sha}","prerelease":true,"created_at":"2026-11-30T23:50:00Z","published_at":"{published}","html_url":"https://github.com/Zanttux/text3/releases/tag/nightly","assets":[]}}"#
        )
    }

    #[test]
    fn utc_times_and_dates() {
        assert_eq!(parse_utc("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_utc("2026-12-01T10:20:30Z"), Some(1_796_120_430));
        assert_eq!(parse_utc("2024-02-29T00:00:00Z"), Some(1_709_164_800));
        for bad in [
            "",
            "2026-12-01",
            "2026-13-01T00:00:00Z",
            "2026-12-01T10:20:30+02:00",
        ] {
            assert_eq!(parse_utc(bad), None, "{bad}");
        }
        for days in [0, 59, 60, 365, 11_016, 20_788, 20_423] {
            let (y, m, d) = civil_from_days(days);
            assert_eq!(days_from_civil(y, m, d), days);
        }
    }

    /// Nightly: the same commit is current; another commit published after
    /// this build was made is newer, and the notice names its date.
    #[test]
    fn nightly_comparison() {
        let n = parse_nightly(&nightly_json(SHA_B, "2026-12-01T10:20:30Z")).unwrap();
        assert_eq!(n.commit, SHA_B);
        assert_eq!(n.date(), "2026-12-01");
        let build = |commit, time| {
            Some(Build {
                commit,
                time,
                nightly: true,
            })
        };
        let built_before = 1_796_120_430 - 3600;
        assert_eq!(
            nightly_status(build(SHA_A, built_before), n.clone()),
            Status::NightlyAvailable(n.clone())
        );
        // This build is that nightly (GitHub may send capitals).
        let upper = SHA_B.to_ascii_uppercase().leak();
        assert_eq!(
            nightly_status(build(upper, built_before), n.clone()),
            Status::UpToDate
        );
        // Built after the published nightly: nothing newer to get.
        assert_eq!(
            nightly_status(build(SHA_A, 1_796_120_430 + 60), n.clone()),
            Status::UpToDate
        );
        // A local build knows no commit: any nightly is offered.
        assert!(matches!(
            nightly_status(None, n),
            Status::NightlyAvailable(_)
        ));
    }

    #[test]
    fn rejects_unexpected_nightly_responses() {
        let ok = nightly_json(SHA_A, "2026-12-01T10:20:30Z");
        assert!(parse_nightly(&ok).is_ok());
        for bad in [
            "not json".to_owned(),
            "[]".to_owned(),
            ok.replace(r#""tag_name":"nightly""#, r#""tag_name":"v1.0.0""#),
            ok.replace(SHA_A, "main"),
            ok.replace("2026-12-01T10:20:30Z", "yesterday")
                .replace("2026-11-30T23:50:00Z", "yesterday"),
            ok.replace("https://github.com/Zanttux/text3/", "https://evil.example/"),
        ] {
            assert_eq!(parse_nightly(&bad), Err(UpdateError::Invalid), "{bad}");
        }
    }

    #[test]
    fn rejects_unexpected_or_hostile_responses() {
        for json in [
            "not json",
            "[]",
            r#"{"tag_name":"v1.0.0"}"#,
            r#"{"tag_name":"v1.0.0","html_url":"https://evil.example/releases/x"}"#,
            r#"{"tag_name":"latest","html_url":"https://github.com/Zanttux/text3/releases/x"}"#,
            r#"{"tag_name":"v1.0.0","html_url":"https://github.com/Zanttux/text3/releases/x\" onclick"}"#,
            r#"{"tag_name":"v1.0.0","html_url":"https://github.com/Zanttux/text3-evil/releases/x"}"#,
        ] {
            assert_eq!(parse_release(json), Err(UpdateError::Invalid), "{json}");
        }
    }
}
