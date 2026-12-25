//! When the one-time "Support Text³" note is shown (#917).
//!
//! The note appears at most once per new version, never on a first
//! install, never after the person opted out. Nothing here touches the
//! network or does any work beyond comparing two short strings.

use crate::update::Version;

/// Whether to show the support note at start-up.
///
/// - `prev_seen`: the version recorded when the note last had its turn
///   (`None` on a first install, or before this setting existed).
/// - `current`: this build's version.
/// - `opted_out`: "Don't show this again" / Settings › General.
/// - `first_run_pending`: the first-start Set Up window opens now.
///
/// Downgrades, equal versions and versions that do not parse never show it.
pub fn should_show_support(
    prev_seen: Option<&str>,
    current: &str,
    opted_out: bool,
    first_run_pending: bool,
) -> bool {
    if opted_out || first_run_pending {
        return false;
    }
    let (Some(prev), Some(now)) = (prev_seen.and_then(Version::parse), Version::parse(current))
    else {
        return false;
    };
    now.is_newer_than(&prev)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_the_note_shows() {
        // (prev_seen, current, opted_out, first_run_pending, shown)
        let table: [(Option<&str>, &str, bool, bool, bool); 12] = [
            (None, "0.3.0", false, false, false),
            (None, "0.3.0", false, true, false),
            (Some("0.2.5"), "0.3.0", false, false, true),
            (Some("0.2.5"), "0.2.6", false, false, true),
            (Some("0.2.5"), "0.2.5", false, false, false),
            (Some("0.3.0"), "0.2.5", false, false, false),
            (Some("0.2.5"), "0.3.0", true, false, false),
            (Some("0.2.5"), "0.3.0", false, true, false),
            (Some("0.2.5-nightly.1"), "0.2.5", false, false, true),
            (Some("0.2.5"), "0.2.5-dev.1", false, false, false),
            (Some("junk"), "0.3.0", false, false, false),
            (Some("0.2.5"), "junk", false, false, false),
        ];
        for (prev, cur, off, first, want) in table {
            assert_eq!(
                should_show_support(prev, cur, off, first),
                want,
                "{prev:?} -> {cur} off={off} first={first}"
            );
        }
    }
}
