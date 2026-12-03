//! Names for spelling dictionaries (#451): the system's codes ("en_US",
//! "en-GB", "de_DE_frami", "en") shown as language names in that
//! language, like the interface language list ([`crate::LANGUAGES`]).
//! The region is added only where two dictionaries share a language.

use crate::LANGUAGES;

/// Languages a system may have a dictionary for that the interface does
/// not ship, and the base names of shipped languages whose interface
/// name carries a region. In their own language.
const MORE_LANGUAGES: &[(&str, &str)] = &[
    ("af", "Afrikaans"),
    ("ar", "العربية"),
    ("be", "Беларуская"),
    ("bg", "Български"),
    ("bn", "বাংলা"),
    ("br", "Brezhoneg"),
    ("bs", "Bosanski"),
    ("ca", "Català"),
    ("cy", "Cymraeg"),
    ("eo", "Esperanto"),
    ("et", "Eesti"),
    ("eu", "Euskara"),
    ("fa", "فارسی"),
    ("fo", "Føroyskt"),
    ("fy", "Frysk"),
    ("ga", "Gaeilge"),
    ("gd", "Gàidhlig"),
    ("gl", "Galego"),
    ("gu", "ગુજરાતી"),
    ("he", "עברית"),
    ("hi", "हिन्दी"),
    ("hr", "Hrvatski"),
    ("hy", "Հայերեն"),
    ("is", "Íslenska"),
    ("ka", "ქართული"),
    ("kk", "Қазақ тілі"),
    ("km", "ខ្មែរ"),
    ("kn", "ಕನ್ನಡ"),
    ("la", "Latina"),
    ("lb", "Lëtzebuergesch"),
    ("lo", "ລາວ"),
    ("lt", "Lietuvių"),
    ("lv", "Latviešu"),
    ("mk", "Македонски"),
    ("ml", "മലയാളം"),
    ("mn", "Монгол"),
    ("mr", "मराठी"),
    ("ms", "Bahasa Melayu"),
    ("mt", "Malti"),
    ("ne", "नेपाली"),
    ("nn", "Norsk nynorsk"),
    ("no", "Norsk"),
    ("oc", "Occitan"),
    ("pa", "ਪੰਜਾਬੀ"),
    ("pt", "Português"),
    ("rm", "Rumantsch"),
    ("si", "සිංහල"),
    ("sk", "Slovenčina"),
    ("sl", "Slovenščina"),
    ("sq", "Shqip"),
    ("sr", "Српски"),
    ("sw", "Kiswahili"),
    ("ta", "தமிழ்"),
    ("te", "తెలుగు"),
    ("th", "ไทย"),
    ("tl", "Tagalog"),
    ("ur", "اردو"),
    ("uz", "Oʻzbek"),
    ("zh", "中文"),
    ("zu", "isiZulu"),
];

/// Region names in the dictionary's language, for the regions systems
/// ship dictionaries for. Others show their region code.
const REGIONS: &[(&str, &str, &str)] = &[
    ("ca", "AD", "Andorra"),
    ("ca", "ES", "Espanya"),
    ("de", "AT", "Österreich"),
    ("de", "BE", "Belgien"),
    ("de", "CH", "Schweiz"),
    ("de", "DE", "Deutschland"),
    ("de", "LI", "Liechtenstein"),
    ("de", "LU", "Luxemburg"),
    ("en", "AU", "Australia"),
    ("en", "BZ", "Belize"),
    ("en", "CA", "Canada"),
    ("en", "GB", "United Kingdom"),
    ("en", "GH", "Ghana"),
    ("en", "IE", "Ireland"),
    ("en", "IN", "India"),
    ("en", "JM", "Jamaica"),
    ("en", "MY", "Malaysia"),
    ("en", "NG", "Nigeria"),
    ("en", "NZ", "New Zealand"),
    ("en", "PH", "Philippines"),
    ("en", "SG", "Singapore"),
    ("en", "TT", "Trinidad and Tobago"),
    ("en", "US", "United States"),
    ("en", "ZA", "South Africa"),
    ("en", "ZW", "Zimbabwe"),
    ("es", "419", "Latinoamérica"),
    ("es", "AR", "Argentina"),
    ("es", "BO", "Bolivia"),
    ("es", "CL", "Chile"),
    ("es", "CO", "Colombia"),
    ("es", "CR", "Costa Rica"),
    ("es", "CU", "Cuba"),
    ("es", "DO", "República Dominicana"),
    ("es", "EC", "Ecuador"),
    ("es", "ES", "España"),
    ("es", "GT", "Guatemala"),
    ("es", "HN", "Honduras"),
    ("es", "MX", "México"),
    ("es", "NI", "Nicaragua"),
    ("es", "PA", "Panamá"),
    ("es", "PE", "Perú"),
    ("es", "PR", "Puerto Rico"),
    ("es", "PY", "Paraguay"),
    ("es", "SV", "El Salvador"),
    ("es", "US", "Estados Unidos"),
    ("es", "UY", "Uruguay"),
    ("es", "VE", "Venezuela"),
    ("fr", "BE", "Belgique"),
    ("fr", "CA", "Canada"),
    ("fr", "CH", "Suisse"),
    ("fr", "FR", "France"),
    ("fr", "LU", "Luxembourg"),
    ("fr", "MC", "Monaco"),
    ("it", "CH", "Svizzera"),
    ("it", "IT", "Italia"),
    ("nl", "BE", "België"),
    ("nl", "NL", "Nederland"),
    ("pt", "AO", "Angola"),
    ("pt", "MZ", "Moçambique"),
    ("ru", "RU", "Россия"),
    ("ru", "UA", "Украина"),
    ("sv", "FI", "Finland"),
    ("sv", "SE", "Sverige"),
];

/// Names of a language in another script than its usual one.
const SCRIPT_NAMES: &[(&str, &str, &str)] = &[("sr", "Latn", "Srpski")];

/// A dictionary code split into language, script and region:
/// "en_US-large" → ("en", None, Some("US")), "zh-Hans-CN" → ("zh",
/// Some("Hans"), Some("CN")), "sr_RS@latin" → ("sr", Some("Latn"),
/// Some("RS")), "en" → ("en", None, None). A POSIX charset (".UTF-8") is
/// ignored. None when the code does not start with a language.
fn parse(code: &str) -> Option<(String, Option<String>, Option<String>)> {
    let (code, modifier) = match code.split_once('@') {
        Some((head, m)) => (head, Some(m)),
        None => (code, None),
    };
    let code = code.split('.').next().unwrap_or_default();
    let mut parts = code.split(['_', '-']);
    let lang = parts.next()?;
    if !(2..=3).contains(&lang.len()) || !lang.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let mut next = parts.next();
    // A script ("Hans", "Latn") comes before the region.
    let mut script = None;
    if let Some(s) = next.filter(|s| s.len() == 4 && s.chars().all(|c| c.is_ascii_alphabetic())) {
        script = Some(format!(
            "{}{}",
            s[..1].to_ascii_uppercase(),
            s[1..].to_ascii_lowercase()
        ));
        next = parts.next();
    }
    // The POSIX modifier "@latin" is the Latin script.
    if modifier.is_some_and(|m| m.eq_ignore_ascii_case("latin")) {
        script = Some("Latn".to_owned());
    }
    let region = next.filter(|r| {
        r.len() == 2 && r.chars().all(|c| c.is_ascii_alphabetic())
            || r.len() == 3 && r.chars().all(|c| c.is_ascii_digit())
    });
    Some((
        lang.to_ascii_lowercase(),
        script,
        region.map(|r| r.to_ascii_uppercase()),
    ))
}

/// The language's name in that language (and script), if known.
fn language_name(lang: &str, script: Option<&str>) -> Option<&'static str> {
    if let Some((_, _, name)) = SCRIPT_NAMES
        .iter()
        .find(|(l, s, _)| *l == lang && Some(*s) == script)
    {
        return Some(name);
    }
    MORE_LANGUAGES
        .iter()
        .find(|(l, _)| *l == lang)
        .or_else(|| {
            LANGUAGES
                .iter()
                .find(|(tag, _)| tag.split('-').next() == Some(lang))
        })
        .map(|(_, name)| *name)
}

/// The name for a language and region: the interface list's own name
/// when it names that pair apart from the language ("Português
/// (Brasil)", "简体中文"), else the language with its region ("English
/// (United Kingdom)", or the code "English (KE)" for a region without a
/// name here).
fn regional_name(lang: &str, region: &str, base: &str) -> String {
    let tag = format!("{lang}-{region}");
    if let Some((_, name)) = LANGUAGES.iter().find(|(t, _)| *t == tag)
        && *name != base
    {
        return (*name).to_owned();
    }
    let region = REGIONS
        .iter()
        .find(|(l, r, _)| *l == lang && *r == region)
        .map_or(region, |(_, _, name)| *name);
    format!("{base} ({region})")
}

/// Display names for the dictionaries `codes`, in the same order. A
/// language is named in itself; the region is added only where another
/// dictionary has the same language; a code that still shares its name
/// with another is added to both, and an unknown language shows its
/// code.
pub fn dictionary_names(codes: &[String]) -> Vec<String> {
    let parsed: Vec<_> = codes.iter().map(|c| parse(c)).collect();
    let mut names: Vec<String> = codes
        .iter()
        .zip(&parsed)
        .map(|(code, p)| {
            let Some((lang, script, region)) = p else {
                return code.clone();
            };
            let Some(base) = language_name(lang, script.as_deref()) else {
                return code.clone();
            };
            // Another dictionary with the same name before its region.
            let shared = parsed
                .iter()
                .flatten()
                .filter(|(l, s, _)| language_name(l, s.as_deref()) == Some(base))
                .count()
                > 1;
            match region {
                Some(r) if shared => regional_name(lang, r, base),
                _ => base.to_owned(),
            }
        })
        .collect();
    let same: Vec<bool> = (0..names.len())
        .map(|i| (0..names.len()).any(|j| j != i && names[j] == names[i] && codes[j] != codes[i]))
        .collect();
    for ((name, code), same) in names.iter_mut().zip(codes).zip(same) {
        if same && *name != *code {
            *name = match name.strip_suffix(')') {
                Some(head) => format!("{head}, {code})"),
                None => format!("{name} ({code})"),
            };
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(codes: &[&str]) -> Vec<String> {
        let codes: Vec<String> = codes.iter().map(|c| (*c).to_owned()).collect();
        dictionary_names(&codes)
    }

    #[test]
    fn one_dictionary_per_language_shows_the_language() {
        assert_eq!(
            names(&["en_US", "fi_FI", "de-DE", "sv"]),
            ["English", "Suomi", "Deutsch", "Svenska"]
        );
    }

    #[test]
    fn a_shared_language_adds_the_region() {
        assert_eq!(
            names(&["en_US", "en_GB", "fi_FI"]),
            [
                "English (United States)",
                "English (United Kingdom)",
                "Suomi"
            ]
        );
        // macOS lists the base language beside its regions.
        assert_eq!(
            names(&["en", "en_GB", "en_AU"]),
            ["English", "English (United Kingdom)", "English (Australia)"]
        );
        // The interface list's own names where it has them.
        assert_eq!(
            names(&["pt_BR", "pt_PT"]),
            ["Português (Brasil)", "Português (Portugal)"]
        );
        assert_eq!(names(&["zh-Hans-CN", "zh_TW"]), ["简体中文", "繁體中文"]);
        // A region without a name here shows its code.
        assert_eq!(
            names(&["en-US", "en-KE"]),
            ["English (United States)", "English (KE)"]
        );
    }

    #[test]
    fn same_names_add_the_code_and_unknown_codes_stay() {
        assert_eq!(
            names(&["de_DE", "de_DE_frami", "de_AT"]),
            [
                "Deutsch (Deutschland, de_DE)",
                "Deutsch (Deutschland, de_DE_frami)",
                "Deutsch (Österreich)"
            ]
        );
        assert_eq!(names(&["xx_YY", "1234", ""]), ["xx_YY", "1234", ""]);
        // POSIX charsets and modifiers: "@latin" is the Latin script.
        assert_eq!(
            names(&["sr_RS", "sr_RS@latin", "en_US.UTF-8"]),
            ["Српски", "Srpski", "English"]
        );
        assert_eq!(names(&["sr-Latn-RS"]), ["Srpski"]);
        assert_eq!(
            names(&["ca_ES@valencia", "ca_ES"]),
            [
                "Català (Espanya, ca_ES@valencia)",
                "Català (Espanya, ca_ES)"
            ]
        );
        // Hunspell's lower-case or odd file names still parse.
        assert_eq!(names(&["hu_hu", "ca-valencia"]), ["Magyar", "Català"]);
    }

    /// Every base and region name is unique and every language listed once.
    #[test]
    fn tables_have_no_duplicates() {
        for (i, (l, _)) in MORE_LANGUAGES.iter().enumerate() {
            assert!(!MORE_LANGUAGES[..i].iter().any(|(m, _)| m == l), "{l}");
        }
        for (i, (l, r, _)) in REGIONS.iter().enumerate() {
            assert!(
                !REGIONS[..i].iter().any(|(m, s, _)| m == l && s == r),
                "{l}-{r}"
            );
            assert!(language_name(l, None).is_some(), "{l}");
        }
    }
}
