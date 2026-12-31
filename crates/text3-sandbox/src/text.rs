//! Text that comes from the module, made safe to show.

/// At most `max` characters of `text`, without control characters and
/// without the characters that reorder or break lines (Unicode Standard,
/// Annex #9: the bidirectional formatting characters; U+2028 and U+2029).
/// A tab or line break becomes a space.
pub(crate) fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\t' | '\n' | '\r' => Some(' '),
            '\u{061c}' | '\u{200e}' | '\u{200f}' => None,
            '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => None,
            c if c.is_control() => None,
            c => Some(c),
        })
        .take(max)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn every_reordering_character_goes() {
        let marks = "\u{061c}\u{200e}\u{200f}\u{202a}\u{202b}\u{202c}\u{202d}\u{202e}\
                     \u{2066}\u{2067}\u{2068}\u{2069}\u{2028}\u{2029}\u{0}\u{7f}\u{9b}";
        assert_eq!(clean(marks, 100), "");
        assert_eq!(clean("a é 🐈\r\n", 100), "a é 🐈  ");
    }
}
