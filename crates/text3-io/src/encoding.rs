/// How a document's text maps to bytes on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEncoding {
    Utf8,
    Utf8Bom,
    Utf16LeBom,
    Utf16BeBom,
    /// UTF-16 without a byte order mark (detected or chosen; saved without
    /// one, as found).
    Utf16Le,
    Utf16Be,
    /// A non-Unicode encoding the user chose explicitly. Only offered for
    /// files whose bytes it reproduces exactly.
    Legacy(&'static encoding_rs::Encoding),
}

impl TextEncoding {
    /// Name for the status bar (encoding names are not translated).
    pub fn name(self) -> &'static str {
        match self {
            TextEncoding::Utf8 => "UTF-8",
            TextEncoding::Utf8Bom => "UTF-8 BOM",
            TextEncoding::Utf16LeBom => "UTF-16 LE BOM",
            TextEncoding::Utf16BeBom => "UTF-16 BE BOM",
            TextEncoding::Utf16Le => "UTF-16 LE",
            TextEncoding::Utf16Be => "UTF-16 BE",
            TextEncoding::Legacy(e) => e.name(),
        }
    }
}

/// Legacy encodings offered for "Reopen with Encoding", most common first.
pub const LEGACY: &[&encoding_rs::Encoding] = &[
    encoding_rs::WINDOWS_1252,
    encoding_rs::ISO_8859_15,
    encoding_rs::WINDOWS_1250,
    encoding_rs::ISO_8859_2,
    encoding_rs::WINDOWS_1251,
    encoding_rs::KOI8_R,
    encoding_rs::WINDOWS_1253,
    encoding_rs::WINDOWS_1254,
    encoding_rs::WINDOWS_1255,
    encoding_rs::WINDOWS_1256,
    encoding_rs::WINDOWS_1257,
    encoding_rs::WINDOWS_874,
    encoding_rs::SHIFT_JIS,
    encoding_rs::EUC_JP,
    encoding_rs::GB18030,
    encoding_rs::BIG5,
    encoding_rs::EUC_KR,
];

/// A character that the target encoding cannot represent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{character:?} (character {index}) cannot be saved as {encoding}")]
pub struct EncodeError {
    pub character: char,
    /// Char index in the text.
    pub index: usize,
    pub encoding: &'static str,
}

const BOM_UTF8: &[u8] = &[0xEF, 0xBB, 0xBF];
const BOM_UTF16LE: &[u8] = &[0xFF, 0xFE];
const BOM_UTF16BE: &[u8] = &[0xFE, 0xFF];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecodeError {
    /// Not valid UTF-8 and no BOM identified another encoding. The caller
    /// must ask the user how to proceed; nothing has been replaced.
    #[error("invalid UTF-8 at byte {offset}")]
    InvalidUtf8 { offset: usize },
    #[error("UTF-16 data has an odd number of bytes")]
    OddUtf16Length,
    #[error("unpaired UTF-16 surrogate at byte {offset}")]
    UnpairedSurrogate { offset: usize },
    #[error("UTF-32 is not supported")]
    Utf32,
    #[error("byte {offset} is not valid in {encoding}")]
    Malformed {
        offset: usize,
        encoding: &'static str,
    },
    /// Decoding works but saving would not reproduce the same bytes.
    #[error("{encoding} cannot reproduce this file exactly")]
    NotReversible { encoding: &'static str },
}

/// Detect the encoding from the BOM and decode strictly.
///
/// # Errors
///
/// [`DecodeError::Utf32`] for a UTF-32 byte order mark.
/// [`DecodeError::InvalidUtf8`] when bytes with a UTF-8 BOM or no BOM are not
/// valid UTF-8. After a UTF-16 BOM, [`DecodeError::OddUtf16Length`] or
/// [`DecodeError::UnpairedSurrogate`].
pub fn decode(bytes: &[u8]) -> Result<(String, TextEncoding), DecodeError> {
    // UTF-32 BOMs; the LE one starts with the UTF-16 LE BOM, so check first.
    if bytes.starts_with(&[0xFF, 0xFE, 0, 0]) || bytes.starts_with(&[0, 0, 0xFE, 0xFF]) {
        return Err(DecodeError::Utf32);
    }
    if let Some(rest) = bytes.strip_prefix(BOM_UTF8) {
        return utf8(rest, BOM_UTF8.len()).map(|s| (s, TextEncoding::Utf8Bom));
    }
    if let Some(rest) = bytes.strip_prefix(BOM_UTF16LE) {
        return utf16(rest, u16::from_le_bytes).map(|s| (s, TextEncoding::Utf16LeBom));
    }
    if let Some(rest) = bytes.strip_prefix(BOM_UTF16BE) {
        return utf16(rest, u16::from_be_bytes).map(|s| (s, TextEncoding::Utf16BeBom));
    }
    let text = utf8(bytes, 0)?;
    // ASCII-only UTF-16 without a BOM is also valid UTF-8 (with NUL
    // bytes). If the NULs follow the UTF-16 pattern, decode it as UTF-16
    // instead; that is exact, so the file still saves byte for byte.
    if text.as_bytes().contains(&0)
        && let Some(enc) = utf16_pattern(bytes, true)
        && let Ok(t) = decode_as(bytes, enc)
    {
        return Ok((t, enc));
    }
    Ok((text, TextEncoding::Utf8))
}

/// Decode a file that was read before as `before`, after another program
/// wrote it (#1190): a byte order mark decides as on opening; an encoding
/// that cannot be detected (legacy, UTF-16 without a mark) is kept unless
/// the bytes show they are in another one now.
///
/// # Errors
///
/// As [`decode`] and [`decode_as`].
pub fn decode_again(
    bytes: &[u8],
    before: TextEncoding,
) -> Result<(String, TextEncoding), DecodeError> {
    let marked = [BOM_UTF8, BOM_UTF16LE, BOM_UTF16BE]
        .iter()
        .any(|bom| bytes.starts_with(bom));
    let keep = !marked
        && match before {
            // Plain UTF-8 text never holds a NUL; UTF-16 lines always do.
            TextEncoding::Utf16Le | TextEncoding::Utf16Be => bytes.contains(&0),
            // ASCII reads the same either way; other bytes that are valid
            // UTF-8 are next to never legacy text.
            TextEncoding::Legacy(_) => {
                bytes.is_ascii() || bytes.contains(&0) || std::str::from_utf8(bytes).is_err()
            }
            _ => false,
        };
    if keep {
        decode_as(bytes, before).map(|text| (text, before))
    } else {
        decode(bytes)
    }
}

/// UTF-16 without a BOM, judged by where the zero bytes are in the first
/// 64 KiB (most bytes of one parity are zero, as in mostly ASCII text).
/// `complete`: `bytes` is the whole file, so its length must be even.
fn utf16_pattern(bytes: &[u8], complete: bool) -> Option<TextEncoding> {
    let sample = &bytes[..bytes.len().min(STREAM_HEAD)];
    let pairs = sample.len() / 2;
    if pairs < 4 || (complete && !bytes.len().is_multiple_of(2)) {
        return None;
    }
    let zero_even = sample.iter().step_by(2).filter(|b| **b == 0).count();
    let zero_odd = sample
        .iter()
        .skip(1)
        .step_by(2)
        .filter(|b| **b == 0)
        .count();
    if zero_odd * 10 >= pairs * 4 && zero_even * 20 < pairs {
        Some(TextEncoding::Utf16Le)
    } else if zero_even * 10 >= pairs * 4 && zero_odd * 20 < pairs {
        Some(TextEncoding::Utf16Be)
    } else {
        None
    }
}

/// Decode with an encoding the user chose. Never replaces bytes; a legacy
/// encoding is accepted only if encoding the result gives back `bytes`.
///
/// # Errors
///
/// [`DecodeError::InvalidUtf8`] for the UTF-8 encodings;
/// [`DecodeError::OddUtf16Length`] or [`DecodeError::UnpairedSurrogate`] for
/// the UTF-16 ones. For a legacy encoding, [`DecodeError::Malformed`] when a
/// byte is not valid in it and [`DecodeError::NotReversible`] when encoding
/// the result would not give back `bytes`.
pub fn decode_as(bytes: &[u8], encoding: TextEncoding) -> Result<String, DecodeError> {
    match encoding {
        TextEncoding::Utf8 => utf8(bytes, 0),
        TextEncoding::Utf8Bom => utf8(
            bytes.strip_prefix(BOM_UTF8).unwrap_or(bytes),
            BOM_UTF8.len(),
        ),
        TextEncoding::Utf16LeBom => utf16(
            bytes.strip_prefix(BOM_UTF16LE).unwrap_or(bytes),
            u16::from_le_bytes,
        ),
        TextEncoding::Utf16BeBom => utf16(
            bytes.strip_prefix(BOM_UTF16BE).unwrap_or(bytes),
            u16::from_be_bytes,
        ),
        TextEncoding::Utf16Le => utf16(bytes, u16::from_le_bytes),
        TextEncoding::Utf16Be => utf16(bytes, u16::from_be_bytes),
        TextEncoding::Legacy(enc) => {
            let mut decoder = enc.new_decoder_without_bom_handling();
            let cap = decoder
                .max_utf8_buffer_length_without_replacement(bytes.len())
                .unwrap_or(bytes.len().saturating_mul(3));
            let mut out = String::with_capacity(cap);
            let (result, read) =
                decoder.decode_to_string_without_replacement(bytes, &mut out, true);
            match result {
                encoding_rs::DecoderResult::InputEmpty => {}
                encoding_rs::DecoderResult::Malformed(bad, _) => {
                    return Err(DecodeError::Malformed {
                        offset: read.saturating_sub(usize::from(bad)),
                        encoding: enc.name(),
                    });
                }
                encoding_rs::DecoderResult::OutputFull => {
                    return Err(DecodeError::Malformed {
                        offset: read,
                        encoding: enc.name(),
                    });
                }
            }
            if encode(&out, encoding).ok().as_deref() != Some(bytes) {
                return Err(DecodeError::NotReversible {
                    encoding: enc.name(),
                });
            }
            Ok(out)
        }
    }
}

/// Encode `text`, including the BOM where the encoding has one. Fails if a
/// character cannot be represented: nothing is ever substituted.
///
/// # Errors
///
/// [`EncodeError`] for the first character a legacy encoding cannot
/// represent. The Unicode encodings never fail.
pub fn encode(text: &str, encoding: TextEncoding) -> Result<Vec<u8>, EncodeError> {
    Ok(match encoding {
        TextEncoding::Utf8 => text.as_bytes().to_vec(),
        TextEncoding::Utf8Bom => [BOM_UTF8, text.as_bytes()].concat(),
        TextEncoding::Utf16LeBom => with_units(BOM_UTF16LE, text, u16::to_le_bytes),
        TextEncoding::Utf16BeBom => with_units(BOM_UTF16BE, text, u16::to_be_bytes),
        TextEncoding::Utf16Le => with_units(&[], text, u16::to_le_bytes),
        TextEncoding::Utf16Be => with_units(&[], text, u16::to_be_bytes),
        TextEncoding::Legacy(enc) => {
            let mut encoder = enc.new_encoder();
            let mut out = Vec::with_capacity(text.len());
            let mut rest = text;
            let mut chars_done = 0;
            loop {
                out.reserve(rest.len() * 4 + 16);
                let (result, read) =
                    encoder.encode_from_utf8_to_vec_without_replacement(rest, &mut out, true);
                match result {
                    encoding_rs::EncoderResult::InputEmpty => break,
                    encoding_rs::EncoderResult::OutputFull => {
                        chars_done += rest[..read].chars().count();
                        rest = &rest[read..];
                    }
                    encoding_rs::EncoderResult::Unmappable(c) => {
                        let index = chars_done + rest[..read].chars().count() - 1;
                        return Err(EncodeError {
                            character: c,
                            index,
                            encoding: enc.name(),
                        });
                    }
                }
            }
            out
        }
    })
}

/// The size of text in an encoding, fed piece by piece (rope chunks)
/// without building the encoded bytes.
pub struct EncodedLen {
    encoding: TextEncoding,
    encoder: Option<encoding_rs::Encoder>,
    len: u64,
    unmappable: bool,
}

impl std::fmt::Debug for EncodedLen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EncodedLen")
            .field("encoding", &self.encoding)
            .field("len", &self.len)
            .finish()
    }
}

impl EncodedLen {
    /// `bom`: count the byte order mark too (a whole file, not a part).
    pub fn new(encoding: TextEncoding, bom: bool) -> Self {
        let bom_len = match encoding {
            TextEncoding::Utf8Bom => BOM_UTF8.len(),
            TextEncoding::Utf16LeBom | TextEncoding::Utf16BeBom => 2,
            _ => 0,
        };
        Self {
            encoding,
            encoder: match encoding {
                TextEncoding::Legacy(e) => Some(e.new_encoder()),
                _ => None,
            },
            len: if bom { bom_len as u64 } else { 0 },
            unmappable: false,
        }
    }

    /// Whether the size of a text in `encoding` is the sum of the sizes of
    /// its parts (without the byte order mark), so a count can be updated
    /// by the parts an edit changed (#749): UTF-8, UTF-16 and every legacy
    /// encoding whose encoder keeps no state from one character to the
    /// next, which is all but ISO-2022-JP (its escape sequences depend on
    /// the text before).
    pub fn additive(encoding: TextEncoding) -> bool {
        match encoding {
            TextEncoding::Legacy(e) => e != encoding_rs::ISO_2022_JP,
            _ => true,
        }
    }

    pub fn feed(&mut self, text: &str) {
        match self.encoding {
            TextEncoding::Utf8 | TextEncoding::Utf8Bom => self.len += text.len() as u64,
            TextEncoding::Utf16LeBom
            | TextEncoding::Utf16BeBom
            | TextEncoding::Utf16Le
            | TextEncoding::Utf16Be => {
                self.len += 2 * text.chars().map(|c| c.len_utf16() as u64).sum::<u64>();
            }
            TextEncoding::Legacy(_) => self.feed_legacy(text, false),
        }
    }

    fn feed_legacy(&mut self, text: &str, last: bool) {
        let Some(encoder) = self.encoder.as_mut() else {
            return;
        };
        if self.unmappable {
            return;
        }
        let mut buf = [0u8; 4096];
        let mut rest = text;
        loop {
            let (result, read, written) =
                encoder.encode_from_utf8_without_replacement(rest, &mut buf, last);
            self.len += written as u64;
            rest = &rest[read..];
            match result {
                encoding_rs::EncoderResult::InputEmpty => return,
                encoding_rs::EncoderResult::OutputFull => {}
                encoding_rs::EncoderResult::Unmappable(_) => {
                    self.unmappable = true;
                    return;
                }
            }
        }
    }

    /// The size in bytes, or `None` when a character cannot be encoded
    /// (the text cannot be saved in this encoding as it is).
    pub fn finish(mut self) -> Option<u64> {
        if matches!(self.encoding, TextEncoding::Legacy(_)) {
            self.feed_legacy("", true);
        }
        (!self.unmappable).then_some(self.len)
    }
}

/// How [`decode`] would start on a file whose first bytes are `head`
/// (the first 64 KiB, or the whole file if shorter): `Some(encoding)`
/// when the file can be decoded piece by piece with [`Utf8Stream`]
/// (UTF-8 with or without a BOM, and not looking like UTF-16), `None`
/// when only the whole-file [`decode`] gives the right answer.
pub(crate) fn streamable(head: &[u8]) -> Option<TextEncoding> {
    if head.starts_with(&[0xFF, 0xFE, 0, 0]) || head.starts_with(&[0, 0, 0xFE, 0xFF]) {
        None
    } else if head.starts_with(BOM_UTF8) {
        Some(TextEncoding::Utf8Bom)
    } else if head.starts_with(BOM_UTF16LE)
        || head.starts_with(BOM_UTF16BE)
        || utf16_pattern(head, false).is_some()
    {
        None
    } else {
        // `decode` takes UTF-16 only when the pattern matches; it does
        // not here, so the answer is UTF-8 even if the text holds NULs.
        Some(TextEncoding::Utf8)
    }
}

pub(crate) const STREAM_HEAD: usize = 64 * 1024;

/// Strict UTF-8 decoding of bytes that arrive in pieces. A character
/// split between pieces is carried over; errors report the same offsets
/// as [`decode`].
pub(crate) struct Utf8Stream {
    carry: [u8; 4],
    carry_len: usize,
    /// File offset of the first byte not yet passed on as text.
    offset: usize,
}

impl Utf8Stream {
    /// `base`: bytes before the text (the BOM).
    pub(crate) fn new(base: usize) -> Self {
        Self {
            carry: [0; 4],
            carry_len: 0,
            offset: base,
        }
    }

    pub(crate) fn feed(
        &mut self,
        mut bytes: &[u8],
        sink: &mut dyn FnMut(&str),
    ) -> Result<(), DecodeError> {
        let invalid = |offset| DecodeError::InvalidUtf8 { offset };
        // Complete a character split by the previous piece.
        while self.carry_len > 0 {
            let Some((&b, rest)) = bytes.split_first() else {
                return Ok(());
            };
            bytes = rest;
            self.carry[self.carry_len] = b;
            self.carry_len += 1;
            match std::str::from_utf8(&self.carry[..self.carry_len]) {
                Ok(s) => {
                    sink(s);
                    self.offset += self.carry_len;
                    self.carry_len = 0;
                }
                Err(e) if e.error_len().is_none() => {}
                Err(_) => return Err(invalid(self.offset)),
            }
        }
        match std::str::from_utf8(bytes) {
            Ok(s) => {
                if !s.is_empty() {
                    sink(s);
                }
                self.offset += bytes.len();
                Ok(())
            }
            Err(e) => {
                let ok = e.valid_up_to();
                if ok > 0 {
                    // Valid by the check above.
                    sink(std::str::from_utf8(&bytes[..ok]).unwrap_or_default());
                }
                self.offset += ok;
                if e.error_len().is_some() {
                    return Err(invalid(self.offset));
                }
                let tail = &bytes[ok..];
                self.carry[..tail.len()].copy_from_slice(tail);
                self.carry_len = tail.len();
                Ok(())
            }
        }
    }

    /// End of input: a character left incomplete is an error.
    pub(crate) fn finish(&self) -> Result<(), DecodeError> {
        if self.carry_len > 0 {
            Err(DecodeError::InvalidUtf8 {
                offset: self.offset,
            })
        } else {
            Ok(())
        }
    }
}

fn utf8(bytes: &[u8], base: usize) -> Result<String, DecodeError> {
    String::from_utf8(bytes.to_vec()).map_err(|e| DecodeError::InvalidUtf8 {
        offset: base + e.utf8_error().valid_up_to(),
    })
}

fn utf16(bytes: &[u8], read: fn([u8; 2]) -> u16) -> Result<String, DecodeError> {
    let (pairs, rest) = bytes.as_chunks::<2>();
    if !rest.is_empty() {
        return Err(DecodeError::OddUtf16Length);
    }
    let units = pairs.iter().map(|&pair| read(pair));
    let mut out = String::with_capacity(bytes.len() / 2);
    let mut offset = 2; // after the BOM
    for r in char::decode_utf16(units) {
        match r {
            Ok(c) => {
                offset += c.len_utf16() * 2;
                out.push(c);
            }
            Err(_) => return Err(DecodeError::UnpairedSurrogate { offset }),
        }
    }
    Ok(out)
}

fn with_units(bom: &[u8], text: &str, write: fn(u16) -> [u8; 2]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bom.len() + text.len() * 2);
    out.extend_from_slice(bom);
    for u in text.encode_utf16() {
        out.extend_from_slice(&write(u));
    }
    out
}

/// Guess the encoding of bytes that are not valid UTF-8 and have no BOM:
/// UTF-16 without a BOM (most bytes of one parity are zero, as in mostly
/// ASCII text) or, failing that, a legacy encoding guessed from byte
/// statistics. Only encodings that decode `bytes` exactly are returned.
/// A guess, to be shown to the user, except for UTF-16 (see
/// [`is_confident`]).
pub fn guess(bytes: &[u8]) -> Option<TextEncoding> {
    guess_with(bytes, true, |enc| decode_as(bytes, enc).is_ok())
}

/// [`guess`] from the first bytes of a file too large to read whole
/// (`head`, at least 64 KiB when the file is longer). The result is not
/// checked against the whole file: opening with it still verifies an exact
/// round trip and fails cleanly otherwise.
pub fn guess_head(head: &[u8]) -> Option<TextEncoding> {
    // Cut at an even length so a UTF-16 unit is never split.
    let head = &head[..head.len() & !1];
    guess_with(head, false, |_| true)
}

fn guess_with(
    bytes: &[u8],
    complete: bool,
    decodes: impl Fn(TextEncoding) -> bool,
) -> Option<TextEncoding> {
    let sample = &bytes[..bytes.len().min(64 * 1024)];
    if let Some(enc) = utf16_pattern(bytes, complete).filter(|e| decodes(*e)) {
        return Some(enc);
    }
    let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    detector.feed(sample, complete && sample.len() == bytes.len());
    let enc = detector.guess(None, chardetng::Utf8Detection::Deny);
    let enc = TextEncoding::Legacy(enc);
    (enc != TextEncoding::Legacy(encoding_rs::UTF_8) && decodes(enc)).then_some(enc)
}

/// Whether a [`guess`] is safe to apply without asking: UTF-16 decodes
/// losslessly and the zero-byte pattern is unambiguous.
pub fn is_confident(enc: TextEncoding) -> bool {
    matches!(enc, TextEncoding::Utf16Le | TextEncoding::Utf16Be)
}

#[cfg(test)]
mod tests {

    #[test]
    fn encoded_len_matches_encode() {
        use super::*;
        let text = "Grüße, 世界! \u{1F600}\r\n";
        for enc in [
            TextEncoding::Utf8,
            TextEncoding::Utf8Bom,
            TextEncoding::Utf16LeBom,
            TextEncoding::Utf16Be,
        ] {
            let mut n = EncodedLen::new(enc, true);
            // Fed in pieces, as rope chunks are.
            for piece in ["Grüße, ", "世界! \u{1F600}", "\r\n"] {
                n.feed(piece);
            }
            assert_eq!(n.finish(), Some(encode(text, enc).unwrap().len() as u64));
        }
        let mut part = EncodedLen::new(TextEncoding::Utf8Bom, false);
        part.feed("abc");
        assert_eq!(part.finish(), Some(3));
        let sjis = TextEncoding::Legacy(encoding_rs::SHIFT_JIS);
        let mut n = EncodedLen::new(sjis, true);
        n.feed(&"日本語abc".repeat(2000));
        let expected = encode(&"日本語abc".repeat(2000), sjis).unwrap().len() as u64;
        assert_eq!(n.finish(), Some(expected));
        let mut bad = EncodedLen::new(TextEncoding::Legacy(encoding_rs::WINDOWS_1252), true);
        bad.feed("a世");
        assert_eq!(bad.finish(), None);
    }

    /// #749: where `additive` says so, the size of a text is the sum of
    /// the sizes of its parts, cut anywhere (lines, as the count is
    /// updated); ISO-2022-JP is the one encoding where it is not.
    #[test]
    fn additive_encodings_sum_their_parts() {
        use super::*;
        let sample = "abc 日本語 ｶﾀｶﾅ ä\r\nxyz 한국어 é 漢字 Ωж ¤\n";
        let size = |enc: TextEncoding, s: &str| {
            let mut n = EncodedLen::new(enc, false);
            n.feed(s);
            n.finish()
        };
        let mut all: Vec<TextEncoding> = vec![
            TextEncoding::Utf8,
            TextEncoding::Utf16Le,
            TextEncoding::Utf16BeBom,
        ];
        all.extend(LEGACY.iter().map(|e| TextEncoding::Legacy(e)));
        all.push(TextEncoding::Legacy(encoding_rs::ISO_2022_JP));
        for enc in all {
            // The characters this encoding has.
            let chars: Vec<char> = sample
                .chars()
                .filter(|c| size(enc, &c.to_string()).is_some())
                .collect();
            let text: String = chars.iter().collect();
            let whole = size(enc, &text);
            assert!(whole.is_some(), "{enc:?}");
            let n = chars.len();
            let cuts = [0, n / 5, n / 3, n / 2, 2 * n / 3, n];
            let parts: Option<u64> = cuts
                .windows(2)
                .map(|w| size(enc, &chars[w[0]..w[1]].iter().collect::<String>()))
                .sum();
            if EncodedLen::additive(enc) {
                assert_eq!(parts, whole, "{enc:?}");
            } else {
                assert_ne!(parts, whole, "{enc:?} said not additive");
            }
        }
    }

    #[test]
    fn ascii_utf16_without_bom_is_not_read_as_utf8() {
        let bytes: Vec<u8> = "Hello\nworld\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let (text, enc) = decode(&bytes).unwrap();
        assert_eq!(
            (text.as_str(), enc),
            ("Hello\nworld\n", TextEncoding::Utf16Le)
        );
        assert_eq!(encode(&text, enc).unwrap(), bytes, "round trip");
        let be: Vec<u8> = "Hello\nworld\n"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        assert_eq!(decode(&be).unwrap().1, TextEncoding::Utf16Be);
        // A few NULs in real UTF-8 text do not trigger it.
        assert_eq!(decode(b"abc\0def ghi jkl\n").unwrap().1, TextEncoding::Utf8);
    }

    #[test]
    fn guess_from_head_of_large_file() {
        let text = "Hyvää päivää, näin äänekäs öljy. ".repeat(4000);
        let latin1 = encode(&text, TextEncoding::Legacy(encoding_rs::WINDOWS_1252)).unwrap();
        assert_eq!(
            guess_head(&latin1[..64 * 1024 + 3]),
            Some(TextEncoding::Legacy(encoding_rs::WINDOWS_1252))
        );
        let utf16 = encode(&text, TextEncoding::Utf16Le).unwrap();
        assert_eq!(
            guess_head(&utf16[..64 * 1024 + 1]),
            Some(TextEncoding::Utf16Le),
            "odd cut"
        );
        assert_eq!(
            guess_head(&utf16[..64 * 1024]),
            guess(&utf16),
            "same answer as a full guess"
        );
    }
    use super::*;

    fn round_trip(bytes: &[u8], expected: TextEncoding) {
        let (text, enc) = decode(bytes).expect("decodes");
        assert_eq!(enc, expected);
        assert_eq!(encode(&text, enc).unwrap(), bytes, "bytes must round-trip");
    }

    #[test]
    fn guesses_utf16_without_bom_and_legacy_text() {
        let text = "Hello, Text3!\r\nUTF-16 without a byte order mark.\r\n";
        let le = encode(text, TextEncoding::Utf16Le).unwrap();
        let be = encode(text, TextEncoding::Utf16Be).unwrap();
        assert!(!le.starts_with(BOM_UTF16LE) && !be.starts_with(BOM_UTF16BE));
        assert_eq!(guess(&le), Some(TextEncoding::Utf16Le));
        assert_eq!(guess(&be), Some(TextEncoding::Utf16Be));
        assert_eq!(decode_as(&le, TextEncoding::Utf16Le).unwrap(), text);
        assert!(is_confident(TextEncoding::Utf16Le));
        // Finnish in Windows-1252 / ISO-8859-1 style bytes.
        let latin = encoding_rs::WINDOWS_1252
            .encode("Hyvää päivää, äidinkieli ja öljy. Ääkköset ovat tärkeitä.")
            .0
            .into_owned();
        let g = guess(&latin).expect("a legacy guess");
        assert!(matches!(g, TextEncoding::Legacy(_)), "{g:?}");
        assert!(!is_confident(g));
        assert_eq!(
            decode_as(&latin, g).unwrap(),
            "Hyvää päivää, äidinkieli ja öljy. Ääkköset ovat tärkeitä."
        );
        // Japanese Shift_JIS.
        let sjis = encoding_rs::SHIFT_JIS
            .encode("日本語のテキストです。これはテストです。")
            .0
            .into_owned();
        assert_eq!(
            guess(&sjis),
            Some(TextEncoding::Legacy(encoding_rs::SHIFT_JIS))
        );
    }

    #[test]
    fn round_trips_supported_encodings() {
        round_trip(b"", TextEncoding::Utf8);
        round_trip("a\r\nb\nc\r é🙂".as_bytes(), TextEncoding::Utf8);
        round_trip(b"\xEF\xBB\xBFhi\r\n", TextEncoding::Utf8Bom);
        round_trip(b"\xEF\xBB\xBF", TextEncoding::Utf8Bom);
        round_trip(
            &encode("a\r\n🙂", TextEncoding::Utf16LeBom).unwrap(),
            TextEncoding::Utf16LeBom,
        );
        round_trip(
            &encode("a\n漢", TextEncoding::Utf16BeBom).unwrap(),
            TextEncoding::Utf16BeBom,
        );
    }

    #[test]
    fn legacy_round_trip_and_refusals() {
        use encoding_rs::{SHIFT_JIS, WINDOWS_1252};
        let w = TextEncoding::Legacy(WINDOWS_1252);
        // "café €" in Windows-1252, plus every byte value.
        let mut bytes = b"caf\xE9 \x80\r\n".to_vec();
        bytes.extend(0u8..=255);
        let text = decode_as(&bytes, w).unwrap();
        assert!(text.starts_with("café €\r\n"));
        assert_eq!(encode(&text, w).unwrap(), bytes);
        let err = encode("ok 漢", w).unwrap_err();
        assert_eq!((err.character, err.index), ('漢', 3));
        let sj = TextEncoding::Legacy(SHIFT_JIS);
        let jp = encode("日本語テキスト", sj).unwrap();
        assert_eq!(decode_as(&jp, sj).unwrap(), "日本語テキスト");
        assert!(matches!(
            decode_as(b"\x82", sj),
            Err(DecodeError::Malformed { .. })
        ));
    }

    #[test]
    fn utf16le_known_bytes() {
        let (t, e) = decode(b"\xFF\xFEa\x00\n\x00").unwrap();
        assert_eq!((t.as_str(), e), ("a\n", TextEncoding::Utf16LeBom));
    }

    #[test]
    fn invalid_utf8_is_reported_not_replaced() {
        assert_eq!(
            decode(b"ok\xFFno"),
            Err(DecodeError::InvalidUtf8 { offset: 2 })
        );
        assert_eq!(
            decode(b"\xEF\xBB\xBFx\xC3"),
            Err(DecodeError::InvalidUtf8 { offset: 4 })
        );
    }

    #[test]
    fn utf32_is_rejected_not_misread() {
        assert_eq!(decode(b"\xFF\xFE\0\0a\0\0\0"), Err(DecodeError::Utf32));
        assert_eq!(decode(b"\0\0\xFE\xFF\0\0\0a"), Err(DecodeError::Utf32));
    }

    #[test]
    fn malformed_utf16_is_reported() {
        assert_eq!(decode(b"\xFF\xFEa"), Err(DecodeError::OddUtf16Length));
        // Lone high surrogate D800 after "a".
        assert_eq!(
            decode(b"\xFF\xFEa\x00\x00\xD8"),
            Err(DecodeError::UnpairedSurrogate { offset: 4 })
        );
    }
}

#[cfg(test)]
mod decode_again_tests {
    use super::*;

    const LATIN: TextEncoding = TextEncoding::Legacy(encoding_rs::WINDOWS_1252);

    fn again(bytes: &[u8], before: TextEncoding) -> (String, TextEncoding) {
        decode_again(bytes, before).unwrap()
    }

    /// #1190: what cannot be detected is kept, until the bytes say else.
    #[test]
    fn a_chosen_encoding_is_kept_unless_the_bytes_changed_it() {
        assert_eq!(again(b"caf\xe9", LATIN), ("café".into(), LATIN));
        assert_eq!(again(b"cafe", LATIN).1, LATIN);
        assert_eq!(
            again("café".as_bytes(), LATIN),
            ("café".into(), TextEncoding::Utf8)
        );
        assert_eq!(again(b"\xef\xbb\xbfa", LATIN).1, TextEncoding::Utf8Bom);
        let le = TextEncoding::Utf16Le;
        assert_eq!(again(b"\x0a\x4e\n\0", le), ("\u{4e0a}\n".into(), le));
        assert_eq!(again(b"a\n", le), ("a\n".into(), TextEncoding::Utf8));
        assert_eq!(again(b"a", TextEncoding::Utf8Bom).1, TextEncoding::Utf8);
        assert!(decode_again(b"caf\xe9", TextEncoding::Utf8).is_err());
    }
}
