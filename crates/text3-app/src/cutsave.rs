//! What the dialog about a save cut short needs besides the window (#1245):
//! the old text as a string, the name of its tab and the date of the save.

use std::path::Path;

use text3_io::{TextEncoding, decode, decode_as, encode};

/// The old bytes as text, with the encoding that gives back exactly those
/// bytes when it is saved: the one recorded for the save, or, as that is the
/// new text's, what the bytes themselves say (a byte order mark, UTF-8).
/// `None` when no such reading exists or the text is over `limit` bytes.
pub fn old_text(
    bytes: &[u8],
    recorded: TextEncoding,
    limit: usize,
) -> Option<(String, TextEncoding)> {
    let exact = |text: String, encoding| {
        (text.len() <= limit && encode(&text, encoding).is_ok_and(|b| b == bytes))
            .then_some((text, encoding))
    };
    let as_recorded = || {
        let text = decode_as(bytes, recorded).ok()?;
        exact(text, recorded)
    };
    let as_found = || {
        let (text, encoding) = decode(bytes).ok()?;
        exact(text, encoding)
    };
    // Any bytes read as a legacy encoding, UTF-8 ones too, as nonsense.
    if matches!(recorded, TextEncoding::Legacy(_)) && !bytes.is_ascii() {
        as_found().or_else(as_recorded)
    } else {
        as_recorded().or_else(as_found)
    }
}

/// The name of the tab for the old text of `name`: `wrap` is applied to the
/// part before the extension, which is kept.
pub fn old_name(name: &str, wrap: impl Fn(&str) -> String) -> String {
    let path = Path::new(name);
    match (path.file_stem(), path.extension()) {
        (Some(stem), Some(ext)) => {
            format!(
                "{}.{}",
                wrap(&stem.to_string_lossy()),
                ext.to_string_lossy()
            )
        }
        _ => wrap(name),
    }
}

/// `secs` since 1970, already moved to local time, as a date and a time of
/// day the way `locale` writes them in numbers.
pub fn date_time(locale: &str, secs: i64) -> String {
    let (y, m, d) = crate::update::civil_from_days(secs.div_euclid(86_400));
    let day = secs.rem_euclid(86_400);
    let (h, min) = (day / 3600, day / 60 % 60);
    let date = match locale {
        "en-US" => {
            let (half, h) = (if h < 12 { "AM" } else { "PM" }, (h + 11) % 12 + 1);
            return format!("{m}/{d}/{y}, {h}:{min:02} {half}");
        }
        "sv-SE" => format!("{y}-{m:02}-{d:02}"),
        "ja-JP" => format!("{y}/{m:02}/{d:02}"),
        "zh-CN" | "zh-TW" => format!("{y}/{m}/{d}"),
        "ko-KR" => format!("{y}. {m}. {d}."),
        "hu-HU" => format!("{y}. {m:02}. {d:02}."),
        "cs-CZ" => format!("{d}. {m}. {y}"),
        "nl-NL" => format!("{d}-{m}-{y}"),
        "es-ES" | "el-GR" | "id-ID" | "vi-VN" => format!("{d}/{m}/{y}"),
        "fr-FR" | "it-IT" | "pt-BR" | "pt-PT" => format!("{d:02}/{m:02}/{y}"),
        "fi-FI" | "da-DK" | "nb-NO" => format!("{d}.{m}.{y}"),
        _ => format!("{d:02}.{m:02}.{y}"),
    };
    match locale {
        "fi-FI" | "da-DK" | "id-ID" => format!("{date} {h:02}.{min:02}"),
        _ => format!("{date} {h:02}:{min:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TextEncoding::*;

    #[test]
    fn old_bytes_are_read_so_that_saving_gives_them_back() {
        let latin = TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
        for (bytes, recorded, read) in [
            (&b"a\r\nb\rc\n"[..], Utf8, Utf8),
            (b"\xEF\xBB\xBFa\r\n", Utf8Bom, Utf8Bom),
            // The save added a mark, or changed the encoding.
            (b"a\r\n", Utf8Bom, Utf8),
            ("ää\r\n".as_bytes(), latin, Utf8),
            (b"\xE4\r\n", latin, latin),
            (b"\xFF\xFEa\0", Utf16LeBom, Utf16LeBom),
            (b"a\0b\0", Utf16Le, Utf16Le),
        ] {
            let (text, encoding) = old_text(bytes, recorded, 1 << 20).unwrap();
            assert_eq!(encoding, read, "{bytes:?}");
            assert_eq!(encode(&text, encoding).unwrap(), bytes);
        }
        assert_eq!(old_text(b"\xE4 latin", Utf8, 1 << 20), None);
        assert_eq!(old_text(b"four", Utf8, 3), None, "too large");
    }

    #[test]
    fn the_old_text_keeps_the_extension() {
        let wrap = |s: &str| format!("{s} (old text)");
        assert_eq!(old_name("a.txt", wrap), "a (old text).txt");
        assert_eq!(old_name("a.tar.gz", wrap), "a.tar (old text).gz");
        assert_eq!(old_name(".profile", wrap), ".profile (old text)");
        assert_eq!(old_name("Makefile", wrap), "Makefile (old text)");
    }

    #[test]
    fn dates_are_written_as_the_language_writes_them() {
        // 2027-01-05 14:07.
        let t = 1_799_158_020;
        assert_eq!(date_time("en-US", t), "1/5/2027, 2:07 PM");
        assert_eq!(date_time("fi-FI", t), "5.1.2027 14.07");
        assert_eq!(date_time("de-DE", t), "05.01.2027 14:07");
        assert_eq!(date_time("en-US", t - 14 * 3600), "1/5/2027, 12:07 AM");
    }
}
