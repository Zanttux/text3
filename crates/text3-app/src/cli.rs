//! Command line: `text3 [--diff LEFT RIGHT] [FILE…]`, `--version`, `--help`.
//! Paths are taken literally (no shell interpolation); `--` ends options so
//! a file whose name starts with `--` can still be opened.
//!
//! On macOS, Cocoa's user-default arguments (`-AppleLanguages "(fi)"`,
//! `-AppleLocale fi_FI`, `-NSDocumentRevisionsDebugMode YES`: a single
//! dash, a capitalised key and one value) and the launcher's legacy
//! `-psn_…` are passed over: Cocoa reads them itself (#611).
//! `-AppleLanguages` also chooses the interface language for that run.

use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    /// Files to open.
    pub paths: Vec<PathBuf>,
    /// Open both and show them side by side.
    pub diff: Option<(PathBuf, PathBuf)>,
    /// macOS `-AppleLanguages (fi, en)`: interface languages for this
    /// run, ahead of the setting, which is left as it is.
    pub languages: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Parsed {
    Run(Cli),
    Version,
    Help,
    /// `--register`: add Text³ to the file manager's Open With.
    Register,
    /// `--unregister`: undo `--register`.
    Unregister,
    /// `--default-apps[=groups]`: make Text³ the default app for the
    /// listed file type groups (default: the preselected ones).
    DefaultApps(Option<String>),
    /// The offending argument.
    Unknown(String),
    /// `--diff` without two paths.
    DiffNeedsTwo,
}

pub fn parse(args: impl IntoIterator<Item = OsString>) -> Parsed {
    parse_for(args, cfg!(target_os = "macos"))
}

/// A Cocoa user-default key as an argument: `-` and a name in Apple's
/// or Cocoa's namespace (`-AppleLanguages`, `-NSDocumentRevisionsDebugMode`).
fn cocoa_key(s: &str) -> Option<&str> {
    let key = s.strip_prefix('-')?;
    let name = key
        .strip_prefix("Apple")
        .or_else(|| key.strip_prefix("NS"))?;
    (name.starts_with(|c: char| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.'))
    .then_some(key)
}

/// The languages in an `-AppleLanguages` value: a property-list array
/// such as `(fi)` or `("fi-FI", en)`, or a bare `fi`.
fn apple_languages(value: &str) -> Vec<String> {
    let v = value.trim();
    let v = v
        .strip_prefix('(')
        .and_then(|v| v.strip_suffix(')'))
        .unwrap_or(v);
    v.split(',')
        .map(|l| l.trim().trim_matches('"').trim())
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The interface languages to ask for, in order: `-AppleLanguages` from
/// the command line, then `env` (TEXT3_LOCALE), the setting and the
/// system's. The first two are for this run only; nothing is saved.
pub fn requested_languages(
    cli: Option<&Cli>,
    env: Option<String>,
    setting: Option<String>,
    system: impl IntoIterator<Item = String>,
) -> Vec<String> {
    cli.map(|c| c.languages.clone())
        .unwrap_or_default()
        .into_iter()
        .chain(env)
        .chain(setting)
        .chain(system)
        .collect()
}

/// [`parse`], with Cocoa's arguments passed over when `cocoa` is set.
fn parse_for(args: impl IntoIterator<Item = OsString>, cocoa: bool) -> Parsed {
    let mut cli = Cli::default();
    let mut args = args.into_iter().peekable();
    let mut options = true;
    while let Some(a) = args.next() {
        if options && let Some(s) = a.to_str() {
            match s {
                "--" => {
                    options = false;
                    continue;
                }
                "--version" | "-V" => return Parsed::Version,
                "--help" | "-h" => return Parsed::Help,
                "--register" => return Parsed::Register,
                "--unregister" => return Parsed::Unregister,
                "--default-apps" => return Parsed::DefaultApps(None),
                s if s.starts_with("--default-apps=") => {
                    return Parsed::DefaultApps(Some(s["--default-apps=".len()..].to_owned()));
                }
                "--diff" | "-d" => {
                    let (Some(l), Some(r)) = (args.next(), args.next()) else {
                        return Parsed::DiffNeedsTwo;
                    };
                    cli.diff = Some((l.into(), r.into()));
                    continue;
                }
                s if cocoa && s.starts_with("-psn_") => continue,
                s if cocoa && cocoa_key(s).is_some() => {
                    // The value is the next argument, never an option.
                    let Some(value) = args.next_if(|v| !v.to_string_lossy().starts_with('-'))
                    else {
                        return Parsed::Unknown(s.to_owned());
                    };
                    if cocoa_key(s) == Some("AppleLanguages") {
                        cli.languages = apple_languages(&value.to_string_lossy());
                    }
                    continue;
                }
                s if s.starts_with('-') && s.len() > 1 => return Parsed::Unknown(s.to_owned()),
                _ => {}
            }
        }
        cli.paths.push(a.into());
    }
    Parsed::Run(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(args: &[&str]) -> Parsed {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn parses() {
        assert_eq!(p(&[]), Parsed::Run(Cli::default()));
        assert_eq!(
            p(&["a.txt", "b.txt"]),
            Parsed::Run(Cli {
                paths: vec!["a.txt".into(), "b.txt".into()],
                diff: None,
                ..Cli::default()
            })
        );
        assert_eq!(
            p(&["--diff", "old", "new", "x"]),
            Parsed::Run(Cli {
                paths: vec!["x".into()],
                diff: Some(("old".into(), "new".into())),
                ..Cli::default()
            })
        );
        assert_eq!(p(&["--diff", "old"]), Parsed::DiffNeedsTwo);
        assert_eq!(p(&["--version"]), Parsed::Version);
        assert_eq!(p(&["-h"]), Parsed::Help);
        assert_eq!(p(&["--register"]), Parsed::Register);
        assert_eq!(p(&["--unregister"]), Parsed::Unregister);
        assert_eq!(p(&["--default-apps"]), Parsed::DefaultApps(None));
        assert_eq!(
            p(&["--default-apps=plain,code"]),
            Parsed::DefaultApps(Some("plain,code".into()))
        );
        assert_eq!(p(&["--nope"]), Parsed::Unknown("--nope".into()));
        assert_eq!(
            p(&["--", "--nope", "-"]),
            Parsed::Run(Cli {
                paths: vec!["--nope".into(), "-".into()],
                diff: None,
                ..Cli::default()
            })
        );
    }

    fn cocoa(args: &[&str], on: bool) -> Parsed {
        parse_for(args.iter().map(OsString::from), on)
    }

    /// `open Text³.app --args -AppleLanguages "(fi)"` (#611): Cocoa's
    /// user-default arguments are passed over on macOS, and the
    /// languages are kept for this run; elsewhere they stay unknown.
    #[test]
    fn cocoa_user_defaults_are_passed_over_on_macos() {
        let run = |paths: &[&str], languages: &[&str]| {
            Parsed::Run(Cli {
                paths: paths.iter().map(PathBuf::from).collect(),
                diff: None,
                languages: languages.iter().map(|l| (*l).to_owned()).collect(),
            })
        };
        assert_eq!(cocoa(&["-AppleLanguages", "(fi)"], true), run(&[], &["fi"]));
        assert_eq!(
            cocoa(
                &["a.txt", "-AppleLanguages", "(\"fi-FI\", en)", "b.txt"],
                true
            ),
            run(&["a.txt", "b.txt"], &["fi-FI", "en"])
        );
        assert_eq!(cocoa(&["-AppleLanguages", "de"], true), run(&[], &["de"]));
        assert_eq!(
            cocoa(
                &[
                    "-AppleLocale",
                    "fi_FI",
                    "-NSDocumentRevisionsDebugMode",
                    "YES",
                    "-ApplePersistenceIgnoreState",
                    "YES",
                    "-psn_0_12345",
                    "x"
                ],
                true
            ),
            run(&["x"], &[])
        );
        // A key without its value, a lower-case or double-dash one, and
        // anything after `--` are not Cocoa's.
        assert_eq!(
            cocoa(&["-AppleLanguages"], true),
            Parsed::Unknown("-AppleLanguages".into())
        );
        assert_eq!(
            cocoa(&["-nope", "x"], true),
            Parsed::Unknown("-nope".into())
        );
        // Only Apple's and Cocoa's keys, and never an option as a value.
        assert_eq!(
            cocoa(&["-Readme", "notes.txt"], true),
            Parsed::Unknown("-Readme".into())
        );
        assert_eq!(
            cocoa(&["-Apple", "x"], true),
            Parsed::Unknown("-Apple".into())
        );
        assert_eq!(
            cocoa(&["-NSFoo", "-NSBar", "YES"], true),
            Parsed::Unknown("-NSFoo".into())
        );
        assert_eq!(
            cocoa(&["-AppleLanguages", "-h"], true),
            Parsed::Unknown("-AppleLanguages".into())
        );
        assert_eq!(
            cocoa(&["--AppleLanguages", "(fi)"], true),
            Parsed::Unknown("--AppleLanguages".into())
        );
        assert_eq!(cocoa(&["-V"], true), Parsed::Version);
        assert_eq!(
            cocoa(&["--", "-AppleLocale", "fi_FI"], true),
            run(&["-AppleLocale", "fi_FI"], &[])
        );
        // Other systems.
        assert_eq!(
            cocoa(&["-AppleLanguages", "(fi)"], false),
            Parsed::Unknown("-AppleLanguages".into())
        );
        assert_eq!(
            cocoa(&["-psn_0_12345"], false),
            Parsed::Unknown("-psn_0_12345".into())
        );
    }

    /// `-AppleLanguages` wins over the setting and the system for the run.
    #[test]
    fn apple_languages_choose_the_interface_language() {
        let Parsed::Run(cli) = cocoa(&["-AppleLanguages", "(fi)"], true) else {
            panic!("runs");
        };
        let ask = |cli: Option<&Cli>| {
            requested_languages(cli, None, Some("de-DE".into()), ["sv-SE".to_owned()])
        };
        let locale = |want: Vec<String>| {
            let refs: Vec<&str> = want.iter().map(String::as_str).collect();
            text3_i18n::Localizer::new(&refs).unwrap().locale()
        };
        assert_eq!(locale(ask(Some(&cli))), "fi-FI");
        // It beats TEXT3_LOCALE too.
        let with_env = requested_languages(Some(&cli), Some("de-DE".into()), None, []);
        assert_eq!(locale(with_env), "fi-FI");
        assert_eq!(locale(ask(Some(&Cli::default()))), "de-DE");
        assert_eq!(locale(ask(None)), "de-DE");
    }
}
