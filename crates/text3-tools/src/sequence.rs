//! Number sequences for inserting at many cursors (Column Editor, roadmap).
//!
//! `N` counts up from N by 1, `N+S` / `N-S` by S. Leading zeros keep the
//! width (`001` → 001, 002, …, 010). `0x0A` counts in hexadecimal (the
//! digits' case is kept), `0b101` in binary, with the same zero rule.
//! Anything else is not a sequence: the caller inserts it as text.

/// Why a sequence cannot be produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SequenceError {
    /// A value would go below zero or beyond 64 bits.
    OutOfRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Spec {
    start: u64,
    step: i128,
    radix: u32,
    width: usize,
    upper: bool,
    prefix: &'static str,
}

fn parse(spec: &str) -> Option<Spec> {
    let spec = spec.trim();
    let (head, step) = match spec.find(['+', '-']).filter(|&i| i > 0) {
        Some(i) => {
            let s: i128 = spec[i + 1..].trim().parse().ok()?;
            let s = if spec.as_bytes()[i] == b'-' { -s } else { s };
            (spec[..i].trim(), s)
        }
        None => (spec, 1),
    };
    let (prefix, digits, radix) =
        if let Some(d) = head.strip_prefix("0x").or(head.strip_prefix("0X")) {
            (&head[..2], d, 16)
        } else if let Some(d) = head.strip_prefix("0b").or(head.strip_prefix("0B")) {
            (&head[..2], d, 2)
        } else {
            ("", head, 10)
        };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let start = u64::from_str_radix(digits, radix).ok()?;
    let prefix = match prefix {
        "0x" => "0x",
        "0X" => "0X",
        "0b" => "0b",
        "0B" => "0B",
        _ => "",
    };
    Some(Spec {
        start,
        step,
        radix,
        // Leading zeros fix the width; otherwise numbers take what they need.
        width: if digits.len() > 1 && digits.starts_with('0') {
            digits.len()
        } else {
            0
        },
        // Hex letters follow the input; without letters (0x09), uppercase.
        upper: !digits.chars().any(|c| c.is_ascii_lowercase()),
        prefix,
    })
}

/// What to insert for `input` at `n` cursors: the sequence's values, or the
/// text itself (a leading `'` makes a number text and is dropped).
///
/// # Errors
///
/// Returns [`SequenceError::OutOfRange`] with the 1-based number of the
/// first cursor whose value would be below zero or above `u64::MAX`. Text
/// that is not a sequence, or starts with `'`, never fails.
pub fn expand(input: &str, n: usize) -> Result<Vec<String>, (SequenceError, usize)> {
    if let Some(text) = input.strip_prefix('\'') {
        return Ok(vec![text.to_owned(); n]);
    }
    match values(input, n) {
        Some(Ok(v)) => Ok(v),
        Some(Err(e)) => Err((e, first_bad(input, n))),
        None => Ok(vec![input.to_owned(); n]),
    }
}

/// The 1-based cursor whose value is out of range.
fn first_bad(input: &str, n: usize) -> usize {
    (1..=n)
        .find(|&k| matches!(values(input, k), Some(Err(_))))
        .unwrap_or(n)
}

/// Whether the error is a value below zero (else beyond 64 bits).
pub fn goes_below_zero(input: &str) -> bool {
    parse(input).is_some_and(|s| s.step < 0)
}

/// Whether `spec` is a number sequence (otherwise it is text).
pub fn is_sequence(spec: &str) -> bool {
    parse(spec).is_some()
}

/// The first `n` values of `spec`, or `None` when it is text.
pub fn values(spec: &str, n: usize) -> Option<Result<Vec<String>, SequenceError>> {
    let s = parse(spec)?;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let v = i128::from(s.start) + s.step * k as i128;
        let Ok(v) = u64::try_from(v) else {
            return Some(Err(SequenceError::OutOfRange));
        };
        let digits = match s.radix {
            16 if s.upper => format!("{v:X}"),
            16 => format!("{v:x}"),
            2 => format!("{v:b}"),
            _ => v.to_string(),
        };
        out.push(format!("{}{digits:0>w$}", s.prefix, w = s.width));
    }
    Some(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(spec: &str, n: usize) -> Vec<String> {
        values(spec, n).unwrap().unwrap()
    }

    #[test]
    fn decimal_steps_and_widths() {
        assert_eq!(v("1", 3), ["1", "2", "3"]);
        assert_eq!(v("10+5", 3), ["10", "15", "20"]);
        assert_eq!(v("10 - 3", 3), ["10", "7", "4"]);
        assert_eq!(v("001", 3), ["001", "002", "003"]);
        assert_eq!(v("8", 3), ["8", "9", "10"], "width grows past the digits");
        assert_eq!(v("098", 3), ["098", "099", "100"]);
    }

    #[test]
    fn hexadecimal_and_binary() {
        assert_eq!(v("0x0A", 3), ["0x0A", "0x0B", "0x0C"]);
        assert_eq!(v("0xfe", 3), ["0xfe", "0xff", "0x100"]);
        assert_eq!(v("0b001", 3), ["0b001", "0b010", "0b011"]);
    }

    #[test]
    fn literal_prefix_and_expand() {
        assert_eq!(expand("'001", 2), Ok(vec!["001".into(), "001".into()]));
        assert_eq!(expand("abc", 2), Ok(vec!["abc".into(), "abc".into()]));
        assert_eq!(expand("5-2", 4), Err((SequenceError::OutOfRange, 4)));
        assert_eq!(v("0x09", 2), ["0x09", "0x0A"], "no letters: uppercase");
    }

    #[test]
    fn text_and_errors() {
        for text in ["", "abc", "-1", "1.5", "x1", "0x", "1+", "+3", "1+x"] {
            assert!(values(text, 3).is_none(), "{text:?} is text");
        }
        assert_eq!(values("1-1", 3), Some(Err(SequenceError::OutOfRange)));
        assert_eq!(
            values("18446744073709551615", 2),
            Some(Err(SequenceError::OutOfRange))
        );
    }
}
