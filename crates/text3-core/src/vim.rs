//! Optional Vim key mode, slice 1 (#958, design in #930): a pure key-state
//! machine with no UI. The host feeds abstract key events plus the current
//! text and caret; the machine answers with [`Action`]s (edits as
//! [`Change`]s, selection changes, undo/redo) that the host applies in
//! order. Nothing here exists until a host builds a [`Vim`]: it holds no
//! heap memory until a register, a recorded command or an insert session
//! needs some, and the host keeps it out of the typing path while the mode
//! is off.
//!
//! Scope (the keys of the approved design only): Normal, Insert and
//! Visual (character and line) modes; `s S C`; motions `h j k l w b e 0 $
//! gg G f t F T` with counts; operators `d c y` with motions, text objects
//! (`iw aw`, quotes and brackets) and doubled (`dd cc yy`);
//! `x X p P i a I A o O`; `u` and Ctrl+R (as [`Action::Undo`] and
//! [`Action::Redo`]); `.` repeats the last change; Esc resets any pending
//! state. Positions are `char` indices at grapheme boundaries; vertical
//! columns count grapheme clusters. Lines end at
//! `\n`, and a `\r` before it belongs to the terminator, so CRLF documents
//! work with the same motions. A final terminator ends the last line, it
//! does not start another.
//!
//! Visual mode reports its selection as the anchor and the head cluster; the
//! head cluster is part of the selection (as in Vim). Insert mode is handled
//! here as well (characters, Enter, Backspace), so that `.` and counted
//! inserts can repeat what was typed; the host should route keys here
//! while the machine is in Insert, and bypass it during IME composition.
//!
//! Undo grouping: [`Action::Edit`] has `merge`. The first edit of a command
//! has `merge == false`; later edits of the same command or insert session
//! have `merge == true` and the host joins them into the step before
//! (`Document::merge_undo_since`), so each command and each insert session
//! is one undo step.
//!
//! Not in this slice: registers beyond the unnamed one, other text
//! objects, marks, block visual, `V`-mode `p`, repeating
//! Visual-mode changes with `.`.
//!
//! Macros (`q`, `@`, #1290) are keys: see [`macros`].
//!
//! A command that is not supported changes nothing (#1276): it is taken
//! with the keys that belong to it. One that Vim would follow with typed
//! text or further commands (a `c` that cannot be carried out, `R`, `gi`,
//! `q:`, a named register) leaves the machine deaf: every key is ignored
//! up to Esc ([`Vim::deaf`]).

use ropey::Rope;

use crate::words::is_word_char;
use crate::{Change, grapheme};

mod macros;
mod object;

pub use macros::{Notice, Play};

/// The modes the machine can be in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Insert,
    /// Character-wise Visual (`v`).
    Visual,
    /// Line-wise Visual (`V`).
    VisualLine,
}

/// What a key is, apart from its modifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    Char(char),
    Esc,
    Enter,
    Backspace,
    /// Any other key (arrows, Tab, function keys): never handled here.
    Other,
    /// Not a key: the host's answer to the search an operator asked for,
    /// the `char` index where the match starts, or [`NO_MATCH`].
    SearchTo(usize),
}

/// An abstract key event. Shift is already part of the char.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub code: KeyCode,
    pub ctrl: bool,
    pub alt: bool,
    /// Cmd (macOS) or the Windows/Super key.
    pub cmd: bool,
}

impl Key {
    pub fn new(code: KeyCode) -> Self {
        Self {
            code,
            ctrl: false,
            alt: false,
            cmd: false,
        }
    }
    pub fn ch(c: char) -> Self {
        Self::new(KeyCode::Char(c))
    }
    pub fn ctrl(c: char) -> Self {
        Self {
            ctrl: true,
            ..Self::ch(c)
        }
    }
    pub fn esc() -> Self {
        Self::new(KeyCode::Esc)
    }
}

/// What the host should do, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Apply this change to the document (`char` indices as of now).
    /// `merge`: join the undo step into the previous one.
    Edit { change: Change, merge: bool },
    /// Set the selection: caret at `head`; `anchor == head` is a plain
    /// caret. In Visual modes the head char is selected too.
    SetSelection { anchor: usize, head: usize },
    /// Undo one step (the host places the caret from the history).
    Undo,
    /// Redo one step.
    Redo,
}

/// What the layer asks of the host beyond editing (#960): the search
/// and command-line keys open a prompt or step through the matches of the
/// host's find. The layer never searches or runs commands itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// `/` (forward), `?` (backward) or `:` was pressed: ask for a line.
    Prompt(Prompt),
    /// `n` (or `N`, already turned around): the `count`th next match in
    /// the direction of the last search.
    Step { backward: bool, count: usize },
}

/// Which line the host asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    Search {
        backward: bool,
    },
    Command,
    /// A command line whose command must not run: the `:` of a command
    /// that is not supported (`d:`, Visual `:`). It takes the typing.
    Ignored,
}

/// The [`KeyCode::SearchTo`] of a search that found nothing.
pub const NO_MATCH: usize = usize::MAX;

/// The answer to one key.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Feed {
    /// A search or command-line request for the host.
    pub request: Option<Request>,
    /// False: the key is not for the Vim layer (modifier chords, other
    /// keys); the host handles it as usual. The state is untouched.
    pub handled: bool,
    pub actions: Vec<Action>,
    /// A count would have made one command produce more than
    /// [`MAX_PRODUCED`] bytes of text; that part was refused (no edit).
    /// The host can show a notice.
    pub too_large: bool,
    /// The command could not be carried out (a motion with nowhere to go, a
    /// character not found): a macro being played ends here.
    pub failed: bool,
    /// `@`: play this macro.
    pub play: Option<Play>,
    /// Something to tell the user about a macro.
    pub notice: Option<Notice>,
}

/// The most text one counted command (`p`, a counted insert) may produce.
pub const MAX_PRODUCED: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Delete,
    Change,
    Yank,
    /// An operator that is not supported (`>`, `gU`, `!`): it takes its
    /// motion like the others and changes nothing. The key that doubles it.
    Other(char),
}

impl Op {
    fn ch(self) -> char {
        match self {
            Op::Delete => 'd',
            Op::Change => 'c',
            Op::Yank => 'y',
            Op::Other(c) => c,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Excl,
    Incl,
    Line,
}

#[derive(Debug, Clone, Copy)]
struct Mv {
    to: usize,
    kind: Kind,
}

#[derive(Debug, Clone, Copy)]
struct Line {
    start: usize,
    /// End of the content (before the terminator).
    end: usize,
    /// Start of the next line; equals `end` when unterminated.
    next: usize,
}

struct Register {
    text: String,
    linewise: bool,
}

/// The key-state machine. Build one only when the mode is turned on.
#[derive(Debug, Default)]
pub struct Vim {
    mode: ModeCell,
    count: Option<usize>,
    op_count: Option<usize>,
    op: Option<Op>,
    g: bool,
    /// A key that takes the next one (`f`, `i`, `r`).
    arg: Option<char>,
    /// The command that left the keys ignored up to Esc: what is typed for
    /// it must not run.
    deaf: Option<&'static str>,
    /// A named register was typed: the command after it is taken, not run.
    register: bool,
    want_col: Option<usize>,
    expect_caret: Option<usize>,
    anchor: usize,
    reg: Option<RegisterCell>,
    rec: Vec<Key>,
    rec_count: Option<usize>,
    last: Vec<Key>,
    last_count: Option<usize>,
    dirty: bool,
    no_repeat: bool,
    replaying: bool,
    merge_next: bool,
    ins_text: String,
    ins_count: usize,
    /// The last search went backward (`?`), so `n` does too.
    search_back: bool,
    /// The operator waits for the host to answer a search (#1269).
    searching: bool,
    /// Recorded keys and the recording going on (#1290).
    macros: macros::Macros,
}

// `Debug`/`Default` helpers for the private fields.
#[derive(Debug, Clone, Copy)]
struct ModeCell(Mode);
impl Default for ModeCell {
    fn default() -> Self {
        ModeCell(Mode::Normal)
    }
}
struct RegisterCell(Register);
impl std::fmt::Debug for RegisterCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Register")
    }
}

struct Ctx<'a> {
    rope: Rope,
    caret: usize,
    nl: &'a str,
    actions: Vec<Action>,
    undone: bool,
    too_large: bool,
    request: Option<Request>,
    play: Option<Play>,
    notice: Option<Notice>,
}

// ---- text helpers -------------------------------------------------------

fn len(r: &Rope) -> usize {
    r.len_chars()
}

fn at(r: &Rope, i: usize) -> Option<char> {
    r.get_char(i)
}

fn next(r: &Rope, i: usize) -> usize {
    // Two adjacent ASCII chars have a boundary between them except CRLF.
    // This keeps ordinary long lines out of the Unicode segmenter.
    if let (Some(a), Some(b)) = (at(r, i), at(r, i + 1))
        && a.is_ascii()
        && b.is_ascii()
        && !(a == '\r' && b == '\n')
    {
        return i + 1;
    }
    grapheme::next_boundary(r, i)
}

fn prev(r: &Rope, i: usize) -> usize {
    if i > 0
        && at(r, i - 1).is_some_and(|c| c.is_ascii())
        && at(r, i).is_none_or(|c| c.is_ascii())
        // A non-ASCII prepend character can join the preceding ASCII char.
        && (i < 2 || at(r, i - 2).is_some_and(|c| c.is_ascii()))
        && !(i >= 2 && at(r, i - 1) == Some('\n') && at(r, i - 2) == Some('\r'))
    {
        return i - 1;
    }
    grapheme::prev_boundary(r, i)
}

fn step(r: &Rope, mut i: usize, count: usize, limit: usize, forward: bool) -> usize {
    let span = if forward { i..limit } else { limit..i };
    if count >= 64 && span.start < span.end && r.slice(span).chunks().all(str::is_ascii) {
        return if forward {
            i.saturating_add(count).min(limit)
        } else {
            i.saturating_sub(count).max(limit)
        };
    }
    for _ in 0..count {
        let j = if forward { next(r, i) } else { prev(r, i) };
        if j == i || (forward && j > limit) || (!forward && j < limit) {
            break;
        }
        i = j;
    }
    i
}

fn line_start(r: &Rope, p: usize) -> usize {
    let mut i = p.min(len(r));
    while i > 0 && at(r, i - 1) != Some('\n') {
        i -= 1;
    }
    i
}

fn bounds(r: &Rope, p: usize) -> Line {
    let n = len(r);
    let start = line_start(r, p);
    let mut i = start;
    while i < n && at(r, i) != Some('\n') {
        i += 1;
    }
    if i < n {
        let end = if i > start && at(r, i - 1) == Some('\r') {
            i - 1
        } else {
            i
        };
        Line {
            start,
            end,
            next: i + 1,
        }
    } else {
        Line {
            start,
            end: i,
            next: i,
        }
    }
}

/// The caret position that belongs to an in-buffer position in Normal
/// mode: on a char, not past the last one, and at the line start of an
/// empty line.
fn norm(r: &Rope, p: usize) -> usize {
    let mut p = p.min(len(r));
    if p == len(r) && p > 0 && at(r, p - 1) == Some('\n') {
        p -= 1;
    }
    let l = bounds(r, p);
    if l.end > l.start {
        let p = p.min(l.end - 1).max(l.start);
        if grapheme::is_boundary(r, p) {
            p
        } else {
            prev(r, p)
        }
    } else {
        l.start
    }
}

/// Start of the last grapheme in a non-empty range.
pub fn last_char(r: &Rope, _from: usize, to: usize) -> usize {
    prev(r, to)
}

/// The content of the line `p` is on, without its break.
pub fn line_content(r: &Rope, p: usize) -> std::ops::Range<usize> {
    let l = bounds(r, p);
    l.start..l.end
}

/// One past the grapheme at `i`, including both chars of a CRLF.
pub fn char_end(r: &Rope, i: usize) -> usize {
    next(r, i)
}

/// Where `u` and Ctrl+R leave the caret (#1047): at the start of what they
/// changed, not at its end as a plain undo does, so that `dwu.` acts on the
/// same word again. `edits` are the ones just made, in order, as
/// [`crate::Document::edits_since`] gives them; `None` if there were none.
pub fn caret_after_history(r: &Rope, edits: &[(std::ops::Range<usize>, usize)]) -> Option<usize> {
    // The part of the text now there that the edits touched.
    let mut hull: Option<(usize, usize)> = None;
    for (range, put) in edits {
        let end = range.start + put;
        hull = Some(match hull {
            None => (range.start, end),
            Some((lo, hi)) => {
                let hi = if hi >= range.end {
                    hi - (range.end - range.start) + put
                } else {
                    hi.min(range.start)
                };
                (lo.min(range.start), hi.max(end))
            }
        });
    }
    let (lo, hi) = hull?;
    let lo = lo.min(len(r));
    // Whole lines put after a line (a deleted last line, `o`) begin with
    // that line's break: the change starts on the line below it. At an
    // empty line only at the end of the text; elsewhere the break is most
    // likely the empty line's own (`de` there).
    let brk = match at(r, lo) {
        Some('\r') if at(r, lo + 1) == Some('\n') => 2,
        Some('\n') => 1,
        _ => 0,
    };
    let whole = match at(r, hi) {
        None => true,
        Some('\r' | '\n') => lo > line_start(r, lo),
        Some(_) => false,
    };
    let lo = if brk > 0 && hi >= lo + brk && whole {
        lo + brk
    } else {
        lo
    };
    if lo == len(r) && lo > 0 && at(r, lo - 1) == Some('\n') {
        // Lines taken from the end: the line that is last now.
        return Some(last_line(r).start);
    }
    Some(norm(r, lo))
}

fn first_nonblank(r: &Rope, l: Line) -> usize {
    let mut i = l.start;
    while i < l.end && matches!(at(r, i), Some(' ' | '\t')) {
        i = next(r, i);
    }
    if i >= l.end {
        // A blank line: the last char, as Normal mode keeps the caret on one.
        return if l.end > l.start {
            prev(r, l.end)
        } else {
            l.start
        };
    }
    i
}

fn last_line(r: &Rope) -> Line {
    let n = len(r);
    if n > 0 && at(r, n - 1) == Some('\n') {
        bounds(r, n - 1)
    } else {
        bounds(r, n)
    }
}

fn line_number(r: &Rope, n: usize) -> Line {
    let mut l = bounds(r, 0);
    for _ in 1..n {
        if l.next >= len(r) {
            break;
        }
        l = bounds(r, l.next);
    }
    l
}

fn cls(c: char) -> u8 {
    if c.is_whitespace() {
        0
    } else if is_word_char(c) {
        1
    } else {
        2
    }
}

fn empty_line_at(r: &Rope, i: usize) -> bool {
    line_start(r, i) == i
        && (at(r, i) == Some('\n') || (at(r, i) == Some('\r') && at(r, i + 1) == Some('\n')))
}

fn word_fwd(r: &Rope, p: usize) -> usize {
    let n = len(r);
    let mut i = p;
    if i >= n {
        return n;
    }
    let k = cls(r.char(i));
    if k != 0 {
        while i < n && cls(r.char(i)) == k {
            i = next(r, i);
        }
    }
    while i < n {
        let c = r.char(i);
        if c == '\n' || (c == '\r' && at(r, i + 1) == Some('\n')) {
            i = next(r, i);
            if i < n && empty_line_at(r, i) {
                break;
            }
        } else if cls(c) == 0 {
            i = next(r, i);
        } else {
            break;
        }
    }
    i
}

fn word_end(r: &Rope, p: usize) -> usize {
    let n = len(r);
    if n == 0 {
        return 0;
    }
    let mut i = next(r, p);
    while i < n && cls(r.char(i)) == 0 {
        i = next(r, i);
    }
    if i >= n {
        return prev(r, n);
    }
    let k = cls(r.char(i));
    while next(r, i) < n && cls(r.char(next(r, i))) == k {
        i = next(r, i);
    }
    i
}

fn word_back(r: &Rope, p: usize) -> usize {
    if p == 0 {
        return 0;
    }
    let mut i = prev(r, p);
    loop {
        let c = r.char(i);
        if cls(c) != 0 {
            break;
        }
        if empty_line_at(r, i) || i == 0 {
            return i;
        }
        i = prev(r, i);
    }
    let k = cls(r.char(i));
    while i > 0 && cls(r.char(prev(r, i))) == k {
        i = prev(r, i);
    }
    i
}

fn text_of(r: &Rope, from: usize, to: usize) -> String {
    r.slice(from..to).to_string()
}

fn mul(a: Option<usize>, b: Option<usize>) -> Option<usize> {
    match (a, b) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(1).saturating_mul(b.unwrap_or(1))),
    }
}

// ---- the machine --------------------------------------------------------

impl Vim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(&self) -> Mode {
        self.mode.0
    }

    /// Pending keys for the status bar, e.g. `2d` or `g`; empty when idle.
    pub fn pending(&self) -> String {
        let mut s = String::new();
        if let Some(n) = self.op_count {
            s.push_str(&n.to_string());
        }
        if let Some(op) = self.op {
            if matches!(op, Op::Other('u' | 'U' | '~' | 'q' | 'w' | '?' | '@')) {
                s.push('g');
            }
            s.push(op.ch());
        }
        if let Some(n) = self.count {
            s.push_str(&n.to_string());
        }
        if self.g {
            s.push('g');
        }
        if self.register {
            s.push('"');
        }
        s.extend(self.arg);
        if let Some(key) = self.deaf {
            s.push_str(key);
            s.push('\u{2026}');
        }
        s
    }

    /// Whether keys are being ignored until Esc.
    pub fn deaf(&self) -> bool {
        self.deaf.is_some()
    }

    /// Whether the next key belongs to the one before it (`g`, `f`, `i`,
    /// `"a`), so it is no command of its own.
    pub fn awaits_key(&self) -> bool {
        self.g || self.arg.is_some() || self.register
    }

    /// What came is no target for the command waiting for one. Returns
    /// whether it was a `c`, which now ignores the keys up to Esc; any
    /// other command is left for the host to end.
    pub fn refuse_change(&mut self) -> bool {
        let change = self.op == Some(Op::Change);
        if change {
            self.spoil_recording();
            self.refuse(self.op);
        }
        change
    }

    /// Drop pending count/operator/`g` (focus change, external caret move).
    /// A macro being recorded has their keys, but not that they were
    /// dropped: played, they would act on the keys after them.
    pub fn reset_pending(&mut self) {
        if !self.idle() {
            self.spoil_recording();
        }
        self.clear_pending();
    }

    fn clear_pending(&mut self) {
        self.count = None;
        self.op_count = None;
        self.op = None;
        self.g = false;
        self.arg = None;
        self.register = false;
        self.searching = false;
    }

    /// End a command that cannot be carried out. After `c` and `!` the user
    /// goes on to type text, which must not run as commands.
    fn refuse(&mut self, op: Option<Op>) {
        self.macros.failed = true;
        match op {
            Some(Op::Change) => self.go_deaf("c"),
            Some(Op::Other('!')) => self.go_deaf("!"),
            _ => self.clear_pending(),
        }
    }

    /// Ignore every key up to Esc, after the command `key`.
    fn go_deaf(&mut self, key: &'static str) {
        self.clear_pending();
        // A repeated command has no text to come.
        if !self.replaying {
            self.deaf = Some(key);
        }
    }

    /// [`Self::go_deaf`] from Visual mode too, which ends.
    fn leave_deaf(&mut self, ctx: &mut Ctx<'_>, key: &'static str) {
        if self.mode.0 != Mode::Normal {
            self.mode.0 = Mode::Normal;
            ctx.caret = norm(&ctx.rope, ctx.caret);
        }
        self.go_deaf(key);
    }

    /// While an operator waits for its search: which match it wants.
    pub fn search_count(&self) -> Option<usize> {
        let count = mul(self.op_count, self.count).unwrap_or(1);
        self.searching.then_some(count.min(1_000_000))
    }

    /// Drop an operator that waits for a search: the search was cancelled
    /// or found nothing. Nothing else is touched.
    pub fn cancel_search(&mut self) {
        if self.searching {
            self.abandon();
        }
    }

    /// Forget a command that will not be finished.
    fn abandon(&mut self) {
        self.clear_pending();
        self.rec.clear();
        self.dirty = false;
        self.no_repeat = false;
    }

    /// Back to Normal mode with nothing pending (not recorded as a change).
    pub fn reset(&mut self) {
        self.clear_pending();
        self.mode.0 = Mode::Normal;
        self.rec.clear();
        self.dirty = false;
        self.no_repeat = false;
        self.merge_next = false;
        self.ins_text.clear();
        self.deaf = None;
    }

    /// Whether a count repeats the text typed in this Insert session.
    pub fn insert_repeats(&self) -> bool {
        self.ins_count > 1
    }

    /// Whether this Insert session has typed text (that `.` repeats).
    pub fn insert_typed(&self) -> bool {
        !self.ins_text.is_empty()
    }

    /// The host edited the text itself during an Insert session (it replaced
    /// a selection, or typed at several carets): the session is no longer
    /// only what was typed here, so a count and `.` must not repeat it.
    pub fn insert_edited_elsewhere(&mut self) {
        self.ins_count = 1;
        self.ins_text.clear();
        self.no_repeat = true;
        // Nor may `.` run the command before this one instead.
        self.last.clear();
    }

    /// Take over a selection made without the machine (mouse, Shift and an
    /// arrow, Select All): Visual mode from `anchor`; the head is the caret
    /// of the next [`Self::feed`].
    pub fn select(&mut self, anchor: usize) {
        self.reset();
        self.mode.0 = Mode::Visual;
        self.anchor = anchor;
        self.expect_caret = None;
    }

    fn idle(&self) -> bool {
        self.mode.0 != Mode::Insert
            && self.op.is_none()
            && self.count.is_none()
            && self.op_count.is_none()
            && !self.g
            && self.arg.is_none()
            && !self.register
    }

    /// Feed one key. `rope` and `caret` are the document as it is now;
    /// `newline` is its line ending (`"\n"` or `"\r\n"`), used for new lines.
    pub fn feed(&mut self, key: Key, rope: &Rope, caret: usize, newline: &str) -> Feed {
        // Ctrl+R, and Ctrl+V so that block mode's keys do nothing.
        let normal_chord = key.ctrl
            && !key.alt
            && !key.cmd
            && matches!(key.code, KeyCode::Char('r' | 'v'))
            && self.mode.0 == Mode::Normal;
        if (key.ctrl && !normal_chord) || key.alt || key.cmd {
            return Feed::default();
        }
        if key.code == KeyCode::Other {
            return Feed::default();
        }
        // A key instead of the awaited answer: the search was left, and
        // its operator must not act on what comes next.
        if !matches!(key.code, KeyCode::SearchTo(_)) {
            self.cancel_search();
        }
        if matches!(key.code, KeyCode::Enter | KeyCode::Backspace) && self.mode.0 != Mode::Insert {
            return Feed::default();
        }
        let mut ctx = Ctx {
            rope: rope.clone(),
            caret: {
                let p = caret.min(len(rope));
                if self.mode.0 != Mode::Insert && !grapheme::is_boundary(rope, p) {
                    prev(rope, p)
                } else {
                    p
                }
            },
            nl: newline,
            actions: Vec::new(),
            undone: false,
            too_large: false,
            request: None,
            play: None,
            notice: None,
        };
        self.macros.failed = false;
        let recording = self.recording().is_some();
        if self.expect_caret != Some(ctx.caret) {
            self.want_col = None;
            // The caret moved without the machine: a pending operator was
            // meant for the old place and must not act on the new one.
            if self.mode.0 != Mode::Insert && !self.idle() && self.expect_caret.is_some() {
                self.clear_pending();
                self.rec.clear();
            }
        }
        let start = (ctx.caret, self.anchor, self.mode.0);
        self.handle(&mut ctx, key);
        self.finalize();
        if !ctx.undone {
            let visual = matches!(self.mode.0, Mode::Visual | Mode::VisualLine);
            let anchor = if visual { self.anchor } else { ctx.caret };
            let changed = !ctx.actions.is_empty()
                || start != (ctx.caret, self.anchor, self.mode.0)
                || ctx.caret != caret;
            if changed {
                ctx.actions.push(Action::SetSelection {
                    anchor,
                    head: ctx.caret,
                });
            }
        }
        self.expect_caret = Some(ctx.caret);
        if recording {
            self.macros.record(key, ctx.request.is_some());
        }
        Feed {
            handled: true,
            actions: ctx.actions,
            too_large: ctx.too_large,
            request: ctx.request,
            failed: self.macros.failed || ctx.too_large,
            play: ctx.play,
            notice: ctx.notice,
        }
    }

    fn finalize(&mut self) {
        let idle = self.idle();
        if idle && !self.replaying {
            if self.dirty && !self.no_repeat && self.mode.0 == Mode::Normal && !self.rec.is_empty()
            {
                self.last = std::mem::take(&mut self.rec);
                self.last_count = self.rec_count;
            }
            self.rec.clear();
        }
        if idle {
            self.dirty = false;
            self.no_repeat = false;
            self.merge_next = false;
        }
    }

    fn handle(&mut self, ctx: &mut Ctx<'_>, key: Key) {
        if self.deaf.is_some() {
            if key.code == KeyCode::Esc {
                self.deaf = None;
            }
            return;
        }
        let is_dot = self.mode.0 == Mode::Normal
            && self.op.is_none()
            && !self.awaits_key()
            && key.code == KeyCode::Char('.');
        if let KeyCode::SearchTo(to) = key.code {
            self.search_motion(ctx, to);
            return;
        }
        if !self.replaying && !is_dot {
            let digit_prefix = self.mode.0 != Mode::Insert
                && self.rec.is_empty()
                && matches!(key.code, KeyCode::Char('1'..='9'))
                || (self.mode.0 != Mode::Insert
                    && self.rec.is_empty()
                    && key.code == KeyCode::Char('0')
                    && self.count.is_some());
            if !digit_prefix {
                if self.rec.is_empty() {
                    self.rec_count = self.count;
                }
                self.rec.push(key);
            }
        }
        match self.mode.0 {
            Mode::Insert => self.insert_key(ctx, key),
            _ => match key.code {
                KeyCode::Esc => {
                    self.clear_pending();
                    if self.mode.0 != Mode::Normal {
                        self.mode.0 = Mode::Normal;
                        ctx.caret = norm(&ctx.rope, ctx.caret);
                    }
                }
                KeyCode::Char(c) => {
                    if key.ctrl && c == 'v' {
                        self.go_deaf("^V");
                    } else if key.ctrl {
                        // Only Ctrl+R in Normal mode gets here.
                        let n = self.count.take().unwrap_or(1).min(1000);
                        self.clear_pending();
                        for _ in 0..n {
                            ctx.actions.push(Action::Redo);
                        }
                        ctx.undone = true;
                    } else {
                        self.normal_key(ctx, c);
                    }
                }
                _ => {}
            },
        }
    }

    // ---- insert mode ----------------------------------------------------

    fn edit(&mut self, ctx: &mut Ctx<'_>, from: usize, to: usize, text: &str) {
        if from == to && text.is_empty() {
            return;
        }
        ctx.rope.remove(from..to);
        ctx.rope.insert(from, text);
        ctx.actions.push(Action::Edit {
            change: Change::replace(from..to, text),
            merge: self.merge_next,
        });
        self.merge_next = true;
        self.dirty = true;
    }

    fn start_insert(&mut self, ctx: &mut Ctx<'_>, at_pos: usize, repeat: usize) {
        ctx.caret = at_pos;
        self.mode.0 = Mode::Insert;
        self.ins_text.clear();
        self.ins_count = repeat;
        self.dirty = true;
    }

    fn insert_key(&mut self, ctx: &mut Ctx<'_>, key: Key) {
        match key.code {
            KeyCode::Char(c) => {
                let mut b = [0u8; 4];
                let s = c.encode_utf8(&mut b);
                self.edit(ctx, ctx.caret, ctx.caret, s);
                ctx.caret += 1;
                self.ins_text.push(c);
            }
            KeyCode::Enter => {
                let nl = ctx.nl.to_string();
                self.edit(ctx, ctx.caret, ctx.caret, &nl);
                ctx.caret += nl.chars().count();
                self.ins_text.push_str(&nl);
            }
            KeyCode::Backspace => {
                if ctx.caret > 0 {
                    let mut from = ctx.caret - 1;
                    if at(&ctx.rope, from) == Some('\n')
                        && from > 0
                        && at(&ctx.rope, from - 1) == Some('\r')
                    {
                        from -= 1;
                    }
                    self.edit(ctx, from, ctx.caret, "");
                    ctx.caret = from;
                    // The same chars from what a count and `.` repeat.
                    if self.ins_text.pop() == Some('\n') && self.ins_text.ends_with('\r') {
                        self.ins_text.pop();
                    }
                }
            }
            KeyCode::Esc => {
                if self.ins_count > 1
                    && self.ins_text.len().saturating_mul(self.ins_count - 1) > MAX_PRODUCED
                {
                    ctx.too_large = true;
                } else if self.ins_count > 1 && !self.ins_text.is_empty() {
                    let text = self.ins_text.repeat(self.ins_count - 1);
                    self.edit(ctx, ctx.caret, ctx.caret, &text);
                    ctx.caret += text.chars().count();
                }
                self.mode.0 = Mode::Normal;
                self.ins_text.clear();
                let ls = line_start(&ctx.rope, ctx.caret);
                if ctx.caret > ls {
                    ctx.caret = prev(&ctx.rope, ctx.caret);
                }
                ctx.caret = norm(&ctx.rope, ctx.caret);
            }
            _ => {}
        }
    }

    // ---- normal / visual ------------------------------------------------

    fn normal_key(&mut self, ctx: &mut Ctx<'_>, c: char) {
        if let Some(prefix) = self.arg.take() {
            self.arg_key(ctx, prefix, c);
            return;
        }
        if (c.is_ascii_digit() && c != '0') || (c == '0' && self.count.is_some()) {
            let d = c as usize - '0' as usize;
            self.count = Some(
                self.count
                    .unwrap_or(0)
                    .saturating_mul(10)
                    .saturating_add(d)
                    .min(100_000_000),
            );
            return;
        }
        let visual = self.mode.0 != Mode::Normal;
        if self.register {
            self.register_command(ctx, c);
            return;
        }
        if self.g {
            self.g = false;
            match c {
                'g' => self.motion_key(ctx, 'g'),
                '\'' | '`' | 'r' => self.arg = Some(c),
                'u' | 'U' | '~' | 'q' | 'w' | '?' | '@' if self.op.is_none() && !visual => {
                    self.start_op(Op::Other(c));
                }
                // Insert, Replace, Select and Ex modes by another name.
                'i' | 'I' | 'R' | 'h' | 'H' | 'Q' if self.op.is_none() => {
                    let key = match c {
                        'i' => "gi",
                        'I' => "gI",
                        'R' => "gR",
                        'h' => "gh",
                        'H' => "gH",
                        _ => "gQ",
                    };
                    self.leave_deaf(ctx, key);
                }
                _ => self.refuse(self.op),
            }
            return;
        }
        if let Some(op) = self.op {
            if c == op.ch() {
                self.line_op(ctx, op);
            } else if c == 'g' {
                self.g = true;
            } else if is_motion(c) {
                self.motion_key(ctx, c);
            } else if matches!(c, '/' | '?' | 'n' | 'N') {
                self.await_search(ctx, c);
            } else if c == ':' {
                self.ignored_line(ctx);
            } else if takes_key(c) || matches!(c, 'i' | 'a') {
                self.arg = Some(c);
            } else if matches!(c, 'v' | 'V') {
                // A forced motion type: what follows is still the motion.
                self.go_deaf(match op {
                    Op::Delete => "d",
                    Op::Change => "c",
                    Op::Yank => "y",
                    Op::Other(_) => "v",
                });
            } else {
                self.refuse(Some(op));
            }
            return;
        }
        if c == 'q' && self.recording().is_some() {
            self.clear_pending();
            ctx.notice = self.macros.stop();
            return;
        }
        if visual {
            self.visual_key(ctx, c);
            return;
        }
        match c {
            'd' => self.start_op(Op::Delete),
            'c' => self.start_op(Op::Change),
            'y' => self.start_op(Op::Yank),
            '>' | '<' | '=' | '!' => self.start_op(Op::Other(c)),
            'g' => self.g = true,
            c if takes_key(c) || c == 'q' => self.arg = Some(c),
            // `cl`, `cc` and `c$`.
            's' => {
                self.start_op(Op::Change);
                self.motion_key(ctx, 'l');
            }
            'S' => {
                self.start_op(Op::Change);
                self.line_op(ctx, Op::Change);
            }
            'C' => {
                self.start_op(Op::Change);
                self.motion_key(ctx, '$');
            }
            'R' => self.go_deaf("R"),
            'Q' => self.go_deaf("Q"),
            'x' => {
                let n = self.count.take().unwrap_or(1);
                let l = bounds(&ctx.rope, ctx.caret);
                let to = step(&ctx.rope, ctx.caret, n, l.end, true);
                self.macros.failed |= to == ctx.caret;
                self.want_col = None;
                self.do_op(
                    ctx,
                    Op::Delete,
                    Span {
                        from: ctx.caret,
                        to,
                        linewise: false,
                    },
                );
            }
            'X' => {
                let n = self.count.take().unwrap_or(1);
                let l = bounds(&ctx.rope, ctx.caret);
                let from = step(&ctx.rope, ctx.caret, n, l.start, false);
                self.macros.failed |= from == ctx.caret;
                self.want_col = None;
                self.do_op(
                    ctx,
                    Op::Delete,
                    Span {
                        from,
                        to: ctx.caret,
                        linewise: false,
                    },
                );
            }
            'p' | 'P' => self.paste(ctx, c == 'p'),
            'i' | 'a' | 'I' | 'A' | 'o' | 'O' => self.enter_insert(ctx, c),
            'v' => self.enter_visual(ctx, Mode::Visual),
            'V' => self.enter_visual(ctx, Mode::VisualLine),
            'u' => {
                let n = self.count.take().unwrap_or(1).min(1000);
                for _ in 0..n {
                    ctx.actions.push(Action::Undo);
                }
                ctx.undone = true;
            }
            '.' => self.dot(ctx),
            '/' | '?' | ':' => {
                self.clear_pending();
                self.no_repeat = true;
                let backward = c == '?';
                if c != ':' {
                    self.search_back = backward;
                }
                ctx.request = Some(Request::Prompt(if c == ':' {
                    Prompt::Command
                } else {
                    Prompt::Search { backward }
                }));
            }
            'n' | 'N' => {
                let count = self.count.take().unwrap_or(1).min(1_000_000);
                self.clear_pending();
                self.no_repeat = true;
                ctx.request = Some(Request::Step {
                    backward: self.search_back != (c == 'N'),
                    count,
                });
            }
            c if is_motion(c) => self.motion_key(ctx, c),
            _ => self.clear_pending(),
        }
    }

    fn start_op(&mut self, op: Op) {
        self.op = Some(op);
        self.op_count = self.count.take();
    }

    /// The command after `"` and a register's name. Only Vim's unnamed
    /// register exists, so it must not paste, cut or change.
    fn register_command(&mut self, ctx: &mut Ctx<'_>, c: char) {
        let visual = self.mode.0 != Mode::Normal;
        self.register = false;
        match c {
            'p' | 'P' | 'x' | 'X' | 'D' | 'Y' => self.clear_pending(),
            'd' | 'y' if visual => self.clear_pending(),
            // It takes its motion and does nothing.
            'd' | 'y' => self.start_op(Op::Other(c)),
            _ => self.leave_deaf(ctx, "\""),
        }
    }

    /// A command line that runs nothing.
    fn ignored_line(&mut self, ctx: &mut Ctx<'_>) {
        self.clear_pending();
        self.no_repeat = true;
        ctx.request = Some(Request::Prompt(Prompt::Ignored));
    }

    /// The key that belongs to `prefix`.
    fn arg_key(&mut self, ctx: &mut Ctx<'_>, prefix: char, c: char) {
        match prefix {
            'f' | 'F' | 't' | 'T' => {
                let count = mul(self.op_count.take(), self.count.take()).unwrap_or(1);
                let op = self.op.take();
                self.want_col = None;
                match object::find_char(&ctx.rope, ctx.caret, prefix, c, count) {
                    Some(mv) => self.apply_motion(ctx, op, mv),
                    None => self.refuse(op),
                }
            }
            'i' | 'a' => self.object_key(ctx, prefix == 'a', c),
            'q' if self.op.is_none() && c.is_ascii_alphanumeric() => {
                self.clear_pending();
                self.macros.start(c);
            }
            // Vim's command-line window, and the unnamed register.
            'q' if self.op.is_none() && matches!(c, '"' | ':' | '/' | '?') => {
                self.leave_deaf(ctx, "q");
            }
            '@' if self.op.is_none()
                && self.mode.0 == Mode::Normal
                && (c.is_ascii_alphanumeric() || c == '@') =>
            {
                let count = self.count.take().unwrap_or(1);
                self.clear_pending();
                match self.macros.play(c, count) {
                    Ok(play) => ctx.play = Some(play),
                    Err(notice) => {
                        self.macros.failed = true;
                        ctx.notice = Some(notice);
                    }
                }
            }
            // `""` is the unnamed register, the one there is.
            '"' if self.op.is_none() => self.register = c != '"',
            // `zf` is an operator.
            'z' if c == 'f' && self.op.is_none() && self.mode.0 == Mode::Normal => {
                self.start_op(Op::Other('z'));
            }
            // Not supported: the key is taken and nothing happens.
            _ => self.refuse(self.op),
        }
    }

    /// `iw`, `a(` and their like, after an operator or in Visual mode.
    fn object_key(&mut self, ctx: &mut Ctx<'_>, around: bool, c: char) {
        let count = mul(self.op_count.take(), self.count.take()).unwrap_or(1);
        let op = self.op.take();
        self.want_col = None;
        let Some(span) = object::text_object(&ctx.rope, ctx.caret, around, c, count) else {
            self.refuse(op);
            return;
        };
        if let Some(op) = op {
            self.do_op(ctx, op, span);
        } else if span.linewise {
            self.mode.0 = Mode::VisualLine;
            self.anchor = span.from;
            ctx.caret = span.to;
        } else if span.from < span.to {
            self.mode.0 = Mode::Visual;
            self.anchor = span.from;
            ctx.caret = prev(&ctx.rope, span.to);
        }
    }

    fn enter_visual(&mut self, ctx: &mut Ctx<'_>, m: Mode) {
        self.count = None;
        self.mode.0 = m;
        self.anchor = ctx.caret;
        self.no_repeat = true;
    }

    fn visual_key(&mut self, ctx: &mut Ctx<'_>, c: char) {
        match c {
            'v' | 'V' => {
                let m = if c == 'v' {
                    Mode::Visual
                } else {
                    Mode::VisualLine
                };
                if self.mode.0 == m {
                    self.mode.0 = Mode::Normal;
                    ctx.caret = norm(&ctx.rope, ctx.caret);
                } else {
                    self.mode.0 = m;
                }
                self.count = None;
            }
            'o' => {
                std::mem::swap(&mut self.anchor, &mut ctx.caret);
                self.count = None;
            }
            'd' | 'x' | 'c' | 's' | 'S' | 'C' | 'R' | 'y' => {
                if matches!(c, 'S' | 'C' | 'R') {
                    self.mode.0 = Mode::VisualLine;
                }
                let op = match c {
                    'd' | 'x' => Op::Delete,
                    'c' | 's' | 'S' | 'C' | 'R' => Op::Change,
                    _ => Op::Yank,
                };
                let span = self.visual_span(ctx);
                self.count = None;
                self.mode.0 = Mode::Normal;
                self.rec.clear();
                self.do_op(ctx, op, span);
                self.no_repeat = true;
            }
            'g' => self.g = true,
            '/' | '?' | 'n' | 'N' => self.await_search(ctx, c),
            ':' | '!' => self.ignored_line(ctx),
            // Block mode's insert and append.
            'I' => self.leave_deaf(ctx, "I"),
            'A' => self.leave_deaf(ctx, "A"),
            'Q' => self.leave_deaf(ctx, "Q"),
            'i' | 'a' | 'q' => self.arg = Some(c),
            c if takes_key(c) => self.arg = Some(c),
            c if is_motion(c) => self.motion_key(ctx, c),
            _ => self.clear_pending(),
        }
    }

    fn visual_span(&self, ctx: &Ctx<'_>) -> Span {
        let lo = self.anchor.min(ctx.caret);
        let hi = self.anchor.max(ctx.caret);
        if self.mode.0 == Mode::VisualLine {
            Span {
                from: lo,
                to: hi,
                linewise: true,
            }
        } else {
            Span {
                from: lo,
                to: char_end(&ctx.rope, hi),
                linewise: false,
            }
        }
    }

    fn enter_insert(&mut self, ctx: &mut Ctx<'_>, c: char) {
        let n = self.count.take().unwrap_or(1);
        self.want_col = None;
        let l = bounds(&ctx.rope, ctx.caret);
        match c {
            'i' => self.start_insert(ctx, ctx.caret, n),
            'a' => {
                // The host's caret may already be past the last char (End,
                // a click there): never step over the line break.
                self.start_insert(ctx, next(&ctx.rope, ctx.caret).min(l.end), n);
            }
            'I' => {
                let mut i = l.start;
                while i < l.end && matches!(at(&ctx.rope, i), Some(' ' | '\t')) {
                    i = next(&ctx.rope, i);
                }
                self.start_insert(ctx, i, n);
            }
            'A' => self.start_insert(ctx, l.end, n),
            'o' => {
                let nl = ctx.nl.to_string();
                self.edit(ctx, l.end, l.end, &nl);
                self.start_insert(ctx, l.end + nl.chars().count(), 1);
            }
            _ => {
                let nl = ctx.nl.to_string();
                self.edit(ctx, l.start, l.start, &nl);
                self.start_insert(ctx, l.start, 1);
            }
        }
    }

    fn dot(&mut self, ctx: &mut Ctx<'_>) {
        let given = self.count.take();
        if self.last.is_empty() {
            return;
        }
        if given.is_some() {
            self.last_count = given;
        }
        let keys = self.last.clone();
        let count = self.last_count;
        self.replaying = true;
        self.count = count;
        for k in keys {
            self.handle(ctx, k);
            // The command is over: at its last key, or because it failed
            // here. Typed text left over must not run as commands.
            if self.idle() {
                break;
            }
        }
        self.replaying = false;
        if !self.idle() || self.mode.0 != Mode::Normal {
            self.reset();
            ctx.caret = norm(&ctx.rope, ctx.caret);
        }
        self.dirty = false;
    }

    // ---- motions --------------------------------------------------------

    fn motion_key(&mut self, ctx: &mut Ctx<'_>, c: char) {
        let total = mul(self.op_count.take(), self.count.take());
        let op = self.op.take();
        let caret = ctx.caret;
        // `cw` on a word behaves like `ce`, without hopping to the next word.
        let mv = if op == Some(Op::Change)
            && c == 'w'
            && at(&ctx.rope, caret).is_some_and(|ch| cls(ch) != 0)
        {
            self.change_word(ctx, total.unwrap_or(1))
        } else {
            self.motion(ctx, c, total, op.is_some())
        };
        if !matches!(c, 'j' | 'k') {
            self.want_col = None;
        }
        match mv {
            Some(mv) => {
                self.apply_motion(ctx, op, mv);
                self.macros.failed |=
                    op.is_none() && ctx.caret == caret && matches!(c, 'h' | 'l' | 'w' | 'b' | 'e');
            }
            None => self.refuse(op),
        }
    }

    /// Move the caret by `mv`, or do `op` on what it covers.
    fn apply_motion(&mut self, ctx: &mut Ctx<'_>, op: Option<Op>, mv: Mv) {
        let caret = ctx.caret;
        match op {
            None => {
                ctx.caret = match mv.kind {
                    Kind::Line => mv.to,
                    _ => norm(&ctx.rope, mv.to),
                };
            }
            Some(op) => {
                let span = match mv.kind {
                    Kind::Line => Span {
                        from: caret.min(mv.to),
                        to: caret.max(mv.to),
                        linewise: true,
                    },
                    Kind::Excl => Span {
                        from: caret.min(mv.to),
                        to: caret.max(mv.to),
                        linewise: false,
                    },
                    Kind::Incl => Span {
                        // `e` on the empty last line answers with the break
                        // before it: nothing there to act on.
                        from: caret.min(mv.to.max(line_start(&ctx.rope, caret))),
                        // A caret past the last char is not on one.
                        to: if caret > mv.to {
                            caret
                        } else {
                            // With no word left, `e` answers with a line
                            // break, which stays.
                            char_end(&ctx.rope, mv.to)
                                .min(bounds(&ctx.rope, mv.to).end)
                                .max(caret)
                        },
                        linewise: false,
                    },
                };
                self.do_op(ctx, op, span);
            }
        }
    }

    fn change_word(&mut self, ctx: &Ctx<'_>, count: usize) -> Option<Mv> {
        let r = &ctx.rope;
        let n = len(r);
        let mut i = ctx.caret;
        let k = cls(r.char(i));
        while next(r, i) < n && cls(r.char(next(r, i))) == k {
            i = next(r, i);
        }
        for _ in 1..count {
            let j = word_end(r, i);
            if j == i {
                break;
            }
            i = j;
        }
        Some(Mv {
            to: i,
            kind: Kind::Incl,
        })
    }

    fn motion(&mut self, ctx: &Ctx<'_>, c: char, total: Option<usize>, for_op: bool) -> Option<Mv> {
        let r = &ctx.rope;
        let n = len(r);
        let caret = ctx.caret;
        let count = total.unwrap_or(1);
        let l = bounds(r, caret);
        match c {
            'h' => Some(Mv {
                to: step(r, caret, count, l.start, false),
                kind: Kind::Excl,
            }),
            'l' => {
                let limit = if for_op {
                    l.end
                } else {
                    if l.end > l.start {
                        prev(r, l.end)
                    } else {
                        l.start
                    }
                };
                Some(Mv {
                    to: step(r, caret.min(limit), count, limit, true),
                    kind: Kind::Excl,
                })
            }
            '0' => Some(Mv {
                to: l.start,
                kind: Kind::Excl,
            }),
            '$' => {
                let mut t = l;
                for _ in 1..count {
                    if t.next >= n {
                        break;
                    }
                    t = bounds(r, t.next);
                }
                if t.end > t.start {
                    Some(Mv {
                        to: prev(r, t.end),
                        kind: Kind::Incl,
                    })
                } else {
                    Some(Mv {
                        to: t.start,
                        kind: Kind::Excl,
                    })
                }
            }
            'j' | 'k' => {
                let col = self.want_col.unwrap_or_else(|| {
                    if r.slice(l.start..caret).chunks().all(str::is_ascii) {
                        return caret - l.start;
                    }
                    let mut i = l.start;
                    let mut col = 0;
                    while i < caret {
                        i = next(r, i);
                        col += 1;
                    }
                    col
                });
                let mut t = l;
                let mut moved = 0;
                for _ in 0..count {
                    if c == 'j' {
                        if t.next >= n {
                            break;
                        }
                        t = bounds(r, t.next);
                    } else {
                        if t.start == 0 {
                            break;
                        }
                        t = bounds(r, t.start - 1);
                    }
                    moved += 1;
                }
                if moved == 0 {
                    return None;
                }
                self.want_col = Some(col);
                let to = step(r, t.start, col, prev(r, t.end).max(t.start), true);
                Some(Mv {
                    to,
                    kind: Kind::Line,
                })
            }
            'g' | 'G' => {
                let t = if c == 'G' {
                    match total {
                        Some(k) => line_number(r, k),
                        None => last_line(r),
                    }
                } else {
                    line_number(r, total.unwrap_or(1))
                };
                Some(Mv {
                    to: first_nonblank(r, t),
                    kind: Kind::Line,
                })
            }
            'w' => {
                let mut i = caret;
                let mut last = caret;
                for _ in 0..count {
                    let j = word_fwd(r, i);
                    if j == i {
                        break;
                    }
                    last = i;
                    i = j;
                }
                if for_op {
                    // An operator stops at the end of the line the last
                    // word is on instead of eating the line break and the
                    // indent of the next line.
                    let end = bounds(r, last).end;
                    if i > end && line_start(r, i) > line_start(r, last) {
                        i = end.max(last);
                    }
                }
                Some(Mv {
                    to: i,
                    kind: Kind::Excl,
                })
            }
            'e' => {
                let mut i = caret;
                for _ in 0..count {
                    let j = word_end(r, i);
                    if j == i {
                        break;
                    }
                    i = j;
                }
                Some(Mv {
                    to: i,
                    kind: Kind::Incl,
                })
            }
            'b' => {
                let mut i = caret;
                for _ in 0..count {
                    let j = word_back(r, i);
                    if j == i {
                        break;
                    }
                    i = j;
                }
                Some(Mv {
                    to: i,
                    kind: Kind::Excl,
                })
            }
            _ => None,
        }
    }

    // ---- a search as the motion (#1269) ---------------------------------

    /// `/`, `?`, `n` or `N` after an operator: the host searches, the
    /// operator and its count wait for [`KeyCode::SearchTo`].
    fn await_search(&mut self, ctx: &mut Ctx<'_>, c: char) {
        self.searching = true;
        ctx.request = Some(match c {
            '/' | '?' => {
                self.search_back = c == '?';
                Request::Prompt(Prompt::Search {
                    backward: self.search_back,
                })
            }
            _ => Request::Step {
                backward: self.search_back != (c == 'N'),
                count: self.search_count().unwrap_or(1),
            },
        });
    }

    /// The pending operator up to the match at `to`, an exclusive motion
    /// either way round; in Visual mode the selection goes to the match.
    /// Nothing if nothing waits for one.
    fn search_motion(&mut self, ctx: &mut Ctx<'_>, to: usize) {
        if !self.searching {
            return;
        }
        let op = self.op;
        if to == NO_MATCH {
            self.refuse(op);
            return;
        }
        self.clear_pending();
        self.want_col = None;
        let Some(op) = op else {
            if self.mode.0 != Mode::Normal {
                ctx.caret = norm(&ctx.rope, to);
            }
            return;
        };
        // `.` does not search again; nor may it run an older change.
        self.no_repeat = true;
        if matches!(op, Op::Delete | Op::Change) {
            self.last.clear();
        }
        let r = &ctx.rope;
        let mut to = to.min(len(r));
        // A match can begin inside a CRLF or a character's marks.
        if !grapheme::is_boundary(r, to) {
            to = prev(r, to);
        }
        let (from, mut to) = (ctx.caret.min(to), ctx.caret.max(to));
        let mut linewise = false;
        // Vim's rule for an exclusive motion that ends at a line's start
        // (its `:help exclusive`):
        // the line break before it stays. Whole lines when the start is in
        // its line's indent.
        if from < to && line_start(r, to) == to {
            let before = bounds(r, to - 1);
            linewise = (line_start(r, from)..from).all(|i| matches!(at(r, i), Some(' ' | '\t')));
            to = if linewise { before.start } else { before.end };
        }
        self.do_op(ctx, op, Span { from, to, linewise });
    }

    // ---- operators ------------------------------------------------------

    /// `dd`, `cc`, `yy`: the current line and `count - 1` more.
    fn line_op(&mut self, ctx: &mut Ctx<'_>, op: Op) {
        let total = mul(self.op_count.take(), self.count.take()).unwrap_or(1);
        self.op = None;
        self.want_col = None;
        let r = &ctx.rope;
        let mut t = bounds(r, ctx.caret);
        for _ in 1..total {
            if t.next >= len(r) {
                break;
            }
            t = bounds(r, t.next);
        }
        let span = Span {
            from: ctx.caret,
            to: t.start,
            linewise: true,
        };
        self.do_op(ctx, op, span);
    }

    fn do_op(&mut self, ctx: &mut Ctx<'_>, op: Op, span: Span) {
        if let Op::Other(c) = op {
            // The filter command that would follow must not run either.
            if c == '!' {
                self.ignored_line(ctx);
            }
            return;
        }
        let r = ctx.rope.clone();
        if span.linewise {
            let first = bounds(&r, span.from.min(span.to));
            let last = bounds(&r, span.from.max(span.to));
            let (a, b) = (first.start, last.next);
            let mut text = text_of(&r, a, b);
            if !text.ends_with('\n') {
                text.push_str(ctx.nl);
            }
            self.reg = Some(RegisterCell(Register {
                text,
                linewise: true,
            }));
            match op {
                Op::Other(_) => {}
                Op::Yank => {
                    let here = bounds(&r, ctx.caret);
                    if first.start < here.start {
                        let mut col = 0;
                        let mut i = here.start;
                        while i < ctx.caret {
                            i = next(&r, i);
                            col += 1;
                        }
                        ctx.caret = step(
                            &r,
                            first.start,
                            col,
                            prev(&r, first.end).max(first.start),
                            true,
                        );
                    }
                }
                Op::Change => {
                    self.edit(ctx, a, last.end, "");
                    self.start_insert(ctx, a, 1);
                }
                Op::Delete => {
                    let mut from = a;
                    if b == len(&r) && last.next == last.end && from > 0 {
                        // The last line has no terminator: take the one
                        // before it along, so no empty line is left.
                        from -= 1;
                        if from > 0 && at(&r, from - 1) == Some('\r') {
                            from -= 1;
                        }
                    }
                    self.edit(ctx, from, b, "");
                    let p = from.min(len(&ctx.rope));
                    let p = if p == len(&ctx.rope) && p > 0 && at(&ctx.rope, p - 1) == Some('\n') {
                        p - 1
                    } else {
                        p
                    };
                    let l = bounds(&ctx.rope, p);
                    ctx.caret = first_nonblank(&ctx.rope, l);
                }
            }
            return;
        }
        let (from, to) = (span.from, span.to);
        // Nothing taken (`dw` on an empty line) keeps what was taken before.
        if from < to {
            self.reg = Some(RegisterCell(Register {
                text: text_of(&r, from, to),
                linewise: false,
            }));
        }
        match op {
            Op::Other(_) => {}
            Op::Yank => ctx.caret = norm(&ctx.rope, from),
            Op::Delete => {
                self.edit(ctx, from, to, "");
                ctx.caret = norm(&ctx.rope, from);
            }
            Op::Change => {
                self.edit(ctx, from, to, "");
                self.start_insert(ctx, from, 1);
            }
        }
    }

    fn paste(&mut self, ctx: &mut Ctx<'_>, after: bool) {
        let n = self.count.take().unwrap_or(1);
        self.want_col = None;
        let Some(RegisterCell(reg)) = &self.reg else {
            self.macros.failed = true;
            return;
        };
        if reg.text.len().saturating_mul(n) > MAX_PRODUCED {
            ctx.too_large = true;
            return;
        }
        let (text, linewise) = (reg.text.clone(), reg.linewise);
        let l = bounds(&ctx.rope, ctx.caret);
        if linewise {
            let (pos, body) = if after {
                if l.next > l.end {
                    (l.next, text.repeat(n))
                } else {
                    // Last line without terminator: break the line first.
                    let t = text
                        .strip_suffix("\r\n")
                        .or_else(|| text.strip_suffix('\n'))
                        .unwrap_or(&text);
                    let mut b = String::new();
                    for i in 0..n {
                        b.push_str(ctx.nl);
                        b.push_str(t);
                        let _ = i;
                    }
                    (l.end, b)
                }
            } else {
                (l.start, text.repeat(n))
            };
            self.edit(ctx, pos, pos, &body);
            let first = if after && l.next == l.end {
                pos + ctx.nl.chars().count()
            } else {
                pos
            };
            ctx.caret = first_nonblank(&ctx.rope, bounds(&ctx.rope, first));
        } else {
            let pos = if after {
                // The caret may already be past the last char.
                next(&ctx.rope, ctx.caret).min(l.end)
            } else {
                ctx.caret
            };
            let body = text.repeat(n);
            let chars = body.chars().count();
            self.edit(ctx, pos, pos, &body);
            ctx.caret = if body.contains('\n') {
                pos
            } else {
                (pos + chars).saturating_sub(1)
            };
            ctx.caret = norm(&ctx.rope, ctx.caret);
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Span {
    from: usize,
    to: usize,
    linewise: bool,
}

/// Keys whose next key is a name or a target, not a command.
fn takes_key(c: char) -> bool {
    matches!(
        c,
        'f' | 'F' | 't' | 'T' | 'r' | 'm' | '\'' | '`' | '"' | '@' | 'z' | 'Z' | '[' | ']'
    )
}

fn is_motion(c: char) -> bool {
    matches!(c, 'h' | 'j' | 'k' | 'l' | 'w' | 'b' | 'e' | '0' | '$' | 'G')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Transaction};

    const MARK: char = '\u{2038}';

    struct H {
        doc: Document,
        caret: usize,
        vim: Vim,
        nl: &'static str,
        mark: usize,
    }

    impl H {
        fn new(spec: &str, nl: &'static str) -> Self {
            let caret = spec.chars().position(|c| c == MARK).unwrap_or(0);
            let text: String = spec.chars().filter(|&c| c != MARK).collect();
            Self {
                doc: Document::from_saved_text(&text),
                caret,
                vim: Vim::new(),
                nl,
                mark: 0,
            }
        }

        fn keys(&mut self, keys: &str) {
            let mut it = keys.chars().peekable();
            while let Some(c) = it.next() {
                let key = if c == '<' {
                    let mut name = String::new();
                    for d in it.by_ref() {
                        if d == '>' {
                            break;
                        }
                        name.push(d);
                    }
                    match name.as_str() {
                        "Esc" => Key::esc(),
                        "CR" => Key::new(KeyCode::Enter),
                        "BS" => Key::new(KeyCode::Backspace),
                        "C-r" => Key::ctrl('r'),
                        "C-v" => Key::ctrl('v'),
                        "lt" => Key::ch('<'),
                        other => panic!("key {other}"),
                    }
                } else {
                    Key::ch(c)
                };
                self.press(key);
            }
        }

        /// The answer to the last of `keys`.
        fn press_all(&mut self, keys: &str) -> Feed {
            keys.chars()
                .map(|c| self.press(Key::ch(c)))
                .last()
                .expect("keys")
        }

        fn press(&mut self, key: Key) -> Feed {
            let f = self.vim.feed(key, self.doc.rope(), self.caret, self.nl);
            for a in &f.actions {
                match a {
                    Action::Edit { change, merge } => {
                        if !merge {
                            self.mark = self.doc.undo_mark();
                        }
                        self.doc
                            .apply(&Transaction::single(change.clone()))
                            .expect("edit applies");
                        self.doc.merge_undo_since(self.mark);
                    }
                    Action::SetSelection { head, .. } => self.caret = *head,
                    Action::Undo | Action::Redo => {
                        let before = self.doc.revision();
                        if *a == Action::Undo {
                            self.doc.undo();
                        } else {
                            self.doc.redo();
                        }
                        let edits = self.doc.edits_since(before).unwrap();
                        if let Some(c) = caret_after_history(self.doc.rope(), &edits) {
                            self.caret = c;
                        }
                    }
                }
            }
            f
        }

        fn show(&self) -> String {
            let mut s = self.doc.text();
            let byte = s.char_indices().nth(self.caret).map_or(s.len(), |(b, _)| b);
            s.insert(byte, MARK);
            s
        }
    }

    fn run(spec: &str, keys: &str) -> String {
        let mut h = H::new(spec, "\n");
        h.keys(keys);
        h.show()
    }

    fn run_crlf(spec: &str, keys: &str) -> String {
        let mut h = H::new(spec, "\r\n");
        h.keys(keys);
        h.show()
    }

    #[test]
    fn table_lf() {
        let m = MARK;
        let cases: &[(&str, &str, &str)] = &[
            // motions and counts
            ("‸abc def", "l", "a‸bc def"),
            ("‸abc def", "3l", "abc‸ def"),
            ("‸abc def", "99l", "abc de‸f"),
            ("abc‸ def", "2h", "a‸bc def"),
            ("‸abc def ghi", "w", "abc ‸def ghi"),
            ("‸abc def ghi", "2w", "abc def ‸ghi"),
            ("‸abc def", "e", "ab‸c def"),
            ("ab‸c def", "e", "abc de‸f"),
            ("abc d‸ef", "b", "abc ‸def"),
            ("abc ‸def", "b", "‸abc def"),
            ("foo.bar‸ baz", "b", "foo.‸bar baz"),
            ("a‸bc", "0", "‸abc"),
            ("‸abc\ndef", "$", "ab‸c\ndef"),
            ("‸abc\ndef\nghi", "2$", "abc\nde‸f\nghi"),
            ("a‸bc\ndef\nghi", "j", "abc\nd‸ef\nghi"),
            ("abc\nd‸ef\nghi", "k", "a‸bc\ndef\nghi"),
            ("ab‸cd\nx\nabcd", "jj", "abcd\nx\nab‸cd"),
            ("ab‸cd\nx\nabcd", "j", "abcd\n‸x\nabcd"),
            ("‸a\nb\nc", "G", "a\nb\n‸c"),
            ("‸a\nb\nc\n", "G", "a\nb\n‸c\n"),
            ("a\nb\n‸c", "gg", "‸a\nb\nc"),
            ("‸a\nb\nc", "2G", "a\n‸b\nc"),
            ("‸a\nb\nc", "3gg", "a\nb\n‸c"),
            ("a\n  b\n‸c", "gg", "‸a\n  b\nc"),
            ("‸a\n  b\nc", "2G", "a\n  ‸b\nc"),
            // empty lines are words
            ("‸a\n\nb", "w", "a\n‸\nb"),
            ("a\n‸\nb", "w", "a\n\n‸b"),
            ("a\n\n‸b", "b", "a\n‸\nb"),
            // operators
            ("‸abc def", "dw", "‸def"),
            ("‸abc def ghi", "2dw", "‸ghi"),
            ("‸abc def ghi", "d2w", "‸ghi"),
            ("‸abc def", "de", "‸ def"),
            ("abc ‸def", "db", "‸def"),
            ("a‸bc def", "d$", "‸a"),
            ("ab‸c", "d0", "‸c"),
            ("a‸bcd", "dl", "a‸cd"),
            ("ab‸c", "dl", "a‸b"),
            ("abc ‸def\nxyz", "dw", "abc‸ \nxyz"),
            ("‸ab\ncd\nef", "dd", "‸cd\nef"),
            ("ab\n‸cd\nef", "dd", "ab\n‸ef"),
            ("ab\ncd\n‸ef", "dd", "ab\n‸cd"),
            ("ab\ncd\n‸ef\n", "dd", "ab\n‸cd\n"),
            ("‸ab\ncd\nef", "2dd", "‸ef"),
            ("‸ab\ncd\nef", "dj", "‸ef"),
            ("ab\n‸cd\nef", "dk", "‸ef"),
            ("‸ab\ncd\nef", "dG", "‸"),
            ("ab\ncd\n‸ef", "dgg", "‸"),
            ("‸ab", "dd", "‸"),
            ("a‸b", "x", "‸a"),
            ("‸abc", "2x", "‸c"),
            ("‸abc", "9x", "‸"),
            ("‸abc def", "cwxy<Esc>", "x‸y def"),
            ("a‸bc def", "cwX<Esc>", "a‸X def"),
            ("‸abc def", "ccz<Esc>", "‸z"),
            ("ab\n‸cd\nef", "ccz<Esc>", "ab\n‸z\nef"),
            ("‸abc", "c$Q<Esc>", "‸Q"),
            // yank and paste
            ("‸abc def", "ywwP", "abc abc‸ def"),
            ("‸abc def", "yw$p", "abc defabc‸ "),
            ("‸ab\ncd", "yyp", "ab\n‸ab\ncd"),
            ("‸ab\ncd", "yyP", "‸ab\nab\ncd"),
            ("ab\n‸cd", "yyp", "ab\ncd\n‸cd"),
            ("‸ab\ncd", "yy2p", "ab\n‸ab\nab\ncd"),
            ("‸ab\ncd", "ddp", "cd\n‸ab"),
            ("‸abc", "xp", "b‸ac"),
            ("‸abc", "xP", "‸abc"),
            ("ab\n‸cd", "kyyjp", "ab\ncd\n‸ab"),
            ("ab\n‸cd", "ykp", "ab\n‸ab\ncd\ncd"),
            ("‸abc", "p", "‸abc"),
            // insert family
            ("a‸bc", "iX<Esc>", "a‸Xbc"),
            ("a‸bc", "aX<Esc>", "ab‸Xc"),
            ("  a‸bc", "IX<Esc>", "  ‸Xabc"),
            ("a‸bc", "AX<Esc>", "abc‸X"),
            ("a‸b\ncd", "oX<Esc>", "ab\n‸X\ncd"),
            ("a‸b\ncd", "OX<Esc>", "‸X\nab\ncd"),
            ("ab\nc‸d", "oX<Esc>", "ab\ncd\n‸X"),
            ("a‸b", "ix<CR>y<Esc>", "ax\n‸yb"),
            ("a‸b", "ixy<BS><BS><Esc>", "‸ab"),
            ("a‸b", "3iX<Esc>", "aXX‸Xb"),
            ("‸", "ihi<Esc>", "h‸i"),
            // multi-byte
            ("‸äö日本 x", "w", "äö日本 ‸x"),
            ("‸äö日本 x", "e", "äö日‸本 x"),
            ("‸äö日本", "2x", "‸日本"),
            ("‸日本語\nabc", "jl", "日本語\na‸bc"),
            ("日本‸語\nabcd", "j", "日本語\nab‸cd"),
            ("‸😀a", "x", "‸a"),
            ("‸😀a", "ylp", "😀‸😀a"),
            // undo, redo
            ("‸abc", "xu", "‸abc"),
            ("‸abc", "xxuu<C-r>", "‸bc"),
            ("‸abc", "iXY<Esc>u", "‸abc"),
            ("‸abc", "ddu", "‸abc"),
            // dot
            ("‸a b c d", "dw.", "‸c d"),
            ("‸a b c d e", "dw2.", "‸d e"),
            ("‸a b c d e f", "2dw.", "‸e f"),
            ("‸abcdef", "x...", "‸ef"),
            ("a‸b", "iX<Esc>.", "a‸XXb"),
            ("‸a\nb\nc\nd", "dd.", "‸c\nd"),
            ("‸ab\nc", "AX<Esc>j.", "abX\nc‸X"),
            ("‸a b", "cwZ<Esc>w.", "Z ‸Z"),
            ("‸a\nb", "oX<Esc>.", "a\nX\n‸X\nb"),
            ("‸ab", "3iX<Esc>.", "XXXX‸XXab"),
            ("‸ab", ".", "‸ab"),
            ("‸abc", "xyl.", "‸c"),
            // pending state and reset
            ("‸abc", "d<Esc>x", "‸bc"),
            ("‸abc", "2<Esc>x", "‸bc"),
            ("‸abc", "dQx", "‸bc"),
            ("‸abc", "gzx", "‸bc"),
            ("‸abc", "d2<Esc>l", "a‸bc"),
            ("‸abc", "zzz", "‸abc"),
            // edges
            ("‸", "x", "‸"),
            ("‸", "dd", "‸"),
            ("‸", "w", "‸"),
            ("‸", "e", "‸"),
            ("‸", "b", "‸"),
            ("‸", "$", "‸"),
            ("‸", "j", "‸"),
            ("‸", "G", "‸"),
            ("‸", "dw", "‸"),
            ("‸", "yyp", "\n‸"),
            ("‸\n", "x", "‸\n"),
            ("‸a", "dd", "‸"),
            ("a‸b", "k", "a‸b"),
        ];
        let mut bad = Vec::new();
        for (spec, keys, want) in cases {
            let got = run(spec, keys);
            if got != *want {
                bad.push(format!("{spec:?} + {keys:?}: got {got:?}, want {want:?}"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
        assert_eq!(m, MARK);
    }

    #[test]
    fn table_crlf() {
        let cases: &[(&str, &str, &str)] = &[
            ("‸e\u{301}\r\n🇫🇮z", "x", "‸\r\n🇫🇮z"),
            ("‸e\u{301}\r\n🇫🇮z", "vd", "‸\r\n🇫🇮z"),
            ("‸e\u{301}\r\n🇫🇮z", "j", "e\u{301}\r\n‸🇫🇮z"),
            ("‸ab\r\ncd\r\n", "$", "a‸b\r\ncd\r\n"),
            ("‸ab\r\ncd\r\n", "j", "ab\r\n‸cd\r\n"),
            ("a‸b\r\ncd\r\nef", "jj", "ab\r\ncd\r\ne‸f"),
            ("‸ab\r\ncd\r\n", "G", "ab\r\n‸cd\r\n"),
            ("‸ab\r\ncd\r\n", "dd", "‸cd\r\n"),
            ("ab\r\n‸cd", "dd", "‸ab"),
            ("ab\r\n‸cd\r\n", "dd", "‸ab\r\n"),
            ("‸ab\r\ncd", "yyp", "ab\r\n‸ab\r\ncd"),
            ("ab\r\n‸cd", "yyp", "ab\r\ncd\r\n‸cd"),
            ("‸ab\r\ncd", "oX<Esc>", "ab\r\n‸X\r\ncd"),
            ("‸ab\r\ncd", "OX<Esc>", "‸X\r\nab\r\ncd"),
            ("ab‸\r\ncd", "ix<CR>y<Esc>", "abx\r\n‸y\r\ncd"),
            ("‸ab\r\n\r\ncd", "w", "ab\r\n‸\r\ncd"),
            ("ab ‸cd\r\nef", "dw", "ab‸ \r\nef"),
            ("‸ab\r\ncd", "A!<Esc>", "ab‸!\r\ncd"),
            ("ab\r\n‸cd", "i<BS><Esc>", "a‸bcd"),
            ("‸ab\r\ncd", "ccx<Esc>", "‸x\r\ncd"),
            ("‸ab\r\ncd\r\n", "dj", "‸"),
        ];
        for (spec, keys, want) in cases {
            assert_eq!(run_crlf(spec, keys), *want, "{spec:?} + {keys:?}");
        }
    }

    #[test]
    fn visual_modes() {
        let cases: &[(&str, &str, &str)] = &[
            ("‸abc def", "vld", "‸c def"),
            ("‸abc def", "vex", "‸ def"),
            ("‸abc def", "vey$p", "abc defab‸c"),
            ("a‸bc", "vd", "a‸c"),
            ("‸abc def", "vwd", "‸ef"),
            ("‸abc\ndef\nghi", "Vjd", "‸ghi"),
            ("ab\n‸cd\nef", "Vd", "ab\n‸ef"),
            ("ab\n‸cd\nef", "Vjd", "‸ab"),
            ("‸ab\ncd", "Vcx<Esc>", "‸x\ncd"),
            ("‸abc def", "vl<Esc>x", "a‸c def"),
            ("a‸bcd", "vlohd", "‸d"),
            ("‸abc", "vlcZ<Esc>", "‸Zc"),
            ("‸ab\ncd", "Vyjp", "ab\ncd\n‸ab"),
            ("‸abc", "vvx", "‸bc"),
            ("‸abc", "vVd", ""),
        ];
        for (spec, keys, want) in cases {
            if want.is_empty() {
                // Line-wise over the only line leaves an empty buffer.
                let mut h = H::new(spec, "\n");
                h.keys(keys);
                assert_eq!(h.doc.text(), "", "{spec:?} + {keys:?}");
                continue;
            }
            assert_eq!(run(spec, keys), *want, "{spec:?} + {keys:?}");
        }
    }

    #[test]
    fn visual_reports_selection() {
        let mut h = H::new("‸abcd", "\n");
        let f = h.press(Key::ch('v'));
        assert_eq!(h.vim.mode(), Mode::Visual);
        assert!(f.handled);
        let f = h.press(Key::ch('l'));
        assert_eq!(
            f.actions.last(),
            Some(&Action::SetSelection { anchor: 0, head: 1 })
        );
        h.press(Key::esc());
        assert_eq!(h.vim.mode(), Mode::Normal);
    }

    #[test]
    fn grapheme_motions_and_deletes() {
        // These sequences are authored here from UAX #29 examples of cluster
        // classes: combining mark, regional indicators and ZWJ emoji.
        let cases = [
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "l", "e\u{301}‸🇫🇮👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "3l", "e\u{301}🇫🇮👨‍👩‍👧‸z"),
            ("e\u{301}🇫🇮👨‍👩‍👧‸z", "h", "e\u{301}🇫🇮‸👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "x", "‸🇫🇮👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "2x", "‸👨‍👩‍👧z"),
            ("e\u{301}‸🇫🇮👨‍👩‍👧z", "X", "‸🇫🇮👨‍👩‍👧z"),
            ("e\u{301}🇫🇮‸👨‍👩‍👧z", "2X", "‸👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "X", "‸e\u{301}🇫🇮👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "dl", "‸🇫🇮👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧z", "de", "‸z"),
            ("‸e\u{301}x 🇫🇮 👨‍👩‍👧z", "e", "e\u{301}‸x 🇫🇮 👨‍👩‍👧z"),
            ("‸e\u{301}x 🇫🇮 👨‍👩‍👧z", "w", "e\u{301}x ‸🇫🇮 👨‍👩‍👧z"),
            ("e\u{301}x 🇫🇮 ‸👨‍👩‍👧z", "b", "e\u{301}x ‸🇫🇮 👨‍👩‍👧z"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧", "$", "e\u{301}🇫🇮‸👨‍👩‍👧"),
            ("‸e\u{301}🇫🇮👨‍👩‍👧", "vld", "‸👨‍👩‍👧"),
            ("e\u{301}🇫🇮‸👨‍👩‍👧z", "vhd", "e\u{301}‸z"),
            ("‸e\u{301}x", "aQ<Esc>", "e\u{301}‸Qx"),
            ("‸e\u{301}x", "xP", "‸e\u{301}x"),
            ("‸e\u{301}x", "ylp", "e\u{301}‸e\u{301}x"),
            ("‸e\u{301}x\n🇫🇮z", "lj", "e\u{301}x\n🇫🇮‸z"),
            ("e\u{301}x\n🇫🇮‸z", "yk", "e\u{301}‸x\n🇫🇮z"),
            ("‸x\n \u{301}a", "G", "x\n \u{301}‸a"),
            ("‸x\n \u{301}a", "2gg", "x\n \u{301}‸a"),
            (" \u{301}a‸", "IQ<Esc>", " \u{301}‸Qa"),
        ];
        for (spec, keys, want) in cases {
            assert_eq!(run(spec, keys), want, "{spec:?} + {keys:?}");
        }
    }

    #[test]
    fn ascii_motion_shortcut_keeps_mixed_cluster_boundaries() {
        let rope = Rope::from_str("ab\r\ne\u{301}🇫🇮👨‍👩‍👧z\u{600}ab");
        let mut i = 0;
        while i < rope.len_chars() {
            let j = grapheme::next_boundary(&rope, i);
            assert_eq!(next(&rope, i), j, "next from {i}");
            assert_eq!(prev(&rope, j), i, "prev from {j}");
            i = j;
        }
        let ascii = Rope::from_str(&"a".repeat(4096));
        assert_eq!(step(&ascii, 1024, 1000, 4095, true), 2024);
        assert_eq!(step(&ascii, 3072, 1000, 0, false), 2072);
    }

    #[test]
    fn visual_head_reports_cluster_starts() {
        let mut h = H::new("‸e\u{301}🇫🇮👨‍👩‍👧", "\n");
        h.keys("v");
        assert_eq!(
            h.press(Key::ch('l')).actions.last(),
            Some(&Action::SetSelection { anchor: 0, head: 2 })
        );
        h.keys("l");
        assert_eq!(
            h.press(Key::ch('o')).actions.last(),
            Some(&Action::SetSelection { anchor: 4, head: 0 })
        );
    }

    #[test]
    fn external_caret_inside_cluster_is_snapped_before_motion() {
        let mut vim = Vim::new();
        let rope = Rope::from_str("e\u{301}🇫🇮x");
        let feed = vim.feed(Key::ch('l'), &rope, 1, "\n");
        assert_eq!(
            feed.actions.last(),
            Some(&Action::SetSelection { anchor: 2, head: 2 })
        );
    }

    #[test]
    fn modifier_chords_bypass() {
        let mut h = H::new("‸abc", "\n");
        for key in [
            Key {
                cmd: true,
                ..Key::ch('s')
            },
            Key {
                alt: true,
                ..Key::ch('x')
            },
            Key::ctrl('s'),
            Key::ctrl('f'),
            Key::new(KeyCode::Other),
            Key::new(KeyCode::Enter),
        ] {
            let f = h.press(key);
            assert!(!f.handled && f.actions.is_empty(), "{key:?}");
        }
        assert_eq!(h.doc.text(), "abc");
        // Ctrl+R is only claimed in Normal mode.
        h.keys("i");
        let f = h.press(Key::ctrl('r'));
        assert!(!f.handled);
    }

    #[test]
    fn modes_and_pending() {
        let mut h = H::new("‸abc def", "\n");
        assert_eq!(h.vim.mode(), Mode::Normal);
        h.keys("2d");
        assert_eq!(h.vim.pending(), "2d");
        h.keys("3");
        assert_eq!(h.vim.pending(), "2d3");
        h.press(Key::esc());
        assert_eq!(h.vim.pending(), "");
        h.keys("g");
        assert_eq!(h.vim.pending(), "g");
        h.keys("a");
        assert_eq!(h.vim.pending(), "");
        assert_eq!(h.vim.mode(), Mode::Normal);
        h.keys("i");
        assert_eq!(h.vim.mode(), Mode::Insert);
        h.press(Key::esc());
        assert_eq!(h.vim.mode(), Mode::Normal);
        h.keys("v");
        assert_eq!(h.vim.mode(), Mode::Visual);
        h.keys("V");
        assert_eq!(h.vim.mode(), Mode::VisualLine);
        h.keys("V");
        assert_eq!(h.vim.mode(), Mode::Normal);
    }

    #[test]
    fn each_command_and_insert_session_is_one_undo_step() {
        let mut h = H::new("‸abc", "\n");
        h.keys("ixyz<Esc>");
        assert_eq!(h.doc.text(), "xyzabc");
        h.keys("u");
        assert_eq!(h.doc.text(), "abc");
        h.keys("cwq<Esc>");
        assert_eq!(h.doc.text(), "q");
        h.keys("u");
        assert_eq!(h.doc.text(), "abc");
        h.keys("ox<CR>y<Esc>");
        assert_eq!(h.doc.text(), "abc\nx\ny");
        h.keys("u");
        assert_eq!(h.doc.text(), "abc");
        h.keys("ix<Esc>.");
        h.keys("u");
        assert_eq!(h.doc.text(), "abxc");
    }

    #[test]
    fn untouched_buffer_when_nothing_to_do() {
        let mut h = H::new("‸abc", "\n");
        let f = h.press(Key::ch('p'));
        assert!(f.actions.iter().all(|a| !matches!(a, Action::Edit { .. })));
    }

    #[test]
    fn out_of_range_caret_is_clamped() {
        let mut v = Vim::new();
        let r = Rope::from_str("ab");
        let f = v.feed(Key::ch('l'), &r, 99, "\n");
        assert!(f.handled);
        assert!(f.actions.iter().all(|a| match a {
            Action::SetSelection { head, .. } => *head <= 2,
            _ => true,
        }));
    }

    /// `.` after a change that is not possible here does nothing; what was
    /// typed in it is text, not commands (`dd`) or another `.`.
    #[test]
    fn dot_stops_when_the_command_does() {
        for typed in ["dd", ".", "x.dd"] {
            let mut h = H::new("one\ntwo\nthree\nfour", "\n");
            h.keys(&format!("cj{typed}<Esc>"));
            let once = h.doc.text();
            assert_eq!(once, format!("{typed}\nthree\nfour"));
            h.keys("G.");
            assert_eq!(h.doc.text(), once, "{typed}");
        }
    }

    /// Every command and operator with every motion, from every place a
    /// host's caret can be, past the last char and the last line included.
    #[test]
    fn no_command_from_any_caret_splits_a_crlf() {
        let motions = ["h", "j", "k", "l", "w", "b", "e", "0", "$", "G", "gg"];
        let mut commands: Vec<String> = Vec::new();
        for op in ["d", "c", "y", "2d", "v", "V"] {
            commands.extend(motions.iter().map(|m| match op {
                "v" | "V" => format!("{op}{m}d"),
                _ => format!("{op}{m}iZ<Esc>"),
            }));
        }
        for key in [
            "x", "9x", "dd", "cc", "2dd", "vd", "vx", "Vd", "vod", "vviZ",
        ] {
            commands.push(key.into());
        }
        for key in ["i", "a", "I", "A", "o", "O", "2i", "3a"] {
            commands.push(format!("{key}Z<CR><BS>Y<Esc>."));
        }
        for yank in ["yl", "yy", "ye", "vjy"] {
            // Yanked at the start, put at the caret below.
            commands.extend(["p", "P", "2p"].iter().map(|p| format!("{yank}@{p}")));
        }
        for text in ["ab\r\n\r\n c.d\r\n", "ab\r\ncd", "\r\n", "\r\n\r\nx"] {
            let n = text.chars().count();
            let inside = |i: usize| i > 0 && text[i - 1..].starts_with("\r\n");
            for at in (0..=n).filter(|&i| !inside(i)) {
                for command in &commands {
                    let mut h = H::new(text, "\r\n");
                    let (yank, rest) = command.split_once('@').unwrap_or(("", command));
                    h.keys(yank);
                    h.caret = at;
                    h.keys(rest);
                    let now = h.doc.text();
                    assert!(
                        !now.replace("\r\n", "").contains(['\r', '\n']),
                        "{command} at {at} in {text:?}: {now:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn random_keys_never_panic_and_keep_the_caret_in_bounds() {
        let keys: Vec<Key> = "hjklwbe0$gGdcyxpPiaIAoOvVu.123\nfFtTrqmz\"'()[]{}<>=!U~:/?nN"
            .chars()
            .map(Key::ch)
            .chain([
                Key::esc(),
                Key::new(KeyCode::Enter),
                Key::new(KeyCode::Backspace),
                Key::ctrl('r'),
            ])
            .collect();
        for (seed, text) in [
            (1u64, ""),
            (2, "a"),
            (3, "\n"),
            (4, "ab cd\r\n\r\nef.gh\n"),
            (5, "日本 語\nä\n\n\nx"),
        ] {
            for nl in ["\n", "\r\n"] {
                let mut h = H::new(text, nl);
                let mut state = seed;
                for _ in 0..500 {
                    state = state
                        .wrapping_mul(6364136223846793005)
                        .wrapping_add(1442695040888963407);
                    let k = keys[(state >> 33) as usize % keys.len()];
                    h.press(k);
                    assert!(h.caret <= h.doc.len_chars(), "{text:?} {k:?}");
                }
            }
        }
    }

    /// #1047: undo and redo leave the caret at the start of the change.
    #[test]
    fn undo_and_redo_go_to_the_start_of_the_change() {
        for (spec, keys, want) in [
            ("|one two\nx", "dwu", "|one two\nx"),
            ("|one two\nx", "dwu.", "|two\nx"),
            ("one |two\nx", "dwuu", "one |two\nx"),
            ("one |two\nx", "dwu<C-r>", "one| \nx"),
            ("on|e\nx", "xu", "on|e\nx"),
            ("a\nb|c\nd", "ddu", "a\n|bc\nd"),
            ("a\nb|c", "ddu", "a\n|bc"),
            ("a\nb|c", "ddu.", "|a"),
            ("|ab\ncd\n", "yyjpu", "ab\n|cd\n"),
            ("|ab\ncd\n", "yyjpu<C-r>", "ab\ncd\n|ab\n"),
            ("|ab\ncd", "yyjpu<C-r>", "ab\ncd\n|ab"),
            ("|ab", "ylpu<C-r>", "a|ab"),
            ("|ab\ncd", "oxy<Esc>u", "a|b\ncd"),
            // `dw` on a line's last word keeps the break and the indent of
            // the next line; `de` keeps the last break of the text.
            ("ab |cd\n  ef\n", "dw", "ab| \n  ef\n"),
            ("ab |cd\n  ef\n", "d2w", "ab| \n"),
            ("ab |cd\n\n  ef gh", "d3w", "ab |gh"),
            ("ab c|d\n", "de", "ab |c\n"),
            ("a\n|\nfoo\nbar", "deu", "a\n|\nfoo\nbar"),
            ("a\n|\n\nb", "ddu", "a\n|\n\nb"),
            ("a\n\nl|ast", "ddu", "a\n\n|last"),
            ("z|z\n\n  b", "yyjdwp", "zz\n\n|zz\n  b"),
            ("|ab\ncd", "oxy<Esc>u<C-r>", "ab\n|xy\ncd"),
            ("one |two", "cwab<Esc>u", "one |two"),
            ("one |two", "3iab<Esc>u<C-r>", "one |abababtwo"),
        ] {
            let mark = |s: &str| s.replace('|', &MARK.to_string());
            assert_eq!(run(&mark(spec), keys), mark(want), "{spec:?} {keys}");
            let crlf = |s: &str| mark(s).replace('\n', "\r\n");
            assert_eq!(
                run_crlf(&crlf(spec), keys),
                crlf(want),
                "CRLF {spec:?} {keys}"
            );
        }
    }

    /// #1044: an operator takes exactly what its motion covers, from every
    /// caret, and what `y` took is what `p` and `P` put back. The range is
    /// worked out here from where the bare motion goes.
    #[test]
    fn operators_take_what_the_motion_covers_and_paste_puts_it_back() {
        for text in [
            "ab cd\n\n  ef.gh\nx",
            "ab cd\r\n\r\nef.gh\r\n\r\nlast one\r\n",
            "日本 語\nä b\n",
        ] {
            let crlf = text.contains('\r');
            let nl = if crlf { "\r\n" } else { "\n" };
            let chars: Vec<char> = text.chars().collect();
            let n = chars.len();
            let part = |a: usize, b: usize| chars[a..b].iter().collect::<String>();
            let rope = Rope::from_str(text);
            // Line starts, and for each line its end without the break.
            let mut lines = Vec::new();
            let mut start = 0;
            for l in text.split_inclusive('\n') {
                let all = l.chars().count();
                let body = l.trim_end_matches(['\r', '\n']).chars().count();
                lines.push((start, start + body, start + all));
                start += all;
            }
            let line_of = |p: usize| *lines.iter().rfind(|l| l.0 <= p).unwrap();
            for caret in 0..n {
                if norm(&rope, caret) != caret {
                    continue;
                }
                for motion in [
                    "h", "l", "2l", "0", "$", "w", "b", "e", "j", "k", "2j", "gg", "G", "same",
                ] {
                    let start = || {
                        let mut h = H::new(text, nl);
                        h.caret = caret;
                        h
                    };
                    let mut alone = start();
                    if motion != "same" {
                        alone.keys(motion);
                    }
                    let to = alone.caret;
                    let here = line_of(caret);
                    let empty = here.0 == here.1;
                    let linewise = matches!(motion, "j" | "k" | "2j" | "gg" | "G" | "same");
                    let (lo, hi) = match motion {
                        // At the first or last line there is no way to go.
                        "j" | "k" | "2j" if to == caret => (caret, caret),
                        _ if linewise => (line_of(caret.min(to)).0, line_of(caret.max(to)).2),
                        "h" | "0" | "b" => (to, caret),
                        "l" => (caret, (caret + 1).min(here.1)),
                        "2l" => (caret, (caret + 2).min(here.1)),
                        "$" | "e" if empty && to == caret => (caret, caret),
                        "$" | "e" => (caret, to + 1),
                        // Up to the next word on this line, else its end.
                        _ => {
                            let word = to > caret
                                && to < here.1
                                && (chars[to - 1].is_whitespace()
                                    || cls(chars[to - 1]) != cls(chars[to]));
                            (caret, if word { to } else { here.1 })
                        }
                    };
                    let op = |o: &str| match motion {
                        "same" => format!("{o}{o}"),
                        m => format!("{o}{m}"),
                    };
                    let what = format!("{text:?} at {caret}, {motion}");
                    let mut d = start();
                    d.keys(&op("d"));
                    let mut want = part(0, lo) + &part(hi, n);
                    if linewise && hi == n && !text.ends_with('\n') && lo < hi && lo > 0 {
                        // The last line takes the break before it along.
                        want.truncate(want.len() - nl.len());
                    }
                    assert_eq!(d.doc.text(), want, "d, {what}");
                    d.keys("u");
                    assert_eq!(d.doc.text(), text, "du, {what}");
                    if lo == hi {
                        continue;
                    }
                    let mut taken = part(lo, hi);
                    if linewise && !taken.ends_with('\n') {
                        taken.push_str(nl);
                    }
                    for put in ["P", "p"] {
                        let mut y = start();
                        y.keys(&op("y"));
                        assert_eq!(y.doc.text(), text, "y, {what}");
                        let at = y.caret;
                        let l = line_of(at);
                        y.keys(put);
                        let pos = match (linewise, put) {
                            (true, "P") => l.0,
                            (true, _) => l.2,
                            (false, "P") => at,
                            (false, _) => (at + 1).min(l.1),
                        };
                        if !linewise {
                            assert_eq!(at, norm(&rope, lo), "caret after y, {what}");
                        }
                        let want = if linewise && put == "p" && l.1 == l.2 {
                            format!("{text}{nl}{}", taken.trim_end_matches(['\r', '\n']))
                        } else {
                            part(0, pos) + &taken + &part(pos, n)
                        };
                        assert_eq!(y.doc.text(), want, "y{put}, {what}");
                    }
                }
            }
        }
    }

    #[test]
    fn huge_counts_are_refused_or_clamped() {
        // Pasting: refused, no edit, flagged.
        let mut h = H::new("\u{2038}abc", "\n");
        h.keys("yl");
        let mut f = Feed::default();
        for k in "99999999p".chars() {
            f = h.press(Key::ch(k));
        }
        assert!(f.too_large);
        assert!(f.actions.iter().all(|a| !matches!(a, Action::Edit { .. })));
        assert_eq!(h.doc.text(), "abc");
        // A counted insert keeps what was typed once and skips the repeat.
        let mut h = H::new("\u{2038}", "\n");
        h.keys("99999999ihello");
        let f = h.press(Key::esc());
        assert!(!f.too_large || h.doc.text() == "hello");
        let mut h = H::new("\u{2038}", "\n");
        h.keys("99999999i");
        for _ in 0..5 {
            h.keys("0123456789");
        }
        // 50 bytes x 1e8 is over the cap.
        let f = h.press(Key::esc());
        assert!(f.too_large);
        assert_eq!(h.doc.text().len(), 50);
        // Counted motions clamp instead of looping count times.
        let t = std::time::Instant::now();
        let big = "word \n".repeat(50);
        for keys in [
            "99999999j",
            "99999999k",
            "99999999w",
            "99999999e",
            "99999999b",
            "99999999l",
            "d99999999w",
        ] {
            let mut h = H::new(&big, "\n");
            h.keys(keys);
        }
        assert!(t.elapsed().as_secs() < 5);
    }

    #[test]
    fn search_keys_ask_the_host_and_change_nothing() {
        let mut h = H::new("a\u{2038}bc", "\n");
        let f = h.press(Key::ch('/'));
        assert_eq!(
            f.request,
            Some(Request::Prompt(Prompt::Search { backward: false }))
        );
        assert!(
            f.actions
                .iter()
                .all(|a| matches!(a, Action::SetSelection { .. }))
        );
        let f = h.press(Key::ch('?'));
        assert_eq!(
            f.request,
            Some(Request::Prompt(Prompt::Search { backward: true }))
        );
        let f = h.press(Key::ch(':'));
        assert_eq!(f.request, Some(Request::Prompt(Prompt::Command)));
        assert_eq!(h.doc.text(), "abc");
        assert_eq!(h.vim.mode(), Mode::Normal);
    }

    #[test]
    fn n_follows_the_last_direction_and_capital_n_turns_around() {
        let mut h = H::new("x", "\n");
        let step = |h: &mut H, k: &str| h.press(Key::ch(k.chars().next().unwrap())).request;
        h.press(Key::ch('/'));
        assert_eq!(
            step(&mut h, "n"),
            Some(Request::Step {
                backward: false,
                count: 1
            })
        );
        assert_eq!(
            step(&mut h, "N"),
            Some(Request::Step {
                backward: true,
                count: 1
            })
        );
        h.press(Key::ch('?'));
        assert_eq!(
            step(&mut h, "n"),
            Some(Request::Step {
                backward: true,
                count: 1
            })
        );
        assert_eq!(
            step(&mut h, "N"),
            Some(Request::Step {
                backward: false,
                count: 1
            })
        );
        // `:` does not change the direction; a count rides along.
        h.press(Key::ch(':'));
        h.keys("3");
        assert_eq!(
            step(&mut h, "n"),
            Some(Request::Step {
                backward: true,
                count: 3
            })
        );
    }

    #[test]
    fn a_search_key_types_in_insert_mode_and_is_a_pending_operators_motion() {
        let mut h = H::new("a\u{2038}bc", "\n");
        h.keys("i");
        let f = h.press(Key::ch('/'));
        assert_eq!(f.request, None);
        assert_eq!(h.doc.text(), "a/bc");
        h.keys("<Esc>d");
        let f = h.press(Key::ch('/'));
        assert_eq!(
            f.request,
            Some(Request::Prompt(Prompt::Search { backward: false }))
        );
        assert_eq!(h.vim.pending(), "d", "the operator waits for the search");
    }

    #[test]
    fn a_search_is_not_repeated_by_the_dot() {
        let mut h = H::new("\u{2038}abc abc", "\n");
        h.keys("x");
        h.press(Key::ch('/'));
        h.press(Key::ch('n'));
        h.keys(".");
        assert_eq!(h.doc.text(), "c abc", "dot repeated the x, not the search");
    }

    #[test]
    fn idle_machine_holds_no_heap() {
        let v = Vim::new();
        assert_eq!(v.rec.capacity(), 0);
        assert_eq!(v.last.capacity(), 0);
        assert_eq!(v.ins_text.capacity(), 0);
        assert!(v.reg.is_none());
    }

    impl H {
        fn found(&mut self, to: usize) -> Feed {
            self.press(Key::new(KeyCode::SearchTo(to)))
        }
    }

    #[test]
    fn an_operator_waits_for_the_search_it_asked_for() {
        let mut h = H::new("\u{2038}ab cd ef", "\n");
        h.keys("2d");
        let f = h.press(Key::ch('/'));
        assert_eq!(
            f.request,
            Some(Request::Prompt(Prompt::Search { backward: false }))
        );
        assert_eq!(h.vim.pending(), "2d");
        assert_eq!(h.vim.search_count(), Some(2));
        h.found(6);
        assert_eq!(h.show(), "\u{2038}ef");
        assert_eq!(h.vim.pending(), "");
        assert_eq!(h.vim.search_count(), None);
        h.keys("u");
        assert_eq!(h.show(), "\u{2038}ab cd ef");

        // `n` keeps the direction of the search before it.
        let mut h = H::new("ab cd \u{2038}ef", "\n");
        h.keys("?");
        h.keys("d");
        let f = h.press(Key::ch('n'));
        assert_eq!(
            f.request,
            Some(Request::Step {
                backward: true,
                count: 1
            })
        );
        h.found(3);
        assert_eq!(h.show(), "ab \u{2038}ef");
    }

    #[test]
    fn a_key_instead_of_the_answer_drops_the_operator() {
        let mut h = H::new("\u{2038}ab cd", "\n");
        h.keys("d/x");
        assert_eq!(h.show(), "\u{2038}b cd");
        // A late answer is not for anything, and `.` repeats only the `x`.
        h.found(2);
        assert_eq!(h.show(), "\u{2038}b cd");
        h.keys(".");
        assert_eq!(h.show(), "\u{2038} cd");

        h.keys("d/");
        h.vim.cancel_search();
        assert_eq!(h.vim.pending(), "");
        h.found(2);
        h.keys("x.");
        assert_eq!(h.show(), "\u{2038}d");
    }

    #[test]
    fn a_match_inside_a_crlf_or_a_character_is_taken_from_its_start() {
        for (text, to, left) in [("ab\r\ncd", 3, "\r\ncd"), ("ae\u{301}b", 2, "e\u{301}b")] {
            let mut h = H::new(text, "\r\n");
            h.keys("d/");
            h.found(to);
            assert_eq!(h.doc.text(), left);
        }
    }

    #[test]
    fn yank_and_change_up_to_a_search() {
        let mut h = H::new("one\ntw\u{2038}o\n", "\n");
        h.keys("y?");
        h.found(0);
        assert_eq!(h.show(), "\u{2038}one\ntwo\n");
        h.keys("P");
        assert_eq!(h.doc.text(), "one\ntwone\ntwo\n");

        let mut h = H::new("one\n\u{2038}two\nsix\n", "\n");
        h.keys("c/");
        h.found(8);
        h.keys("X<Esc>");
        assert_eq!(h.doc.text(), "one\nX\nsix\n", "whole line");
    }

    // ---- text objects, f and t, and what is not supported (#1276) -------

    fn check(cases: &[(&str, &str, &str)]) {
        let bad: Vec<String> = cases
            .iter()
            .filter_map(|&(spec, keys, want)| {
                let got = run(spec, keys);
                (got != want).then(|| format!("{spec:?} + {keys:?}: got {got:?}, want {want:?}"))
            })
            .collect();
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    #[test]
    fn find_and_till_with_counts_and_operators() {
        check(&[
            ("‸a.b.c", "f.", "a‸.b.c"),
            ("‸a.b.c", "2f.", "a.b‸.c"),
            ("‸a.b.c", "t.", "‸a.b.c"),
            ("‸a.b.c", "2t.", "a.‸b.c"),
            ("a.b.‸c", "F.", "a.b‸.c"),
            ("a.b.‸c", "2F.", "a‸.b.c"),
            ("a.b.‸c", "T.", "a.b.‸c"),
            ("a.b.‸c", "2T.", "a.‸b.c"),
            ("‸ab\ncd", "fd", "‸ab\ncd"),
            ("‸a1b2", "f2", "a1b‸2"),
            ("‸a.b.c", "df.", "‸b.c"),
            ("‸a.b.c", "d2f.", "‸c"),
            ("‸a.b.c", "2df.", "‸c"),
            ("‸a.b.c", "dt.", "‸.b.c"),
            ("a.b.‸c", "dF.", "a.b‸c"),
            ("a.b.‸c", "dT.", "a.b.‸c"),
            ("‸a.b", "dfx", "‸a.b"),
            ("‸a.b.c", "cf.X<Esc>", "‸Xb.c"),
            ("‸a.b.c", "yf.P", "a‸.a.b.c"),
            // The target is a key like any other, and `.` takes it again.
            ("‸a.b.c", "df..", "‸c"),
            ("‸x=1;y=2;", "df;.", "‸"),
            ("‸ab gg", "fg", "ab ‸gg"),
            ("‸(a)\n(b)", "ci(z<Esc>j.", "(z)\n(‸z)"),
        ]);
    }

    #[test]
    fn word_and_quote_objects() {
        check(&[
            ("one t‸wo three", "diw", "one ‸ three"),
            ("one t‸wo three", "daw", "one ‸three"),
            ("one two thr‸ee", "daw", "one tw‸o"),
            ("    fo‸o", "daw", "   ‸ "),
            ("one‸  two", "diw", "one‸two"),
            ("one‸ two x", "daw", "one‸ x"),
            ("‸one two three", "d3iw", "‸ three"),
            ("‸one two three", "2daw", "‸three"),
            ("a‸bc", "d2iw", "a‸bc"),
            ("foo‸.bar", "diw", "foo‸bar"),
            ("a\n‸\nb", "diw", "a\n‸\nb"),
            ("say \"o‸ld\" now", "ci\"new<Esc>", "say \"ne‸w\" now"),
            ("say \"old\" now", "di\"", "say \"‸\" now"),
            ("say \"old‸\" now", "di\"", "say \"‸\" now"),
            ("say \"ol‸d\" now", "da\"", "say ‸now"),
            ("say \"ol‸d\"", "da\"", "sa‸y"),
            ("say \"ol‸d\"", "d2i\"", "say‸ "),
            ("\"a\\\"‸b\" c", "di\"", "\"‸\" c"),
            ("\"a\" x‸ \"b\"", "di\"", "\"a\"‸\"b\""),
            ("it's ‸x", "di'", "it's ‸x"),
            ("f('a‸b')", "di'", "f('‸')"),
            ("‸no quotes", "di\"x", "‸o quotes"),
        ]);
    }

    #[test]
    fn bracket_objects() {
        check(&[
            ("f(a, ‸b) g", "di(", "f(‸) g"),
            ("f(a, ‸b) g", "di)", "f(‸) g"),
            ("f(a, ‸b) g", "dib", "f(‸) g"),
            ("f(a, ‸b) g", "da(", "f‸ g"),
            ("f‸(a) g", "di(", "f(‸) g"),
            ("f(a‸) g", "di(", "f(‸) g"),
            ("f((a)‸, b)", "di(", "f(‸)"),
            ("f((‸a), b)", "d2i(", "f(‸)"),
            ("x[‸1] = 2", "ci]0<Esc>", "x[‸0] = 2"),
            ("x[‸1]", "da[", "‸x"),
            ("{ ‸a }", "di}", "{‸}"),
            ("{ ‸a }", "daB", "‸"),
            ("f()‸", "ci(x<Esc>", "f()‸"),
            ("f‸()", "ci(x<Esc>", "f(‸x)"),
            ("no ‸pair", "di(", "no ‸pair"),
            (
                "fn a() {\n    on‸e;\n    two;\n}\n",
                "di{",
                "fn a() {\n‸}\n",
            ),
            ("fn a() {\n    on‸e;\n}\n", "ci{x<Esc>", "fn a() {\n‸x\n}\n"),
            ("{ a,\n  ‸b }", "di{", "{‸}"),
            ("{‸a,\n}", "di{", "‸{\n}"),
        ]);
    }

    #[test]
    fn objects_select_in_visual_mode() {
        check(&[
            ("one t‸wo three", "viwd", "one ‸ three"),
            ("say \"o‸ld\"", "va\"d", "sa‸y"),
            ("f(a‸b) g", "vi(d", "f(‸) g"),
            ("{\n  a‸\n}\n", "vi{d", "{\n‸}\n"),
            ("one t‸wo three", "Viwd", "one ‸ three"),
            ("one t‸wo", "vitd", "one t‸o"),
            ("ab ‸cd ef", "vfed", "ab ‸f"),
            ("‸abc", "vrxd", "‸bc"),
        ]);
    }

    /// Nothing changes, and no key of the command runs on its own.
    #[test]
    fn what_is_not_supported_takes_its_keys() {
        const T: &str = "‸one two";
        let mut cases: Vec<(&str, &str, &str)> = [
            "dix", "dax", "dit", "diW", "d'x", "d`x", "d[x", "d]x", "drx", "dmx", "d\"x", "d@x",
            "dq", "dg'x", "dgU", "d^", "d%", "d{", "d}", "d*", "d:", "rx", "3rx", "mx", "'x", "`x",
            "\"x", "@x", "zx", "Zx", "[x", "]x", "grx", "g'x", ">>", "<lt><lt>", "==", "!!", ">iw",
            ">ap", "=iw", "!ip", "gUiw", "guu", "g~~", "gqip", "gw2w", "g?x", "g@iw", ">fx", "y^",
        ]
        .into_iter()
        .map(|k| (T, k, T))
        .collect();
        cases.push(("one‸ two", ">fxx", "one‸two"));
        check(&cases);
        let mut h = H::new(T, "\n");
        h.keys("d");
        h.keys("i");
        assert_eq!(h.vim.pending(), "di");
        assert!(h.vim.awaits_key());
        h.keys("<Esc>x");
        assert_eq!(h.show(), "‸ne two");
        // A `.` after it repeats the change before it.
        h.keys("rx.");
        assert_eq!(h.show(), "‸e two");
    }

    #[test]
    fn a_change_that_cannot_happen_takes_the_text_typed_for_it() {
        const T: &str = "‸one (two)";
        check(&[
            (T, "cipdd o x<CR><BS><Esc>", T),
            (T, "ca<lt>dd<Esc>", T),
            (T, "citdd<Esc>", T),
            (T, "c^dd<Esc>", T),
            (T, "c}dd<Esc>", T),
            (T, "cgndd<Esc>", T),
            (T, "c'add<Esc>", T),
            (T, "ct\"dd<Esc>", T),
            (T, "ci\"dd<Esc>", T),
            (T, "cdx<Esc>", T),
            (T, "cjdd<Esc>", T),
            (T, "cipdd<Esc>x", "‸ne (two)"),
            // `d` and `y` leave the next keys alone.
            (T, "dipx", "‸ne (two)"),
        ]);
        let mut h = H::new(T, "\n");
        h.keys("cip");
        assert_eq!(h.vim.pending(), "c\u{2026}");
        h.keys("<Esc>");
        assert_eq!(h.vim.pending(), "");
        // Only Esc ends it: a caret moved by an arrow key does not.
        h.keys("cip");
        h.caret = 1;
        h.keys("x");
        assert_eq!(h.doc.text(), "one (two)");
        h.keys("<Esc>x");
        assert_eq!(h.doc.text(), "oe (two)");
        // A failed `.` leaves nothing to get out of.
        assert_eq!(run("‸\"a\" b", "ci\"z<Esc>$.x"), "\"z\"‸ ");
    }

    #[test]
    fn visual_search_moves_the_head_of_the_selection() {
        let mut h = H::new("‸one two three", "\n");
        h.keys("v");
        let f = h.press(Key::ch('/'));
        assert_eq!(
            f.request,
            Some(Request::Prompt(Prompt::Search { backward: false }))
        );
        h.found(4);
        assert_eq!(h.vim.mode(), Mode::Visual);
        assert_eq!(h.show(), "one ‸two three");
        let f = h.press(Key::ch('n'));
        assert_eq!(
            f.request,
            Some(Request::Step {
                backward: false,
                count: 1
            })
        );
        h.found(NO_MATCH);
        h.keys("d");
        assert_eq!(h.show(), "‸wo three");
        // `:` there runs nothing and keeps the selection.
        let mut h = H::new("‸one", "\n");
        h.keys("vl");
        let f = h.press(Key::ch(':'));
        assert_eq!(f.request, Some(Request::Prompt(Prompt::Ignored)));
        assert_eq!(h.vim.mode(), Mode::Visual);
    }

    /// The text and caret after `keys` on the text the review used.
    fn doc_after(keys: &str) -> String {
        let mut h = H::new("\u{2038}one two\nthree four\n", "\n");
        h.keys(keys);
        h.doc.text()
    }

    const REVIEW: &str = "one two\nthree four\n";

    #[test]
    fn s_and_capital_s_and_c_change_as_cl_cc_and_c_dollar() {
        check(&[
            (
                "\u{2038}one two\nthree",
                "sX<Esc>",
                "\u{2038}Xne two\nthree",
            ),
            ("\u{2038}one two\nthree", "3sX<Esc>", "\u{2038}X two\nthree"),
            ("o\u{2038}ne two\nthree", "SX<Esc>", "\u{2038}X\nthree"),
            ("\u{2038}one\ntwo\nthree", "2SX<Esc>", "\u{2038}X\nthree"),
            ("one\u{2038} two\nthree", "CX<Esc>", "one\u{2038}X\nthree"),
            (
                "one\u{2038} two\nthree\nsix",
                "2CX<Esc>",
                "one\u{2038}X\nsix",
            ),
            ("\u{2038}\nb", "sX<Esc>", "\u{2038}X\nb"),
            ("\u{2038}\nb", "CX<Esc>", "\u{2038}X\nb"),
            ("\u{2038}ab\ncd", "sX<Esc>j.", "Xb\n\u{2038}Xd"),
            ("\u{2038}ab cd", "CX<Esc>", "\u{2038}X"),
            // Visual: `s` is `c`; `S`, `C` and `R` take whole lines.
            ("\u{2038}one two\nsix", "vlsX<Esc>", "\u{2038}Xe two\nsix"),
            ("\u{2038}one two\nsix", "vSX<Esc>", "\u{2038}X\nsix"),
            ("\u{2038}one two\nsix", "vCX<Esc>", "\u{2038}X\nsix"),
            ("\u{2038}one two\nsix", "vRX<Esc>", "\u{2038}X\nsix"),
        ]);
    }

    /// Each sequence changes nothing: its keys and the text typed for it are
    /// taken until Esc.
    #[test]
    fn a_command_with_text_of_its_own_is_deaf_until_esc() {
        for keys in [
            "Radd<Esc>",
            "giadd<Esc>",
            "gIadd<Esc>",
            "gRadd<Esc>",
            "vIddd<Esc>",
            "vAddd<Esc>",
            "dvip",
            "dVjx",
            "cvwdd<Esc>",
            "yvwx",
            ">vipdd<Esc>",
            "d<C-v>jx",
            "<C-v>jjIdd<Esc>",
            "Qdd<Esc>",
            "gQdd<Esc>",
            "ghdd<Esc>",
            "gHdd<Esc>",
            "q:idd<Esc>",
            "q/idd<Esc>",
            "\"ap",
            "\"aP",
            "\"add",
            "\"ad2w",
            "\"ayyp",
            "\"aciwdd<Esc>",
            "\"asdd<Esc>",
            "\"aCdd<Esc>",
            "\"a3p",
            "3\"ax",
            "v\"ap",
            "v\"ad",
            "v\"acdd<Esc>",
            "zfip",
            "zfj",
            "!fxdd<Esc>",
            "!ipdd<Esc>",
            "vgIdd<Esc>",
        ] {
            assert_eq!(doc_after(keys), REVIEW, "{keys}");
        }
        // `""` is the unnamed register, which there is.
        assert_eq!(run("\u{2038}ab", "yl\"\"p"), "a\u{2038}ab");
        // A register's paste or delete is all that is taken.
        for keys in ["\"apx", "\"addx"] {
            assert_eq!(doc_after(keys), "ne two\nthree four\n", "{keys}");
        }
        // Esc ends it; the next command is its own.
        assert_eq!(doc_after("q:dd<Esc>x"), "ne two\nthree four\n");
        let mut h = H::new("one", "\n");
        h.keys("R");
        assert_eq!(h.vim.pending(), "R\u{2026}");
        assert!(h.vim.deaf());
        h.keys("<Esc>");
        assert!(!h.vim.deaf());
        assert_eq!(h.vim.mode(), Mode::Normal);
    }

    /// `z` and `Z` take a key after an operator too, and the key after a
    /// register or `@` is a name.
    #[test]
    fn names_are_not_commands() {
        for keys in ["dzx", "czx<Esc>", "yzx", "dZx", "@x", "d\"x"] {
            assert_eq!(doc_after(keys), REVIEW, "{keys}");
        }
    }

    #[test]
    fn text_objects_keep_crlf_breaks() {
        for (spec, keys, want) in [
            ("one t\u{2038}wo\r\nx", "diw", "one\u{2038} \r\nx"),
            ("a \"b\u{2038}\"\r\nx", "di\"", "a \"\u{2038}\"\r\nx"),
            (
                "f {\r\n  a\u{2038};\r\n}\r\n",
                "di{",
                "f {\r\n\u{2038}}\r\n",
            ),
            (
                "f {\r\n  a\u{2038};\r\n}\r\n",
                "ci{x<Esc>",
                "f {\r\n\u{2038}x\r\n}\r\n",
            ),
            ("f {\u{2038}a,\r\n}", "di{", "f \u{2038}{\r\n}"),
            ("(a,\r\n \u{2038}b)", "di(", "(\u{2038})"),
            ("f {\r\n\u{2038}}", "da{", "f\u{2038} "),
            (
                "f {\r\n  a\u{2038};\r\n}\r\n",
                "vi{d",
                "f {\r\n\u{2038}}\r\n",
            ),
        ] {
            assert_eq!(run_crlf(spec, keys), want, "{spec:?} + {keys:?}");
        }
    }

    #[test]
    fn dot_is_kept_after_an_ignored_operator_with_a_search() {
        let mut h = H::new("\u{2038}abcd", "\n");
        h.keys("x>/");
        h.found(2);
        h.keys(".");
        assert_eq!(h.show(), "\u{2038}cd");
    }

    /// Every key of Vim's Normal and Visual modes that Text³ does not
    /// support, with the argument or text Vim would take and Esc: nothing
    /// changes.
    #[test]
    fn no_unsupported_key_changes_the_text() {
        const ALONE: &[&str] = &[
            // No argument and no text of their own.
            "#", "$", "%", "&", "(", ")", "*", "+", ",", "-", ";", "B", "D", "E", "H", "J", "K",
            "L", "M", "U", "W", "Y", "^", "_", "{", "|", "}", "~", "\\", "gj", "gk", "g_", "g0",
            "g^", "g$", "gm", "gM", "go", "g&", "g*", "g#", "g,", "g;", "ga", "g8", "gs", "gt",
            "gT", "gx", "gv", "gn", "gN", "gf", "gF", "gd", "gD", "ge", "gE", "gJ", "gp", "gP",
        ];
        // With the key or keys Vim reads as a name or a target.
        const NAMED: &[&str] = &[
            "ma", "'a", "`a", "ra", "@a", "@@", "@:", "g'a", "g`a", "gra", "ZZ", "ZQ", "[[", "]]",
            "[{", "]}", "[p", "]p", "zz", "zt", "zb", "z.", "z-", "zd", "za", "zo", "zc", "zR",
            "zg", "zw", "z=1",
        ];
        // With the text typed for them.
        const TYPED: &[&str] = &[
            "R", "gi", "gI", "gR", "gh", "gH", "gQ", "Q", "q\"", "q:", "q/", "q?", "\"ac", "\"as",
        ];
        // With a motion or an object.
        const OPERATORS: &[&str] = &[
            ">", "<lt>", "=", "!", "gu", "gU", "g~", "gq", "gw", "g?", "g@", "zf",
        ];
        const VISUAL: &[&str] = &[
            "#", "$", "%", "*", "J", "U", "u", "~", ">", "<lt>", "=", "!", ":", "D", "X", "Y", "O",
            "K", "p", "P", "ra", "ma", "'a", "@a", "\"ay", "\"ad", "zf", "gq", "gw", "g?", "gu",
            "gU", "g~", "gJ", "gv",
        ];
        const VISUAL_TYPED: &[&str] = &["I", "A", "q:", "gI", "\"ac"];

        let mut bad = Vec::new();
        let mut check = |keys: String| {
            if doc_after(&keys) != REVIEW {
                bad.push(keys);
            }
        };
        // Text that would change the document if it ran as commands.
        const TEXT: &str = "dd ox";
        for k in ALONE.iter().chain(NAMED) {
            check(format!("{k}<Esc>"));
        }
        for k in TYPED {
            check(format!("{k}{TEXT}<Esc>"));
        }
        for op in OPERATORS {
            for motion in ["w", "j", "iw", "ip", "fo", "}", "%"] {
                check(format!("{op}{motion}<Esc>"));
            }
        }
        for k in VISUAL {
            check(format!("vl{k}<Esc>"));
            check(format!("V{k}<Esc>"));
        }
        for k in VISUAL_TYPED {
            check(format!("vl{k}{TEXT}<Esc>"));
            check(format!("V{k}{TEXT}<Esc>"));
        }
        assert!(bad.is_empty(), "changed the text: {bad:?}");
    }

    #[test]
    fn a_recorded_macro_runs_while_it_is_typed_and_q_ends_it() {
        let mut h = H::new("\u{2038}one two\nthree four\n", "\n");
        h.keys("qa");
        assert_eq!(h.vim.recording(), Some('a'));
        h.keys("dwixq<Esc>");
        assert_eq!(h.doc.text(), "xqtwo\nthree four\n");
        assert_eq!(h.vim.recording(), Some('a'), "a typed q is text");
        // #1290: this q waits for no name, so the next key is a command.
        h.keys("q");
        assert_eq!(h.vim.recording(), None);
        h.keys("x");
        assert_eq!(h.doc.text(), "xtwo\nthree four\n");
        let f = h.press_all("3@a");
        let play = f.play.expect("plays");
        assert_eq!(play.count, 3);
        assert_eq!(play.keys.len(), 6);
        assert_eq!(h.press_all("@@").play.unwrap().count, 1);
        // Ending it in Visual mode keeps the selection's mode.
        h.keys("qbvlq");
        assert_eq!(h.vim.mode(), Mode::Visual);
        h.keys("<Esc>");
        // The name of a target is no end of it.
        h.keys("qbfqq");
        assert_eq!(h.press_all("@b").play.unwrap().keys.len(), 2);
        // A capital adds, and nothing recorded removes.
        h.keys("qBlq");
        assert_eq!(h.press_all("@b").play.unwrap().keys.len(), 3);
        h.keys("qbq");
        assert_eq!(h.press_all("@b").notice, Some(Notice::Missing('b')));
    }

    #[test]
    fn a_macro_with_a_search_is_not_kept() {
        for asks in ["/", ":", "n", "d/"] {
            let mut h = H::new("one", "\n");
            h.keys("qaxq");
            h.keys("qa");
            h.keys(asks);
            h.vim.cancel_search();
            assert_eq!(
                h.press_all("q").notice,
                Some(Notice::NotKept('a')),
                "{asks}"
            );
            // The one before it is still there.
            assert_eq!(h.press_all("@a").play.unwrap().keys.len(), 1);
        }
    }

    #[test]
    fn a_command_with_nowhere_to_go_fails() {
        for (spec, keys, failed) in [
            ("\u{2038}ab", "h", true),
            ("a\u{2038}b", "h", false),
            ("a\u{2038}b", "l", true),
            ("\u{2038}ab", "j", true),
            ("\u{2038}ab", "k", true),
            ("a\u{2038}b", "w", true),
            ("\u{2038}ab", "b", true),
            ("a\u{2038}b", "e", true),
            ("\u{2038}ab", "0", false),
            ("a\u{2038}b", "$", false),
            ("\u{2038}ab", "fz", true),
            ("\u{2038}ab", "dfz", true),
            ("\u{2038}ab", "dj", true),
            ("\u{2038}ab", "di(", true),
            ("\u{2038}", "x", true),
            ("\u{2038}ab", "p", true),
            ("\u{2038}ab", "x", false),
            ("a\u{2038}b", "dw", false),
        ] {
            assert_eq!(
                H::new(spec, "\n").press_all(keys).failed,
                failed,
                "{spec} {keys}"
            );
        }
    }
}
