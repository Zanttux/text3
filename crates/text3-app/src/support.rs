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
/// - `existing_install`: an earlier build already ran here (a first-start
///   question was answered), so a missing `prev_seen` is an upgrade from
///   a build without this setting, not a fresh install.
///
/// Downgrades, equal versions and versions that do not parse never show it.
pub fn should_show_support(
    prev_seen: Option<&str>,
    current: &str,
    opted_out: bool,
    first_run_pending: bool,
    existing_install: bool,
) -> bool {
    if opted_out || first_run_pending {
        return false;
    }
    let Some(now) = Version::parse(current) else {
        return false;
    };
    match prev_seen {
        None => existing_install,
        Some(p) => Version::parse(p).is_some_and(|prev| now.is_newer_than(&prev)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_the_note_shows() {
        // (prev_seen, current, opted_out, first_run_pending, existing, shown)
        #[allow(clippy::type_complexity)]
        let table: [(Option<&str>, &str, bool, bool, bool, bool); 15] = [
            (None, "0.3.0", false, false, false, false),
            (None, "0.3.0", false, true, false, false),
            (None, "0.3.0", false, false, true, true),
            (None, "0.3.0", true, false, true, false),
            (None, "junk", false, false, true, false),
            (Some("0.2.5"), "0.3.0", false, false, false, true),
            (Some("0.2.5"), "0.2.6", false, false, false, true),
            (Some("0.2.5"), "0.2.5", false, false, false, false),
            (Some("0.3.0"), "0.2.5", false, false, false, false),
            (Some("0.2.5"), "0.3.0", true, false, false, false),
            (Some("0.2.5"), "0.3.0", false, true, false, false),
            (Some("0.2.5-nightly.1"), "0.2.5", false, false, false, true),
            (Some("0.2.5"), "0.2.5-dev.1", false, false, false, false),
            (Some("junk"), "0.3.0", false, false, false, false),
            (Some("0.2.5"), "junk", false, false, false, false),
        ];
        for (prev, cur, off, first, existing, want) in table {
            assert_eq!(
                should_show_support(prev, cur, off, first, existing),
                want,
                "{prev:?} -> {cur} off={off} first={first} existing={existing}"
            );
        }
    }
}
