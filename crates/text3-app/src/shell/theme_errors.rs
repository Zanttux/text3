//! The words for user theme files that did not load (#479), shown under
//! Open Themes Folder in Settings › Appearance: `file, line n: reason`,
//! as the language menu words `.language` errors.

use crate::themes::{self, ParseError, ThemeError};

use super::Shell;

impl Shell {
    /// The localized text of a theme file's error.
    /// The line under the theme picker when the chosen user theme is hard
    /// to read (#966).
    pub(super) fn theme_contrast_note(&self) -> Option<String> {
        let low = self.chosen_entry()?.low_contrast?;
        Some(self.t(
            "theme-contrast-low",
            &[
                ("key", low.key.into()),
                ("background", "canvas".into()),
                ("ratio", low.ratio_text().into()),
                ("needed", low.needed.to_string().into()),
            ],
        ))
    }

    pub(super) fn theme_error(&self, e: &ThemeError) -> String {
        let file = |f: &String| ("file", f.clone().into());
        match e {
            ThemeError::Parse { file: f, error } => {
                let (line, reason) = match error {
                    ParseError::Name => return self.t("theme-error-name", &[file(f)]),
                    ParseError::Format { line } => (*line, self.t("theme-error-format", &[])),
                    ParseError::UnknownKey { line, key } => (
                        *line,
                        self.t("theme-error-key", &[("key", key.clone().into())]),
                    ),
                    ParseError::Color { line, key } => (
                        *line,
                        self.t("theme-error-color", &[("key", key.clone().into())]),
                    ),
                    ParseError::Style { line, key } => (
                        *line,
                        self.t("theme-error-style", &[("key", key.clone().into())]),
                    ),
                };
                self.t(
                    "theme-error-line",
                    &[
                        file(f),
                        ("line", (line as i64).into()),
                        ("reason", reason.into()),
                    ],
                )
            }
            ThemeError::TooLarge { file: f } => self.t(
                "theme-error-size",
                &[file(f), ("max", (themes::MAX_KB as i64).into())],
            ),
            ThemeError::Encoding { file: f } => self.t("theme-error-encoding", &[file(f)]),
            ThemeError::Read { file: f, reason } => self.t(
                "theme-error-read",
                &[file(f), ("reason", reason.clone().into())],
            ),
            ThemeError::TooMany { file: f } => self.t(
                "theme-error-too-many",
                &[file(f), ("max", (themes::MAX_FILES as i64).into())],
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use text3_app::settings::Settings;
    use text3_app::workspace::Workspace;
    use text3_i18n::Localizer;

    fn shell(locale: &str) -> Shell {
        Shell::new(
            Workspace::new(None),
            Localizer::new(&[locale]).unwrap(),
            Vec::new(),
            0,
            None,
            Settings::default(),
            None,
        )
    }

    fn parse(file: &str, error: ParseError) -> ThemeError {
        ThemeError::Parse {
            file: file.into(),
            error,
        }
    }

    /// Every kind maps to its `theme-error-*` text, with the line where
    /// there is one.
    #[test]
    fn theme_errors_read_in_words() {
        let s = shell("en-US");
        let text = |e: ThemeError| s.theme_error(&e);
        assert_eq!(
            text(parse("a.theme", ParseError::Format { line: 3 })),
            "a.theme, line 3: expected key = value"
        );
        assert_eq!(
            text(parse(
                "a.theme",
                ParseError::UnknownKey {
                    line: 5,
                    key: "colour".into()
                }
            )),
            "a.theme, line 5: unknown key “colour”"
        );
        assert_eq!(
            text(parse(
                "a.theme",
                ParseError::Color {
                    line: 2,
                    key: "accent".into()
                }
            )),
            "a.theme, line 2: “accent” is not a #RRGGBB color"
        );
        assert_eq!(
            text(parse("b.theme", ParseError::Name)),
            "b.theme: the name is missing"
        );
        assert_eq!(
            text(ThemeError::TooLarge {
                file: "c.theme".into()
            }),
            "c.theme is larger than 64 KB"
        );
        assert_eq!(
            text(ThemeError::Encoding {
                file: "d.theme".into()
            }),
            "d.theme is not UTF-8 text"
        );
        assert_eq!(
            text(ThemeError::Read {
                file: "e.theme".into(),
                reason: "Permission denied".into()
            }),
            "e.theme could not be read: Permission denied"
        );
        assert_eq!(
            text(ThemeError::TooMany {
                file: "z.theme".into()
            }),
            "z.theme was not read: only the first 100 theme files are read"
        );
    }

    /// Other languages word them too: no English is left (the line
    /// number and the key from the file stay).
    #[test]
    fn theme_errors_are_localized() {
        let e = parse(
            "a.theme",
            ParseError::UnknownKey {
                line: 7,
                key: "colour".into(),
            },
        );
        let en = shell("en-US").theme_error(&e);
        for locale in ["de-DE", "fi-FI", "ja-JP"] {
            let text = shell(locale).theme_error(&e);
            assert_ne!(text, en, "{locale}");
            assert!(text.contains("a.theme") && text.contains('7'), "{text}");
            assert!(text.contains("colour"), "{text}");
            assert!(!text.contains("unknown key"), "{locale}: {text}");
        }
    }
}
