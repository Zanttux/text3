//! Text that comes from the module, made safe to show.

/// At most `max` characters of `text`, without control characters and
/// without the characters that reorder or break lines (Unicode Standard,
/// Annex #9: the bidirectional formatting characters; U+2028 and U+2029) or
/// do not show. The joiners stay: scripts and emoji need them.
/// A tab or line break becomes a space.
pub(crate) fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter_map(|c| match c {
            '\t' | '\n' | '\r' => Some(' '),
            '\u{061c}' | '\u{200e}' | '\u{200f}' => None,
            // Without width, and tags: text could hide in them.
            '\u{ad}' | '\u{200b}' | '\u{2060}'..='\u{2064}' | '\u{feff}' => None,
            '\u{e0000}'..='\u{e007f}' => None,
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

    #[test]
    fn what_does_not_show_goes_but_joiners_stay() {
        let hidden = "\u{ad}\u{200b}\u{2060}\u{2064}\u{feff}\u{e0001}\u{e0041}\u{e007f}";
        assert_eq!(clean(hidden, 100), "");
        // Persian and family emoji need them.
        assert_eq!(clean("\u{200c}\u{200d}", 100), "\u{200c}\u{200d}");
    }
}
