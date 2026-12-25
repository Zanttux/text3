//! Smart Actions (#926): Base64 and percent-encoding, Unix timestamps and
//! ISO 8601 dates, random UUIDs. Written from RFC 4648, RFC 3986, RFC 9562
//! and RFC 3339; no crate is used. Positions in errors are 1-based
//! characters of the text that was given.

/// Most text one conversion takes, in bytes (all selections together).
pub const LIMIT: usize = 10_000_000;

/// Why a conversion did not happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConvertError {
    /// Base64: a character that is not in the alphabet, or padding in the
    /// wrong place, at this position.
    Base64 { position: usize },
    /// Base64 decoded fine but the bytes are not UTF-8 text.
    NotUtf8,
    /// A `%` not followed by two hex digits, or escapes that do not form
    /// UTF-8 text, starting at this position.
    Percent { position: usize },
    /// Neither a Unix timestamp nor an ISO 8601 date.
    Timestamp,
    /// More than [`LIMIT`] bytes.
    TooLarge,
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard alphabet with `=` padding.
pub fn base64_encode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().fold(0u32, |n, &b| (n << 8) | u32::from(b)) << (8 * (3 - chunk.len()));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Decode standard Base64 (padding optional) into UTF-8 text. White space
/// around the text is kept as it is; line breaks (CR, LF) inside it, as in
/// wrapped MIME or PEM data, are skipped; any other character outside the
/// alphabet is an error.
pub fn base64_decode(text: &str) -> Result<String, ConvertError> {
    let body = text.trim();
    let start = text.len() - text.trim_start().len();
    let (lead, tail) = (&text[..start], &text[start + body.len()..]);
    let skipped = lead.chars().count();
    // The characters that count, with their 1-based place in `text`.
    let chars: Vec<(char, usize)> = body
        .chars()
        .enumerate()
        .filter(|&(_, c)| c != '\r' && c != '\n')
        .map(|(i, c)| (c, skipped + i + 1))
        .collect();
    let end = skipped + body.chars().count() + 1;
    let at = |i: usize| chars.get(i).map_or(end, |&(_, p)| p);
    let data_len = chars
        .iter()
        .position(|&(c, _)| c == '=')
        .unwrap_or(chars.len());
    let pad = chars.len() - data_len;
    let mut bytes = Vec::with_capacity(chars.len() / 4 * 3 + 3);
    let (mut acc, mut bits) = (0u32, 0);
    for (i, &(c, _)) in chars[..data_len].iter().enumerate() {
        let v = B64
            .iter()
            .position(|&b| char::from(b) == c)
            .ok_or(ConvertError::Base64 { position: at(i) })?;
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    // One leftover character carries no whole byte.
    if data_len % 4 == 1 {
        return Err(ConvertError::Base64 {
            position: at(data_len - 1),
        });
    }
    if pad > 0 {
        // Padding must be `=` only, finish the quad, and be the end.
        if let Some(i) = chars[data_len..].iter().position(|&(c, _)| c != '=') {
            return Err(ConvertError::Base64 {
                position: at(data_len + i),
            });
        }
        let need = (4 - data_len % 4) % 4;
        if pad != need {
            return Err(ConvertError::Base64 {
                position: at(data_len + pad.min(need)),
            });
        }
    }
    let decoded = String::from_utf8(bytes).map_err(|_| ConvertError::NotUtf8)?;
    Ok(format!("{lead}{decoded}{tail}"))
}

fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

/// Percent-encode everything except the RFC 3986 unreserved characters.
pub fn url_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if unreserved(b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(b"0123456789ABCDEF"[usize::from(b >> 4)]));
            out.push(char::from(b"0123456789ABCDEF"[usize::from(b & 15)]));
        }
    }
    out
}

/// Decode `%XX` escapes; `+` stays `+`.
pub fn url_decode(text: &str) -> Result<String, ConvertError> {
    let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
    let src = text.as_bytes();
    let mut out = Vec::with_capacity(src.len());
    // The source position of each output byte, for a UTF-8 error.
    let mut origin: Vec<usize> = Vec::new();
    let mut chars_before = 0; // characters before src[i]
    let mut i = 0;
    while i < src.len() {
        if src[i] == b'%' {
            let pair = src
                .get(i + 1)
                .and_then(|&a| hex(a))
                .zip(src.get(i + 2).and_then(|&b| hex(b)));
            let Some((h, l)) = pair else {
                return Err(ConvertError::Percent {
                    position: chars_before + 1,
                });
            };
            out.push(h << 4 | l);
            origin.push(chars_before + 1);
            i += 3;
            chars_before += 3;
        } else {
            let len = text[i..].chars().next().map_or(1, char::len_utf8);
            out.extend_from_slice(&src[i..i + len]);
            origin.extend(std::iter::repeat_n(chars_before + 1, len));
            i += len;
            chars_before += 1;
        }
    }
    String::from_utf8(out).map_err(|e| ConvertError::Percent {
        position: origin[e.utf8_error().valid_up_to()],
    })
}

/// A version 4 UUID (RFC 9562) from 16 random bytes, lowercase and
/// hyphenated.
pub fn uuid_from_bytes(mut b: [u8; 16]) -> String {
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let mut s = String::with_capacity(36);
    for (i, byte) in b.iter().enumerate() {
        if matches!(i, 4 | 6 | 8 | 10) {
            s.push('-');
        }
        s.push(char::from(b"0123456789abcdef"[usize::from(byte >> 4)]));
        s.push(char::from(b"0123456789abcdef"[usize::from(byte & 15)]));
    }
    s
}

/// A new random version 4 UUID from the operating system's random
/// source. Should that fail, the bits come from the standard library's
/// randomly keyed hasher mixed with the clock and a counter: unique, but
/// not meant for secrets.
pub fn random_uuid() -> String {
    let mut b = [0u8; 16];
    if getrandom::fill(&mut b).is_err() {
        use std::hash::{BuildHasher, Hasher};
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        let word = || {
            let mut h = std::hash::RandomState::new().build_hasher();
            h.write_u64(nanos);
            h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
            h.finish()
        };
        b[..8].copy_from_slice(&word().to_le_bytes());
        b[8..].copy_from_slice(&word().to_le_bytes());
    }
    uuid_from_bytes(b)
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of a day count since 1970-01-01.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// `+02:00`, `-05:30`, `+00:00`.
pub fn format_offset(secs: i32) -> String {
    let sign = if secs < 0 { '-' } else { '+' };
    let m = secs.unsigned_abs() / 60;
    format!("{sign}{:02}:{:02}", m / 60, m % 60)
}

/// ISO 8601 with an explicit zone of a Unix time in milliseconds; `Z` for
/// a zero offset when `utc`, else `±HH:MM`. `None` outside years 0-9999.
fn iso_from_unix(ms: i64, offset: i32, utc: bool, with_fraction: bool) -> Option<String> {
    let local = ms.checked_add(i64::from(offset) * 1000)?;
    let secs = local.div_euclid(1000);
    let (y, mo, d) = civil_from_days(secs.div_euclid(86_400));
    if !(0..=9999).contains(&y) {
        return None;
    }
    let t = secs.rem_euclid(86_400);
    let mut s = format!(
        "{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}",
        t / 3600,
        t % 3600 / 60,
        t % 60
    );
    if with_fraction {
        s.push_str(&format!(".{:03}", local.rem_euclid(1000)));
    }
    if utc {
        s.push('Z');
    } else {
        s.push_str(&format_offset(offset));
    }
    Some(s)
}

/// An ISO 8601 date-time read into Unix milliseconds, whether it has a
/// fraction, and its own offset in seconds if it states one.
fn parse_iso(s: &str) -> Option<(i64, bool, Option<i32>)> {
    let b = s.as_bytes();
    let num = |from: usize, n: usize| -> Option<i64> {
        let part = b.get(from..from + n)?;
        part.iter()
            .all(u8::is_ascii_digit)
            .then(|| part.iter().fold(0, |v, &d| v * 10 + i64::from(d - b'0')))
    };
    let (y, mo, d) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
    if b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') {
        return None;
    }
    if !(1..=12).contains(&mo) || d < 1 || d > days_in_month(y, mo) {
        return None;
    }
    let (mut h, mut mi, mut sec, mut ms) = (0, 0, 0, 0);
    let (mut fraction, mut offset) = (false, None);
    let mut i = 10;
    if i < b.len() {
        if !matches!(b[i], b'T' | b't' | b' ') {
            return None;
        }
        h = num(i + 1, 2)?;
        if b.get(i + 3) != Some(&b':') {
            return None;
        }
        mi = num(i + 4, 2)?;
        i += 6;
        if b.get(i) == Some(&b':') {
            sec = num(i + 1, 2)?;
            i += 3;
            if b.get(i) == Some(&b'.') || b.get(i) == Some(&b',') {
                let digits = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                if digits == 0 {
                    return None;
                }
                fraction = true;
                // Milliseconds: the first three digits, shorter padded.
                ms = (0..3).fold(0, |v, k| {
                    v * 10
                        + b.get(i + 1 + k)
                            .filter(|_| k < digits)
                            .map_or(0, |d| i64::from(d - b'0'))
                });
                i += 1 + digits;
            }
        }
        if h > 23 || mi > 59 || sec > 59 {
            return None;
        }
        match b.get(i) {
            None => {}
            Some(b'Z' | b'z') if i + 1 == b.len() => offset = Some(0),
            Some(&sign @ (b'+' | b'-')) => {
                let (oh, rest) = (num(i + 1, 2)?, &b[i + 3..]);
                let om = match rest {
                    [] => 0,
                    [b':', ..] => num(i + 4, 2).filter(|_| rest.len() == 3)?,
                    _ => num(i + 3, 2).filter(|_| rest.len() == 2)?,
                };
                if oh > 23 || om > 59 {
                    return None;
                }
                let o = (oh * 3600 + om * 60) as i32;
                offset = Some(if sign == b'-' { -o } else { o });
            }
            _ => return None,
        }
    }
    let secs = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + sec;
    Some((secs * 1000 + ms, fraction, offset))
}

/// Convert a Unix timestamp to ISO 8601 or an ISO 8601 date to a Unix
/// timestamp, whichever the text is; white space around it is kept.
/// `offset_at` gives the zone's offset in seconds at a Unix time in
/// seconds (`|_| 0` for UTC); `utc` writes `Z`.
pub fn convert_timestamp(
    text: &str,
    utc: bool,
    offset_at: &dyn Fn(i64) -> i32,
) -> Result<String, ConvertError> {
    let body = text.trim();
    let start = text.len() - text.trim_start().len();
    let (lead, tail) = (&text[..start], &text[start + body.len()..]);
    let digits = body.strip_prefix('-').unwrap_or(body);
    let result = if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        // 10 digits or fewer are seconds, more are milliseconds.
        let n: i64 = body.parse().map_err(|_| ConvertError::Timestamp)?;
        let ms = digits.len() > 10;
        let unix_ms = if ms {
            n
        } else {
            n.checked_mul(1000).ok_or(ConvertError::Timestamp)?
        };
        let offset = if utc {
            0
        } else {
            offset_at(unix_ms.div_euclid(1000))
        };
        iso_from_unix(unix_ms, offset, utc, ms).ok_or(ConvertError::Timestamp)?
    } else {
        let (ms, fraction, own) = parse_iso(body).ok_or(ConvertError::Timestamp)?;
        let unix_ms = match own {
            Some(o) => ms - i64::from(o) * 1000,
            None if utc => ms,
            None => {
                // Local wall-clock time: find the offset that holds there.
                let wall = ms.div_euclid(1000);
                let guess = wall - i64::from(offset_at(wall));
                ms - i64::from(offset_at(guess)) * 1000
            }
        };
        if fraction {
            unix_ms.to_string()
        } else {
            unix_ms.div_euclid(1000).to_string()
        }
    };
    Ok(format!("{lead}{result}{tail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_rfc4648_vectors_and_round_trip() {
        for (plain, enc) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64_encode(plain), enc);
            assert_eq!(base64_decode(enc).as_deref(), Ok(plain));
        }
        let text = "Ääkköset \u{1F600}\r\n\t漢字";
        assert_eq!(base64_decode(&base64_encode(text)).as_deref(), Ok(text));
        assert_eq!(base64_decode("Zm9vYg").as_deref(), Ok("foob"), "no padding");
        assert_eq!(
            base64_decode(
                " 
Zm9v
"
            )
            .as_deref(),
            Ok(" 
foo
")
        );
    }

    #[test]
    fn base64_errors_name_the_position() {
        assert_eq!(
            base64_decode("Zm9!"),
            Err(ConvertError::Base64 { position: 4 })
        );
        assert_eq!(
            base64_decode("  Zm-v"),
            Err(ConvertError::Base64 { position: 5 })
        );
        assert_eq!(
            base64_decode("Zm 9v"),
            Err(ConvertError::Base64 { position: 3 }),
            "inner space"
        );
        assert_eq!(
            base64_decode("Zm9vY"),
            Err(ConvertError::Base64 { position: 5 })
        );
        assert_eq!(
            base64_decode("Zg=a"),
            Err(ConvertError::Base64 { position: 4 })
        );
        assert_eq!(
            base64_decode("Zg="),
            Err(ConvertError::Base64 { position: 4 })
        );
        assert_eq!(
            base64_decode("Z==="),
            Err(ConvertError::Base64 { position: 1 })
        );
    }

    #[test]
    fn base64_of_non_utf8_bytes_is_refused() {
        // 0xFF 0xFE
        assert_eq!(base64_decode("//4="), Err(ConvertError::NotUtf8));
    }

    #[test]
    fn url_encoding_keeps_only_unreserved() {
        assert_eq!(url_encode("a b&c=d/é~-._"), "a%20b%26c%3Dd%2F%C3%A9~-._");
        let text = "päivä + 100% ok?";
        assert_eq!(url_decode(&url_encode(text)).as_deref(), Ok(text));
        assert_eq!(url_decode("a+b%20c").as_deref(), Ok("a+b c"), "plus stays");
        assert_eq!(url_decode("%e4%B8%AD").as_deref(), Ok("中"), "either case");
    }

    #[test]
    fn url_decode_errors_name_the_position() {
        assert_eq!(
            url_decode("ab%2"),
            Err(ConvertError::Percent { position: 3 })
        );
        assert_eq!(
            url_decode("äö%zz"),
            Err(ConvertError::Percent { position: 3 })
        );
        assert_eq!(url_decode("%"), Err(ConvertError::Percent { position: 1 }));
        assert_eq!(
            url_decode("x%FFy"),
            Err(ConvertError::Percent { position: 2 }),
            "not UTF-8"
        );
    }

    #[test]
    fn uuid_has_the_v4_shape_and_differs() {
        let u = random_uuid();
        assert_eq!(u.len(), 36);
        let b = u.as_bytes();
        assert!([8, 13, 18, 23].iter().all(|&i| b[i] == b'-'));
        assert_eq!(b[14], b'4');
        assert!(matches!(b[19], b'8' | b'9' | b'a' | b'b'));
        assert!(
            u.bytes()
                .all(|c| c == b'-' || c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        );
        assert_ne!(u, random_uuid());
        assert_eq!(
            uuid_from_bytes([0xff; 16]),
            "ffffffff-ffff-4fff-bfff-ffffffffffff"
        );
    }

    fn utc(s: &str) -> Result<String, ConvertError> {
        convert_timestamp(s, true, &|_| 0)
    }

    #[test]
    fn timestamps_seconds_and_milliseconds_boundary() {
        assert_eq!(utc("0").as_deref(), Ok("1970-01-01T00:00:00Z"));
        assert_eq!(utc("1798192800").as_deref(), Ok("2026-12-25T10:00:00Z"));
        // 10 digits are seconds, 11 are milliseconds.
        assert_eq!(utc("9999999999").as_deref(), Ok("2286-11-20T17:46:39Z"));
        assert_eq!(
            utc("10000000000").as_deref(),
            Ok("1970-04-26T17:46:40.000Z")
        );
        assert_eq!(
            utc("1798192800123").as_deref(),
            Ok("2026-12-25T10:00:00.123Z")
        );
        assert_eq!(utc("-1").as_deref(), Ok("1969-12-31T23:59:59Z"));
        assert_eq!(
            utc("-86400000001").as_deref(),
            Ok("1967-04-06T23:59:59.999Z"),
            "negative milliseconds"
        );
    }

    #[test]
    fn iso_dates_become_unix_time() {
        assert_eq!(utc("2026-12-25T10:00:00Z").as_deref(), Ok("1798192800"));
        assert_eq!(
            utc("2026-12-25T12:00:00+02:00").as_deref(),
            Ok("1798192800")
        );
        assert_eq!(utc("2026-12-25T12:00:00+0200").as_deref(), Ok("1798192800"));
        assert_eq!(
            utc("2026-12-25T05:30:00-04:30").as_deref(),
            Ok("1798192800")
        );
        assert_eq!(
            utc("2026-12-25T10:00:00").as_deref(),
            Ok("1798192800"),
            "UTC zone"
        );
        assert_eq!(utc("2026-12-25 10:00").as_deref(), Ok("1798192800"));
        assert_eq!(utc("2026-12-25").as_deref(), Ok("1798156800"));
        assert_eq!(
            utc("2026-12-25T10:00:00.5Z").as_deref(),
            Ok("1798192800500")
        );
        assert_eq!(
            utc("2026-12-25T10:00:00.123456Z").as_deref(),
            Ok("1798192800123")
        );
        assert_eq!(utc("2024-02-29T00:00:00Z").as_deref(), Ok("1709164800"));
        assert_eq!(
            utc("  1798192800\n").as_deref(),
            Ok("  2026-12-25T10:00:00Z\n")
        );
    }

    #[test]
    fn local_zone_is_used_for_output_and_for_dates_without_offset() {
        let plus2 = |_: i64| 7200;
        let r = convert_timestamp("1798192800", false, &plus2);
        assert_eq!(r.as_deref(), Ok("2026-12-25T12:00:00+02:00"));
        let r = convert_timestamp("2026-12-25T12:00:00", false, &plus2);
        assert_eq!(r.as_deref(), Ok("1798192800"));
        // An explicit offset wins over the zone.
        let r = convert_timestamp("2026-12-25T10:00:00Z", false, &plus2);
        assert_eq!(r.as_deref(), Ok("1798192800"));
        // A zone that changes offset at one instant (DST end, +3 to +2).
        let dst = |t: i64| if t < 1_000_000 { 10800 } else { 7200 };
        let r = convert_timestamp("1970-01-01T05:00:00", false, &dst);
        assert_eq!(r.as_deref(), Ok("7200"));
        assert_eq!(format_offset(-19800), "-05:30");
        assert_eq!(format_offset(0), "+00:00");
    }

    #[test]
    fn bad_timestamps_are_refused() {
        for s in [
            "",
            "abc",
            "12ab",
            "2026-13-01",
            "2026-02-30",
            "2026-12-25T25:00",
            "2026-12-25T10:00:00+25:00",
            "2026-12-25T10",
            "2026-12-25X10:00",
            "2026-12-25T10:00:00.Z",
            "2026-12-25T10:00:00Zjunk",
            "99999999999999999999",
            "9223372036854775807",
            "-",
        ] {
            assert_eq!(utc(s), Err(ConvertError::Timestamp), "{s:?}");
        }
    }

    #[test]
    fn civil_dates_round_trip() {
        for d in (-800_000..800_000).step_by(997) {
            let (y, m, dd) = civil_from_days(d);
            assert_eq!(days_from_civil(y, m, dd), d);
        }
    }
}
