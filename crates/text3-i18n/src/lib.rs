//! Localization of UI strings with Project Fluent.
//!
//! Resources are embedded at build time, deflated (build.rs, #310);
//! nothing is fetched at runtime.
//! Lookup falls back per message: requested locale → its base language →
//! en-US. A message missing everywhere renders as its ID so the gap is
//! visible instead of blank.

mod dictionary_names;
pub use dictionary_names::dictionary_names;

use fluent_bundle::FluentResource;
use fluent_bundle::concurrent::FluentBundle;
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::{FluentArgs, FluentValue};

/// The canonical locale. Every message must exist here.
pub const FALLBACK: &str = "en-US";

/// One embedded locale: its BCP 47 tag and its FTL file, deflated by
/// build.rs.
macro_rules! locale {
    ($tag:literal) => {
        (
            $tag,
            include_bytes!(concat!(env!("OUT_DIR"), "/", $tag, ".ftl.deflate")),
        )
    };
}

/// Embedded locale resources: (BCP 47 tag, deflated FTL source). Read
/// them with [`tags`] and [`source`].
const RESOURCES: &[(&str, &[u8])] = &[
    locale!("en-US"),
    locale!("fi-FI"),
    locale!("cs-CZ"),
    locale!("da-DK"),
    locale!("de-DE"),
    locale!("el-GR"),
    locale!("es-ES"),
    locale!("fr-FR"),
    locale!("hu-HU"),
    locale!("id-ID"),
    locale!("it-IT"),
    locale!("ja-JP"),
    locale!("ko-KR"),
    locale!("nb-NO"),
    locale!("nl-NL"),
    locale!("pl-PL"),
    locale!("pt-BR"),
    locale!("pt-PT"),
    locale!("ro-RO"),
    locale!("ru-RU"),
    locale!("sv-SE"),
    locale!("tr-TR"),
    locale!("uk-UA"),
    locale!("vi-VN"),
    locale!("zh-CN"),
    locale!("zh-TW"),
];

/// Every shipped UI language with its name in that language, for the
/// language picker. All but en-US are translations awaiting or under
/// native-speaker review (see docs/LOCALIZATION.md).
pub const LANGUAGES: &[(&str, &str)] = &[
    ("en-US", "English"),
    ("fi-FI", "Suomi"),
    ("cs-CZ", "Čeština"),
    ("da-DK", "Dansk"),
    ("de-DE", "Deutsch"),
    ("el-GR", "Ελληνικά"),
    ("es-ES", "Español"),
    ("fr-FR", "Français"),
    ("hu-HU", "Magyar"),
    ("id-ID", "Bahasa Indonesia"),
    ("it-IT", "Italiano"),
    ("ja-JP", "日本語"),
    ("ko-KR", "한국어"),
    ("nb-NO", "Norsk bokmål"),
    ("nl-NL", "Nederlands"),
    ("pl-PL", "Polski"),
    ("pt-BR", "Português (Brasil)"),
    ("pt-PT", "Português (Portugal)"),
    ("ro-RO", "Română"),
    ("ru-RU", "Русский"),
    ("sv-SE", "Svenska"),
    ("tr-TR", "Türkçe"),
    ("uk-UA", "Українська"),
    ("vi-VN", "Tiếng Việt"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
];

/// The tags of every embedded locale, en-US first.
pub fn tags() -> impl Iterator<Item = &'static str> {
    RESOURCES.iter().map(|(tag, _)| *tag)
}

/// The FTL source of an embedded locale, inflated; `None` for a tag that
/// is not shipped.
pub fn source(tag: &str) -> Option<String> {
    inflate(RESOURCES, tag)
}

fn inflate(resources: &[(&str, &[u8])], tag: &str) -> Option<String> {
    let (_, packed) = resources.iter().find(|(t, _)| *t == tag)?;
    let bytes = miniz_oxide::inflate::decompress_to_vec(packed).ok()?;
    String::from_utf8(bytes).ok()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceError {
    pub locale: String,
    pub message: String,
}

/// Parse one locale's FTL source into a bundle. Fails on any syntax error
/// or duplicate message ID.
pub fn build_bundle(
    tag: &str,
    source: impl Into<String>,
) -> Result<FluentBundle<FluentResource>, ResourceError> {
    let err = |message: String| ResourceError {
        locale: tag.to_owned(),
        message,
    };
    let lang: LanguageIdentifier = tag.parse().map_err(|e| err(format!("bad tag: {e}")))?;
    let res = FluentResource::try_new(source.into())
        .map_err(|(_, errs)| err(format!("syntax: {errs:?}")))?;
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    bundle
        .add_resource(res)
        .map_err(|errs| err(format!("resource: {errs:?}")))?;
    Ok(bundle)
}

pub struct Localizer {
    /// Bundles in lookup order, ending with en-US.
    chain: Vec<FluentBundle<FluentResource>>,
}

impl std::fmt::Debug for Localizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let locales: Vec<String> = self
            .chain
            .iter()
            .filter_map(|b| b.locales.first().map(ToString::to_string))
            .collect();
        f.debug_struct("Localizer")
            .field("chain", &locales)
            .finish()
    }
}

impl Localizer {
    /// Build a localizer for the first supported entry of `requested`
    /// (e.g. OS preferences or the user's explicit choice).
    ///
    /// A requested locale that does not inflate or parse is left out, so
    /// the interface falls back to en-US; only a broken en-US is an error.
    pub fn new(requested: &[&str]) -> Result<Self, ResourceError> {
        Self::with_resources(requested, RESOURCES)
    }

    fn with_resources(
        requested: &[&str],
        resources: &[(&str, &[u8])],
    ) -> Result<Self, ResourceError> {
        let load = |tag: &str| {
            let text = inflate(resources, tag).ok_or_else(|| ResourceError {
                locale: tag.to_owned(),
                message: "embedded resource does not inflate".to_owned(),
            })?;
            build_bundle(tag, text)
        };
        let mut chain = Vec::new();
        if let Some(tag) = negotiate(requested).filter(|t| *t != FALLBACK) {
            match load(tag) {
                Ok(bundle) => chain.push(bundle),
                Err(e) => eprintln!("text3: {e:?}; using {FALLBACK}"),
            }
        }
        chain.push(load(FALLBACK)?);
        Ok(Self { chain })
    }

    /// The locale actually selected (first in the chain).
    pub fn locale(&self) -> String {
        self.chain
            .first()
            .and_then(|b| b.locales.first())
            .map_or_else(|| FALLBACK.to_owned(), ToString::to_string)
    }

    /// `n` with the locale's digit grouping, e.g. "3,456" or "3 456". The
    /// separator is what message `number-thousand` puts between "1" and
    /// "000"; no grouping when it is missing or malformed.
    pub fn number(&self, n: u64) -> String {
        let sample = self.get("number-thousand");
        let sep = sample
            .strip_prefix('1')
            .and_then(|s| s.strip_suffix("000"))
            .filter(|s| !s.chars().any(|c| c.is_ascii_digit()))
            .unwrap_or("");
        group_digits(n, sep)
    }

    pub fn get(&self, id: &str) -> String {
        self.format(id, None)
    }

    pub fn format(&self, id: &str, args: Option<&FluentArgs<'_>>) -> String {
        for bundle in &self.chain {
            let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
                continue;
            };
            let mut errors = Vec::new();
            let text = bundle.format_pattern(pattern, args, &mut errors);
            if errors.is_empty() {
                return text.into_owned();
            }
        }
        id.to_owned()
    }
}

/// Digits of `n` in groups of three separated by `sep` ("" for none).
pub fn group_digits(n: u64, sep: &str) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * sep.len());
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(sep);
        }
        out.push(d);
    }
    out
}

/// Pick the first requested tag we ship, trying exact match then base
/// language (e.g. `fi` or `fi-SE` → `fi-FI`). Never guesses from region.
fn negotiate(requested: &[&str]) -> Option<&'static str> {
    for req in requested {
        let Ok(want) = req.parse::<LanguageIdentifier>() else {
            continue;
        };
        let parsed =
            tags().filter_map(|tag| tag.parse::<LanguageIdentifier>().ok().map(|l| (tag, l)));
        let mut language_match = None;
        for (tag, have) in parsed {
            if have == want {
                return Some(tag);
            }
            if language_match.is_none() && have.language == want.language {
                language_match = Some(tag);
            }
        }
        if language_match.is_some() {
            return language_match;
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Fluent wraps placeables in Unicode isolation marks; strip for asserts.
    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    /// A locale whose embedded bytes do not inflate falls back to en-US
    /// (#310); a broken en-US is an error.
    #[test]
    fn broken_locale_falls_back_and_broken_en_us_fails() {
        let en = miniz_oxide::deflate::compress_to_vec(b"hello = Hello\n", 6);
        let broken: &[u8] = b"not deflate data";
        let resources: &[(&str, &[u8])] = &[("en-US", &en), ("fi-FI", broken)];
        let l = Localizer::with_resources(&["fi-FI"], resources).unwrap();
        assert_eq!(l.locale(), "en-US");
        assert_eq!(l.get("hello"), "Hello");
        let resources: &[(&str, &[u8])] = &[("en-US", broken), ("fi-FI", &en)];
        let err = Localizer::with_resources(&["fi-FI"], resources).unwrap_err();
        assert_eq!(err.locale, "en-US");
    }

    #[test]
    fn negotiation_exact_language_and_fallback() {
        assert_eq!(Localizer::new(&["fi-FI"]).unwrap().locale(), "fi-FI");
        assert_eq!(Localizer::new(&["fi"]).unwrap().locale(), "fi-FI");
        assert_eq!(Localizer::new(&["fi-SE"]).unwrap().locale(), "fi-FI");
        assert_eq!(Localizer::new(&["sv-FI"]).unwrap().locale(), "sv-SE");
        assert_eq!(Localizer::new(&["is-IS"]).unwrap().locale(), "en-US");
        assert_eq!(Localizer::new(&["xx-!!", "fi"]).unwrap().locale(), "fi-FI");
        assert_eq!(Localizer::new(&[]).unwrap().locale(), "en-US");
    }

    #[test]
    fn plurals_follow_locale_rules() {
        let fi = Localizer::new(&["fi-FI"]).unwrap();
        let en = Localizer::new(&["en-US"]).unwrap();
        for (n, fi_text, en_text) in [
            (1, "Yksi välilehti", "One tab"),
            (3, "3 välilehteä", "3 tabs"),
        ] {
            let mut args = FluentArgs::new();
            args.set("count", n);
            assert_eq!(plain(fi.format("status-tabs", Some(&args))), fi_text);
            assert_eq!(plain(en.format("status-tabs", Some(&args))), en_text);
        }
    }

    #[test]
    fn numbers_are_grouped_per_locale() {
        assert_eq!(group_digits(0, ","), "0");
        assert_eq!(group_digits(999, ","), "999");
        assert_eq!(group_digits(1000, ","), "1,000");
        assert_eq!(group_digits(1_234_567, "."), "1.234.567");
        assert_eq!(group_digits(123_456, ""), "123456");
        let en = Localizer::new(&["en-US"]).unwrap();
        assert_eq!(en.number(3456), "3,456");
        let fi = Localizer::new(&["fi-FI"]).unwrap();
        assert_eq!(fi.number(3456), "3\u{a0}456");
        let de = Localizer::new(&["de-DE"]).unwrap();
        assert_eq!(de.number(1_000_000), "1.000.000");
    }

    #[test]
    fn missing_message_falls_back_then_shows_id() {
        let fi = Localizer::new(&["fi-FI"]).unwrap();
        assert_eq!(fi.get("file-save"), "Tallenna");
        assert_eq!(fi.get("no-such-message"), "no-such-message");
    }

    #[test]
    fn missing_argument_falls_back_rather_than_rendering_partial_text() {
        let en = Localizer::new(&["en-US"]).unwrap();
        // A formatting error in every bundle yields the ID.
        assert_eq!(en.format("error-open", None), "error-open");
    }
}
