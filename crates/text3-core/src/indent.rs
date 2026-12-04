//! Guess a document's indentation from its text (#563): whether its lines
//! are indented with tabs or spaces, and how many spaces one level is.
//!
//! Only the first [`SAMPLE_LINES`] lines are read, and only their leading
//! whitespace, so the guess costs next to nothing when a file opens. The
//! text is never changed.

use ropey::Rope;

/// Lines read from the start of the document.
pub const SAMPLE_LINES: usize = 1000;

/// What a document's indentation looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentGuess {
    /// Lines are indented with tab characters.
    Tabs,
    /// Lines are indented with spaces, `Some(n)` columns per level when
    /// the step between lines shows it.
    Spaces(Option<usize>),
}

/// The indentation most indented lines of `rope` use, or `None` when the
/// sample has no indented lines or as many tab- as space-indented ones.
///
/// A line counts as tab-indented when its indentation starts with a tab
/// (alignment spaces after it, as in Go, do not matter) and as
/// space-indented when it starts with two or more spaces; a single space
/// (` * ` inside a block comment) is ignored. The width is the most common
/// step, 2 to 8 columns, between neighbouring space-indented lines (ties:
/// the smaller step). Blank lines are skipped.
pub fn guess(rope: &Rope) -> Option<IndentGuess> {
    let mut tab_lines = 0usize;
    let mut space_lines = 0usize;
    // Steps of 2..=8 columns between neighbouring lines, by width.
    let mut steps = [0usize; 9];
    // Indentation of the previous non-blank line in spaces (`None` after
    // a tab-indented line).
    let mut prev: Option<usize> = Some(0);
    for line in rope.lines().take(SAMPLE_LINES) {
        let mut spaces = 0usize;
        let mut first = None;
        let mut blank = true;
        for c in line.chars() {
            match c {
                ' ' => spaces += 1,
                '\t' => {}
                '\n' | '\r' => break,
                _ => {
                    blank = false;
                    break;
                }
            }
            first.get_or_insert(c);
        }
        if blank {
            continue;
        }
        if first == Some('\t') {
            tab_lines += 1;
            prev = None;
            continue;
        }
        // Spaces followed by a tab: the spaces still give the step.
        if spaces >= 2 {
            space_lines += 1;
        }
        if let Some(p) = prev {
            let step = spaces.abs_diff(p);
            if (2..=8).contains(&step) {
                steps[step] += 1;
            }
        }
        prev = Some(spaces);
    }
    if tab_lines == space_lines {
        return None;
    }
    if tab_lines > space_lines {
        return Some(IndentGuess::Tabs);
    }
    // `max_by_key` keeps the last maximum: walk from wide to narrow so a
    // tie goes to the smaller step.
    let width = (2..=8usize)
        .rev()
        .filter(|&w| steps[w] > 0)
        .max_by_key(|&w| steps[w]);
    Some(IndentGuess::Spaces(width))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(text: &str) -> Option<IndentGuess> {
        guess(&Rope::from_str(text))
    }

    const RUST: &str = "\
//! A module.

/// Docs.
pub fn main() {
    let x = 1;
    if x > 0 {
        println!(\"{x}\");
    }
    /*
     * A block comment.
     */
    match x {
        1 => {
            work();
        }
        _ => {}
    }
}
";

    #[test]
    fn rust_with_four_spaces() {
        assert_eq!(g(RUST), Some(IndentGuess::Spaces(Some(4))));
        // CRLF line endings make no difference.
        assert_eq!(
            g(&RUST.replace('\n', "\r\n")),
            Some(IndentGuess::Spaces(Some(4)))
        );
    }

    #[test]
    fn python_with_four_spaces() {
        let py = "\
import os


class A:
    \"\"\"Doc.\"\"\"

    def f(self, x):
        if x:
            return [
                1,
                2,
            ]
        return None
";
        assert_eq!(g(py), Some(IndentGuess::Spaces(Some(4))));
    }

    #[test]
    fn yaml_with_two_spaces() {
        let yaml = "\
on:
  push:
    branches: [main]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
";
        assert_eq!(g(yaml), Some(IndentGuess::Spaces(Some(2))));
    }

    #[test]
    fn makefile_with_tabs() {
        let make = "\
CFLAGS = -O2 \\
         -Wall

all: app

app: main.o util.o
\t$(CC) -o $@ $^

clean:
\trm -f app *.o
";
        assert_eq!(g(make), Some(IndentGuess::Tabs));
    }

    #[test]
    fn go_with_tabs_and_alignment_spaces() {
        let go = "\
package main

import (
\t\"fmt\"
)

type T struct {
\tName  string // aligned
\tCount int
}

func main() {
\tfor i := 0; i < 3; i++ {
\t\tfmt.Println(i)
\t}
}
";
        assert_eq!(g(go), Some(IndentGuess::Tabs));
    }

    #[test]
    fn no_indentation_or_a_tie_guesses_nothing() {
        assert_eq!(g(""), None);
        assert_eq!(g("a\nb\n\n   \nc"), None);
        // Single spaces (block comment continuation) are no indentation.
        assert_eq!(g("/*\n * a\n */\n"), None);
        assert_eq!(g("a\n\tb\n    c\n"), None);
    }

    #[test]
    fn the_majority_wins_in_mixed_files() {
        assert_eq!(g("a\n\tb\n\tc\n    d\n"), Some(IndentGuess::Tabs));
        assert_eq!(g("a\n  b\n  c\n\td\n"), Some(IndentGuess::Spaces(Some(2))));
    }

    #[test]
    fn width_ties_take_the_smaller_step() {
        // Steps of 4 then 2, once each.
        assert_eq!(g("a\n    b\n      c\n"), Some(IndentGuess::Spaces(Some(2))));
        // Spaces without a clear step between 2 and 8 columns.
        assert_eq!(
            g("a\n          b\n          c\n"),
            Some(IndentGuess::Spaces(None))
        );
    }

    #[test]
    fn only_the_sample_is_read() {
        let mut text = "x\n".repeat(SAMPLE_LINES);
        text.push_str("\tlate\n");
        assert_eq!(g(&text), None);
    }
}
