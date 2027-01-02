//! Vim mode's text objects and `f`/`t` targets (#1276), written from
//! Vim's user documentation (`:help text-objects`, `:help f`).

use ropey::Rope;

use super::{Kind, Line, Mv, Span, at, bounds, cls, next, prev};

/// `f`, `F`, `t` or `T` (`kind`) and its character: the `count`th one on
/// the caret's line, or the place next to it. `None` without one.
pub(super) fn find_char(
    r: &Rope,
    caret: usize,
    kind: char,
    target: char,
    count: usize,
) -> Option<Mv> {
    let l = bounds(r, caret);
    let forward = matches!(kind, 'f' | 't');
    let mut i = caret;
    let mut left = count;
    while left > 0 {
        let j = if forward { next(r, i) } else { prev(r, i) };
        if j == i || (forward && j >= l.end) || (!forward && j < l.start) {
            return None;
        }
        i = j;
        if r.char(i) == target {
            left -= 1;
        }
    }
    let to = match kind {
        't' => prev(r, i),
        'T' => next(r, i),
        _ => i,
    };
    Some(Mv {
        to,
        kind: if forward { Kind::Incl } else { Kind::Excl },
    })
}

/// The text object named by `c` at the caret: `a…` (`around`) or `i…`.
/// `None` when there is none there, or the key names no object.
pub(super) fn text_object(
    r: &Rope,
    caret: usize,
    around: bool,
    c: char,
    count: usize,
) -> Option<Span> {
    match c {
        'w' => word(r, caret, around, count),
        '"' | '\'' => quoted(r, caret, around, c, count),
        '(' | ')' | 'b' => block(r, caret, around, ('(', ')'), count),
        '[' | ']' => block(r, caret, around, ('[', ']'), count),
        '{' | '}' | 'B' => block(r, caret, around, ('{', '}'), count),
        _ => None,
    }
}

fn span(from: usize, to: usize) -> Span {
    Span {
        from,
        to,
        linewise: false,
    }
}

fn blank(r: &Rope, i: usize) -> bool {
    matches!(at(r, i), Some(' ' | '\t'))
}

/// One past the run of characters of the same class that starts at `i`.
fn run_end(r: &Rope, i: usize, l: Line) -> usize {
    let k = cls(r.char(i));
    let mut j = next(r, i);
    while j < l.end && cls(r.char(j)) == k {
        j = next(r, j);
    }
    j
}

/// `iw` counts runs of word characters, punctuation and white space; `aw`
/// counts words with the white space after them (before them, when none
/// follows and it is not the line's indent). Both stay on the line.
fn word(r: &Rope, caret: usize, around: bool, count: usize) -> Option<Span> {
    let l = bounds(r, caret);
    if caret >= l.end {
        return None;
    }
    let k = cls(r.char(caret));
    let mut from = caret;
    while from > l.start && cls(r.char(prev(r, from))) == k {
        from = prev(r, from);
    }
    let mut to = run_end(r, from, l);
    let space = |i: usize| i < l.end && cls(r.char(i)) == 0;
    if !around {
        for _ in 1..count {
            if to >= l.end {
                return None;
            }
            to = run_end(r, to, l);
        }
        return Some(span(from, to));
    }
    let mut trailing = false;
    for n in 0..count {
        // From white space each unit is it and the word after it.
        if k == 0 {
            if n > 0 && space(to) {
                to = run_end(r, to, l);
            }
            if to >= l.end {
                return None;
            }
            to = run_end(r, to, l);
        } else {
            if n > 0 {
                if to >= l.end {
                    return None;
                }
                to = run_end(r, to, l);
            }
            trailing = space(to);
            if trailing {
                to = run_end(r, to, l);
            }
        }
    }
    if k != 0 && !trailing {
        let mut lead = from;
        while lead > l.start && blank(r, lead - 1) {
            lead -= 1;
        }
        if lead > l.start {
            from = lead;
        }
    }
    Some(span(from, to))
}

/// `i"` and `a"`, within the line. Quotes pair up from the line's start; a
/// caret that is not on one takes the quotes around it, or else the first
/// pair after it. A quote after a backslash is text.
fn quoted(r: &Rope, caret: usize, around: bool, q: char, count: usize) -> Option<Span> {
    let l = bounds(r, caret);
    let mut quotes = Vec::new();
    let mut escaped = false;
    for (i, c) in (l.start..l.end).zip(r.chars_at(l.start)) {
        if c == q && !escaped {
            quotes.push(i);
        }
        escaped = c == '\\' && !escaped;
    }
    let after = quotes.partition_point(|&i| i < caret);
    let first = if quotes.get(after) == Some(&caret) {
        after - after % 2
    } else {
        after.saturating_sub(1)
    };
    let (open, close) = (*quotes.get(first)?, *quotes.get(first + 1)?);
    if !around {
        // A count of two takes the quotes too.
        return Some(if count > 1 {
            span(open, close + 1)
        } else {
            span(open + 1, close)
        });
    }
    let (mut from, mut to) = (open, close + 1);
    while to < l.end && blank(r, to) {
        to += 1;
    }
    if to == close + 1 {
        while from > l.start && blank(r, from - 1) {
            from -= 1;
        }
    }
    Some(span(from, to))
}

/// The unmatched `open` before `end`.
fn opening(r: &Rope, end: usize, (open, close): (char, char)) -> Option<usize> {
    let mut chars = r.chars_at(end);
    let mut i = end;
    let mut depth = 0usize;
    while let Some(c) = chars.prev() {
        i -= 1;
        if c == close {
            depth += 1;
        } else if c == open {
            if depth == 0 {
                return Some(i);
            }
            depth -= 1;
        }
    }
    None
}

/// The `close` that matches an `open` just before `from`.
fn closing(r: &Rope, from: usize, (open, close): (char, char)) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in (from..).zip(r.chars_at(from)) {
        if c == open {
            depth += 1;
        } else if c == close {
            if depth == 0 {
                return Some(i);
            }
            depth -= 1;
        }
    }
    None
}

/// `i(` and `a(` and their like: the `count`th pair around the caret, a
/// caret on a bracket being inside its pair. Inside a pair whose brackets
/// end and begin their lines, the breaks next to them stay.
fn block(r: &Rope, caret: usize, around: bool, pair: (char, char), count: usize) -> Option<Span> {
    let mut open = if at(r, caret) == Some(pair.0) {
        caret
    } else {
        opening(r, caret, pair)?
    };
    for _ in 1..count {
        open = opening(r, open, pair)?;
    }
    let close = closing(r, open + 1, pair)?;
    if around {
        return Some(span(open, next(r, close)));
    }
    let (mut from, mut to) = (next(r, open), close);
    let (first, last) = (bounds(r, open), bounds(r, close));
    if first.start == last.start {
        return Some(span(from, to));
    }
    let opens_line = from >= first.end;
    let closes_line = (last.start..close).all(|i| blank(r, i));
    if opens_line {
        from = first.next;
    }
    if closes_line {
        let before = bounds(r, last.start - 1);
        if opens_line && from < last.start {
            return Some(Span {
                from,
                to: before.start,
                linewise: true,
            });
        }
        to = before.end;
    }
    Some(span(from, to.max(from)))
}
