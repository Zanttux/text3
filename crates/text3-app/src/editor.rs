//! One open document plus its view state and file binding. No GUI types.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use crate::diskcheck::Reload;
use text3_core::folding::{self, FoldMap};
use text3_core::lines;
use text3_core::selection::{self as sel, Selection, Selections};
use text3_core::{Document, LineEnding, LineEndingCounter, LineEndingCounts, Transaction};
use text3_io::{Fingerprint, LoadError, SaveError, SaveMode, TextEncoding};

/// Editing commands a view can send. Text input arrives already composed
/// (IME commit, paste, typed characters).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Insert(String),
    /// Paste text copied as whole lines above each caret's line.
    PasteLines(String),
    NewLine,
    Backspace,
    Delete,
    Left {
        extend: bool,
    },
    WordLeft {
        extend: bool,
    },
    WordRight {
        extend: bool,
    },
    DeleteWordBackward,
    DeleteWordForward,
    DeleteLine,
    DuplicateLine,
    JoinLines,
    MoveLineUp,
    MoveLineDown,
    Right {
        extend: bool,
    },
    Up {
        extend: bool,
    },
    Down {
        extend: bool,
    },
    /// Column 0, always (recorded macros of before #1195 hold it).
    LineStart {
        extend: bool,
    },
    /// The Home key: the line's text, then column 0 (#1195).
    LineHome {
        extend: bool,
    },
    LineEnd {
        extend: bool,
    },
    /// Page Up/Down by lines: every caret moves `lines` lines, keeping
    /// its goal column. The view moves by display rows instead; it sends
    /// this while a macro records, so that recording and replay agree.
    Page {
        down: bool,
        extend: bool,
        lines: usize,
    },
    /// Go to the start of the document; several carets become one.
    DocumentStart {
        extend: bool,
    },
    /// Go to the end of the document; several carets become one.
    DocumentEnd {
        extend: bool,
    },
    SelectAll,
    /// Place a single caret, or extend the primary selection to `at`.
    /// Add a caret at `at`, or remove the selection there if there are
    /// several.
    AddCaret {
        at: usize,
    },
    /// Add a caret on the line above the topmost (or below the
    /// bottommost) selection, at the same column.
    AddCaretVertical {
        down: bool,
    },
    /// Replace all selections: (anchor, head) pairs; the last is primary.
    SetSelections(Vec<(usize, usize)>),
    /// Keep only the primary selection.
    SingleSelection,
    /// Go to Matching Bracket, or Select Inside Brackets (#1196).
    Brackets {
        select_inside: bool,
    },
    /// Indent the selected lines by the given text.
    IndentLines(String),
    /// Remove one indentation level (tab or up to N spaces).
    OutdentLines(usize),
    /// Comment out or uncomment the selected lines with this prefix.
    ToggleComment(String),
    /// A Markdown formatting command on the selections.
    Markdown(MdCmd),
    /// With an empty selection, select the word at the caret; otherwise
    /// add the next occurrence of the selected text (wrapping around).
    SelectNextOccurrence,
    /// Select every occurrence of the selected text, or of the word at
    /// the cursor (#1192).
    SelectAllOccurrences,
    /// A cursor at the end of every line the selections touch (#1192).
    CursorsAtLineEnds,
    /// Put the two characters around every selection, which stay selected;
    /// a caret comes between them.
    Pair(char, char),
    /// Move the newest selection to the next occurrence of its text.
    SkipOccurrence,
    PlaceCaret {
        at: usize,
        extend: bool,
    },
    Undo,
    Redo,
    /// Remove selected text, or whole caret lines when nothing is selected.
    Cut,
}

#[derive(Debug, Clone)]
pub struct FileBinding {
    pub path: PathBuf,
    pub encoding: TextEncoding,
    fingerprint: Fingerprint,
}

impl FileBinding {
    /// The file's state on disk when it was loaded or last saved.
    pub fn fingerprint(&self) -> &Fingerprint {
        &self.fingerprint
    }
}

/// Why [`Command::SelectAllOccurrences`] or
/// [`Command::CursorsAtLineEnds`] changed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NoWord,
    /// More than [`sel::MAX_CURSORS`] cursors would be needed.
    TooMany,
    /// A cursor has no matching bracket within [`BRACKET_LIMIT`].
    NoBracket,
}

/// Characters one bracket command may look at, all cursors together
/// (#1196).
pub const BRACKET_LIMIT: usize = 10_000_000;

/// One [`Editor::reload`] in the undo history.
#[derive(Debug)]
struct ReloadStep {
    edit: u64,
    applied: bool,
    before: (TextEncoding, &'static str, Fingerprint),
    after: (TextEncoding, &'static str),
}

/// Where [`Editor::reload`] moved the lines, for what is kept by line
/// number (bookmarks).
#[derive(Debug)]
pub struct MovedLines {
    /// The first line of the old text that starts after the replaced
    /// range: it and those below it moved.
    from: usize,
    by: isize,
}

impl MovedLines {
    /// Where the marked `lines` are now.
    pub fn apply(&self, lines: &[usize]) -> Vec<usize> {
        lines
            .iter()
            .map(|&l| {
                if l >= self.from {
                    l.saturating_add_signed(self.by)
                } else {
                    l
                }
            })
            .collect()
    }
}

/// Bytes a save replaced and wrote, for local history (see
/// [`Editor::take_saved_bytes`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavedBytes {
    /// What the file held before (`None`: new file, or too large).
    pub before: Option<Vec<u8>>,
    /// What was written (`None`: too large).
    pub after: Option<Vec<u8>>,
}

/// How a buffer restored from a recovery snapshot relates to its file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restored {
    /// Untitled, or the file is as it was when the edits were made (or the
    /// snapshot is too old to say): the edits apply on top of it.
    Applied,
    /// The file changed on disk after the edits were made. The tab shows
    /// the recovered text; saving asks before replacing the file.
    ChangedOnDisk,
    /// The file is gone. The tab keeps its path and the recovered text;
    /// saving creates the file again (never replacing one that appeared).
    Missing,
}

/// Result of a save attempt the UI must react to.
#[derive(Debug)]
pub enum SaveOutcome {
    Saved,
    /// No path yet: ask the user for one, then call `save_as`.
    NeedsPath,
    /// The file changed on disk. Ask; on confirmation call `save_overwrite`.
    Conflict,
    ReadOnly,
    Failed(SaveError),
}

/// Lines an edit changed that are counted again for the line-ending
/// style (#752); a larger change counts the whole text.
const LINE_ENDING_INLINE_BYTES: usize = 64 * 1024;

/// [`Editor::line_ending`]'s cache: the style at a revision, and the break
/// counts of the text last counted with that text (a clone sharing the
/// document's unchanged chunks), to count only the lines edits changed.
#[derive(Debug, Default)]
struct LineEndingCache {
    style: Option<(text3_core::Revision, LineEnding)>,
    counts: Option<(text3_core::Revision, LineEndingCounts, ropey::Rope)>,
}

/// A style, or the file's or platform's default for a text with no break.
fn or_default(style: LineEnding, default: &str) -> LineEnding {
    match style {
        LineEnding::None if default == "\r\n" => LineEnding::CrLf,
        LineEnding::None => LineEnding::Lf,
        other => other,
    }
}

/// The break a text tool puts into a text of `style`: LF for a mix.
fn tool_break(style: LineEnding) -> &'static str {
    match style {
        LineEnding::CrLf => "\r\n",
        LineEnding::Cr => "\r",
        _ => "\n",
    }
}

fn add(total: &mut LineEndingCounts, more: LineEndingCounts) {
    total.lf += more.lf;
    total.crlf += more.crlf;
    total.cr += more.cr;
}

/// The line breaks of one piece of a text, and whether half of a CRLF may
/// lie at its edges.
#[derive(Debug, Clone, Copy)]
struct PieceBreaks {
    counts: LineEndingCounts,
    empty: bool,
    starts_lf: bool,
    ends_cr: bool,
}

impl PieceBreaks {
    fn of(piece: ropey::RopeSlice<'_>) -> Self {
        let len = piece.len_chars();
        Self {
            counts: LineEndingCounts::of(piece),
            empty: len == 0,
            starts_lf: piece.get_char(0) == Some('\n'),
            ends_cr: len > 0 && piece.char(len - 1) == '\r',
        }
    }

    fn of_str(piece: &str) -> Self {
        let mut counter = LineEndingCounter::default();
        counter.feed(piece);
        Self {
            counts: counter.finish(),
            empty: piece.is_empty(),
            starts_lf: piece.starts_with('\n'),
            ends_cr: piece.ends_with('\r'),
        }
    }
}

/// The part of a document a recipe does not touch, as far as its line
/// endings go (the default is an LF document with nothing outside).
#[derive(Debug, Clone, Default)]
pub struct LineContext {
    /// Before the first range, between the ranges and after the last one.
    outside: Vec<PieceBreaks>,
    default: &'static str,
}

impl LineContext {
    /// [`Editor::tool_newline`] of the document with `texts` in place of
    /// the recipe's input. A CR and an LF that meet where two pieces do
    /// are one CRLF (#1094).
    pub fn newline(&self, texts: &[String]) -> &'static str {
        let mut all = LineEndingCounts::default();
        let mut after_cr = false;
        let mut put = |piece: PieceBreaks| {
            if piece.empty {
                return;
            }
            add(&mut all, piece.counts);
            if after_cr && piece.starts_lf {
                all.cr -= 1;
                all.lf -= 1;
                all.crlf += 1;
            }
            after_cr = piece.ends_cr;
        };
        let mut outside = self.outside.iter().copied();
        outside.next().into_iter().for_each(&mut put);
        for text in texts {
            put(PieceBreaks::of_str(text));
            outside.next().into_iter().for_each(&mut put);
        }
        tool_break(or_default(all.style(), self.default))
    }
}

/// The text a recipe runs on (#956), taken by [`Editor::recipe_input`].
#[derive(Debug, Clone)]
pub struct RecipeInput {
    pub ranges: Vec<std::ops::Range<usize>>,
    pub texts: Vec<String>,
    /// Nothing was selected: the one range is the whole document.
    pub whole: bool,
    pub revision: text3_core::Revision,
}

#[derive(Debug)]
pub struct Editor {
    doc: Document,
    sels: Selections,
    file: Option<FileBinding>,
    /// Encoding used when saving a buffer that has no file yet.
    untitled_encoding: TextEncoding,
    newline: &'static str,
    /// Goal columns kept across consecutive Up/Down moves.
    goal: Option<Vec<usize>>,
    /// Commands recorded for a macro, while recording.
    macro_rec: Option<Vec<Command>>,
    line_ending_cache: std::cell::RefCell<LineEndingCache>,
    /// Folded regions, as the char index where each fold's start line
    /// begins. Mapped through edits so folds stay on their lines.
    folds: Vec<usize>,
    /// Tab width the folds were computed with (from settings).
    fold_tab: usize,
    /// Cached hidden-line map: (revision, folds, tab width, map).
    fold_cache: Option<(text3_core::Revision, Vec<usize>, usize, FoldMap)>,
    /// Syntax fold ranges for a revision (see [`Self::set_syntax_folds`]);
    /// indentation folding applies when absent or stale.
    syntax_folds: Option<(text3_core::Revision, Vec<std::ops::Range<usize>>)>,
    /// `syntax_folds` are those last given to [`Self::set_syntax_folds`],
    /// carried through edits without moving (see
    /// [`Self::syntax_folds_unchanged`]).
    syntax_folds_as_set: bool,
    /// `(from, to)`: every edit from revision `from` to `to`, the current
    /// one when `to` is, kept every line where it was (typing within a
    /// line), so folds found for any of them are this revision's
    /// (`syntax_folds_current`).
    lines_kept: Option<(text3_core::Revision, text3_core::Revision)>,
    /// Closing characters put in while typing (#1132).
    pub(crate) closers: crate::pairs::Closers,
    /// The bound file is not on disk, as last seen.
    missing: bool,
    /// See [`Self::take_refusal`].
    refusal: Option<Refusal>,
    /// What bracket searches may still look at in the running macro
    /// playback (#1196).
    playback_brackets: Option<usize>,
    /// Reloads that may still be undone or redone (#1190).
    reloads: Vec<ReloadStep>,
    /// A reload was undone and the file not saved since: the version before
    /// it, kept from being saved over the other program's by itself.
    held: Option<Fingerprint>,
    /// The file on disk is there but holds something else that was not
    /// taken: this buffer may have the only copy of its text (#1190).
    only_copy: bool,
    /// What the last save replaced and wrote, for local history, until
    /// [`Self::take_saved_bytes`].
    saved_bytes: Option<SavedBytes>,
    /// Where a save keeps the old contents when it cannot do so next to
    /// the file (#1236).
    backups: Option<PathBuf>,
    /// What a buffer without a file is called, when not "Untitled".
    untitled_name: Option<String>,
    /// The undo depth at which text brought back from an earlier run was put
    /// over a file that is not what it was based on; `None` once the buffer
    /// is given something else.
    recovered: Option<usize>,
}

/// One view's Vim layer (#959): the key machine, and in Visual mode what it
/// selected. It belongs to the view, as two panes may show one editor.
#[derive(Debug, Default)]
pub struct VimLayer {
    pub vim: text3_core::vim::Vim,
    /// `Some` exactly in the Visual modes.
    visual: Option<VimVisual>,
    /// The revision the layer's last key left in Insert mode.
    insert: Option<text3_core::Revision>,
    /// An edit made for the next key, at this undo mark: one step with it.
    joined: Option<usize>,
    /// The undo mark of a Visual `c` on several selections (#1192): what
    /// is typed until Insert mode ends is one step with its delete.
    changed_every: Option<usize>,
    /// While a macro is recorded (#1290), what its last key left: anything
    /// else there at the next key was not done by a key.
    recorded: Option<(text3_core::Revision, usize, usize, usize)>,
}

/// The layer's own anchor and head, whose head character the real
/// selection includes.
#[derive(Debug, Clone, Copy)]
struct VimVisual {
    anchor: usize,
    head: usize,
    line: bool,
    /// The real selection (anchor, head), the number of carets and the
    /// revision this belongs to. Anything else means that something other
    /// than the layer changed the selection or the text.
    real: (usize, usize),
    carets: usize,
    revision: text3_core::Revision,
}

impl VimVisual {
    /// The real selection (anchor, head): inclusive of the head character
    /// in either direction, or whole lines with their breaks.
    fn selection(&self, rope: &ropey::Rope) -> (usize, usize) {
        use text3_core::vim::char_end;
        let len = rope.len_chars();
        let (a, h) = (self.anchor.min(len), self.head.min(len));
        if self.line {
            let lo = rope.line_to_char(rope.char_to_line(a.min(h)));
            let hi_line = rope.char_to_line(a.max(h));
            let hi = rope.line_to_char((hi_line + 1).min(rope.len_lines()));
            if h >= a { (lo, hi) } else { (hi, lo) }
        } else if h >= a {
            (a, char_end(rope, h))
        } else {
            (char_end(rope, a), h)
        }
    }
}

/// How long a Vim macro may run, and how much text it may add, before it is
/// ended: a macro can call itself, or double the text each time.
const MACRO_TIME: std::time::Duration = std::time::Duration::from_secs(2);
const MACRO_BYTES: usize = text3_core::vim::MAX_PRODUCED;
/// Macros waiting for the one they called.
const MACRO_DEPTH: usize = 10_000;

/// What [`Editor::vim_key`] learned from the Vim layer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VimKey {
    /// The key was the layer's; false: handle it as usual.
    pub handled: bool,
    /// A count would have produced too much text and was refused.
    pub too_large: bool,
    /// A search or command-line request for the shell (#960).
    pub request: Option<text3_core::vim::Request>,
    /// What to say about a macro.
    pub notice: Option<text3_core::vim::Notice>,
    failed: bool,
    play: Option<text3_core::vim::Play>,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    pub fn new() -> Self {
        Self {
            doc: Document::new(),
            sels: Selections::single(Selection::cursor(0)),
            file: None,
            untitled_encoding: TextEncoding::Utf8,
            newline: platform_newline(),
            goal: None,
            macro_rec: None,
            line_ending_cache: Default::default(),
            folds: Vec::new(),
            fold_tab: 4,
            fold_cache: None,
            syntax_folds: None,
            syntax_folds_as_set: false,
            lines_kept: None,
            missing: false,
            refusal: None,
            playback_brackets: None,
            reloads: Vec::new(),
            held: None,
            only_copy: false,
            saved_bytes: None,
            backups: None,
            untitled_name: None,
            recovered: None,
            closers: Default::default(),
        }
    }

    /// Rebuild a buffer from a recovery snapshot; see [`Self::restore_checked`].
    pub fn restore(snapshot: &text3_io::recovery::Snapshot) -> Self {
        Self::restore_checked(snapshot).0
    }

    /// Rebuild a buffer from a recovery snapshot. If its file still loads
    /// (in the snapshot's encoding where possible), the recovered text is
    /// applied as one undoable edit on top of the disk version, so Undo
    /// shows what is on disk. If the file changed since the edits were made
    /// (the snapshot records the disk state they were based on), the buffer
    /// keeps that old state as its expectation, so Save reports a conflict
    /// instead of replacing the other program's changes. A missing or
    /// unreadable file keeps its path; nothing on disk is touched here.
    pub fn restore_checked(snapshot: &text3_io::recovery::Snapshot) -> (Self, Restored) {
        let mut state = Restored::Applied;
        let mut ed = match snapshot.path.as_deref() {
            None => Self::new(),
            Some(p) => match Self::open_as(p, snapshot.encoding).or_else(|_| Self::open(p)) {
                Ok(mut ed) => {
                    if let (Some(base), Some(f)) = (&snapshot.base, ed.file.as_mut())
                        && !base.same_content(&f.fingerprint)
                    {
                        f.fingerprint = base.clone();
                        state = Restored::ChangedOnDisk;
                    }
                    ed
                }
                Err(e) => {
                    let gone = matches!(&e, LoadError::Io { source, .. }
                        if source.kind() == std::io::ErrorKind::NotFound);
                    state = if gone {
                        Restored::Missing
                    } else {
                        Restored::ChangedOnDisk
                    };
                    let mut ed = Self::new();
                    ed.missing = gone;
                    ed.file = Some(FileBinding {
                        path: p.to_owned(),
                        encoding: snapshot.encoding,
                        // Matches no file, so a save never replaces one
                        // without asking.
                        fingerprint: snapshot
                            .base
                            .clone()
                            .unwrap_or_else(|| Fingerprint::from_parts(u64::MAX, None, 0)),
                    });
                    ed
                }
            },
        };
        ed.untitled_encoding = snapshot.encoding;
        if ed.document().text() != snapshot.text {
            ed.execute(Command::SelectAll);
            ed.execute(Command::Insert(snapshot.text.clone()));
            ed.newline = preferred_newline(&snapshot.text);
            if snapshot.path.is_some() && state != Restored::Applied {
                ed.recovered = Some(ed.doc.undo_mark());
            }
        }
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        (ed, state)
    }

    /// The text is still, if edited on, the one brought back from an earlier
    /// run for a file that had since changed or gone: after a save cut short,
    /// the user's newer text (#1245).
    pub fn holds_recovered_text(&self) -> bool {
        self.recovered.is_some()
    }

    /// The file was not found on disk when this buffer was restored (and
    /// has not been saved since).
    pub fn is_missing(&self) -> bool {
        self.missing
    }

    /// The bound file was renamed or moved to `path` (folder sidebar,
    /// #928). The text, undo history and unsaved changes stay; the file
    /// on disk is the same, so what it looked like when loaded still
    /// applies and the next save checks against it as before.
    pub fn retarget(&mut self, path: PathBuf) {
        if let Some(f) = &mut self.file {
            f.path = path;
        }
    }

    /// The bound file was moved to the trash: this buffer keeps its text
    /// and path, and saving creates the file again (never replacing one
    /// that appeared since), as for a file missing at restore.
    pub fn mark_missing(&mut self) {
        if self.file.is_some() {
            self.missing = true;
        }
    }

    /// Text that closing would lose: unsaved changes, or all of it when
    /// the file is gone (#1190).
    pub fn has_unkept_text(&self) -> bool {
        self.doc.is_dirty() || ((self.missing || self.only_copy) && self.doc.len_chars() > 0)
    }

    /// The file holds the bytes this buffer was read from or saved as,
    /// perhaps with a new time; also when it had been gone.
    pub fn found(&mut self, fingerprint: Fingerprint) {
        self.missing = false;
        self.only_copy = false;
        if let Some(f) = &mut self.file
            && f.fingerprint.same_content(&fingerprint)
        {
            f.fingerprint = fingerprint;
        }
    }

    /// The file is there again, whatever it holds.
    pub fn found_changed(&mut self) {
        self.missing = false;
    }

    /// The file holds something else, which this buffer does not take.
    pub fn found_not_taken(&mut self) {
        self.missing = false;
        self.only_copy = true;
    }

    /// An undone [`Self::reload`] that no Save has followed: saving by
    /// itself would replace the other program's version.
    pub fn reload_undone(&self) -> bool {
        self.held.is_some()
    }

    /// The state on disk a recovery snapshot says its text is based on:
    /// after an undone reload the one before it, so a restored tab asks
    /// before replacing the other program's version.
    pub fn recovery_base(&self) -> Option<Fingerprint> {
        self.held
            .clone()
            .or_else(|| self.file.as_ref().map(|f| f.fingerprint.clone()))
    }

    /// Take the file's text, one undo step that leaves the buffer saved.
    /// Carets and folds stay on their text where it is still there, else
    /// on their line and column. `None` (nothing done) without a file or
    /// while read-only; `Some(None)` when neither text nor encoding
    /// differs.
    pub fn reload(&mut self, reload: Reload) -> Option<Option<MovedLines>> {
        let file = self.file.as_ref()?;
        if self.doc.is_read_only() {
            return None;
        }
        let encoding = file.encoding;
        // Of a version held back, the state on disk before it.
        let base = self.recovery_base()?;
        self.missing = false;
        self.only_copy = false;
        self.recovered = None;
        if reload.change.is_none() && reload.encoding == encoding {
            self.doc.mark_saved();
            self.held = None;
            if let Some(f) = &mut self.file {
                f.fingerprint = reload.fingerprint;
            }
            return Some(None);
        }
        let before = self.doc.rope().clone();
        let range = reload
            .change
            .as_ref()
            .map_or(0..0, |c| c.range.start..c.range.end);
        let same_text = reload.change.is_none();
        let tx = reload
            .change
            .map_or_else(Transaction::new, Transaction::single);
        let was = self.newline;
        self.doc.apply_step(&tx).ok()?;
        self.doc.keep_apart();
        self.doc.mark_saved();
        self.held = None;
        let rope = self.doc.rope();
        let grown = rope.len_chars() as isize - before.len_chars() as isize;
        let by = rope.len_lines() as isize - before.len_lines() as isize;
        let moved = |at: usize| {
            if same_text || (at <= range.start && at < range.end) {
                at
            } else if at >= range.end {
                at.saturating_add_signed(grown)
            } else {
                let line = before.char_to_line(at);
                let col = at - before.line_to_char(line);
                let line = line.min(rope.len_lines() - 1);
                let end = sel::line_content_end(rope, line);
                snap(rope, (rope.line_to_char(line) + col).min(end))
            }
        };
        let primary = self.sels.primary();
        let items: Vec<Selection> = self
            .sels
            .iter()
            .map(|s| Selection::new(moved(s.anchor), moved(s.head)))
            .collect();
        let at = self.sels.iter().position(|s| *s == primary).unwrap_or(0);
        let end_line = before.char_to_line(range.end);
        let lines = MovedLines {
            from: if same_text {
                usize::MAX
            } else {
                end_line + usize::from(before.line_to_char(end_line) < range.end)
            },
            by,
        };
        let folds: Vec<usize> = self
            .folds
            .iter()
            .map(|&p| before.char_to_line(p.min(before.len_chars())))
            .collect();
        let mut folds: Vec<usize> = lines
            .apply(&folds)
            .into_iter()
            .map(|l| rope.line_to_char(l.min(rope.len_lines() - 1)))
            .collect();
        folds.dedup();
        self.sels = Selections::new(items, at, rope.len_chars());
        self.goal = None;
        self.folds = folds;
        self.syntax_folds = None;
        self.syntax_folds_as_set = false;
        self.fold_cache = None;
        self.lines_kept = None;
        self.newline = preferred_newline_rope(self.doc.rope());
        if let Some(f) = &mut self.file {
            f.encoding = reload.encoding;
            f.fingerprint = reload.fingerprint;
        }
        self.untitled_encoding = reload.encoding;
        if let Some(edit) = self.doc.last_edit() {
            // Those gone from the history are forgotten.
            let doc = &self.doc;
            self.reloads.retain(|r| doc.is_applied(r.edit).is_some());
            self.reloads.push(ReloadStep {
                edit,
                applied: true,
                before: (encoding, was, base),
                after: (reload.encoding, self.newline),
            });
        }
        self.unfold_around_caret();
        Some(Some(lines))
    }

    /// After Undo or Redo: a reload stepped over takes its encoding and
    /// line break along.
    fn follow_reloads(&mut self) {
        let mut changed = false;
        for step in &mut self.reloads {
            let Some(applied) = self.doc.is_applied(step.edit) else {
                continue;
            };
            if applied == step.applied {
                continue;
            }
            step.applied = applied;
            let (encoding, newline) = if applied {
                step.after
            } else {
                (step.before.0, step.before.1)
            };
            self.newline = newline;
            self.untitled_encoding = encoding;
            if let Some(f) = &mut self.file {
                f.encoding = encoding;
            }
            changed = true;
        }
        if changed {
            // Held while any reload stays undone.
            let doc = &self.doc;
            self.held = self
                .reloads
                .iter()
                .find(|r| !r.applied && doc.is_applied(r.edit) == Some(false))
                .map(|r| r.before.2.clone());
        }
    }

    /// Set the primary selection (char indices, clamped to the text).
    pub fn set_selection(&mut self, anchor: usize, head: usize) {
        let len = self.doc.len_chars();
        self.goal = None;
        self.sels = Selections::single(Selection::new(anchor.min(len), head.min(len)));
    }

    /// Open a file. The rope is built while the file is read, so the text
    /// is never held twice (#220). Its line-ending style is found in the
    /// same pass, while each piece is still in the cache, instead of in
    /// the first frame's status bar over the whole rope (#312).
    pub fn open(path: &Path) -> Result<Self, LoadError> {
        let mut builder = ropey::RopeBuilder::new();
        let mut endings = text3_core::LineEndingCounter::default();
        let info = text3_io::load_into(path, &mut |s| {
            endings.feed(s);
            builder.append(s);
        })?;
        let editor = Self::from_rope(path, builder.finish(), info.encoding, info.fingerprint);
        // The breaks counted while reading (#762 review): the first edit
        // then counts only its lines too.
        let counts = endings.finish();
        let rev = editor.doc.revision();
        editor.line_ending_cache.replace(LineEndingCache {
            style: Some((rev, counts.style())),
            counts: Some((rev, counts, editor.doc.rope().clone())),
        });
        Ok(editor)
    }

    /// Open with an encoding the user chose.
    pub fn open_as(path: &Path, encoding: TextEncoding) -> Result<Self, LoadError> {
        let loaded = text3_io::load_as(path, encoding)?;
        let rope = ropey::Rope::from_str(&loaded.text);
        drop(loaded.text);
        Ok(Self::from_rope(
            path,
            rope,
            loaded.encoding,
            loaded.fingerprint,
        ))
    }

    fn from_rope(
        path: &Path,
        rope: ropey::Rope,
        encoding: TextEncoding,
        fingerprint: Fingerprint,
    ) -> Self {
        Self {
            newline: preferred_newline_rope(&rope),
            goal: None,
            macro_rec: None,
            line_ending_cache: Default::default(),
            folds: Vec::new(),
            fold_tab: 4,
            fold_cache: None,
            syntax_folds: None,
            syntax_folds_as_set: false,
            lines_kept: None,
            missing: false,
            refusal: None,
            playback_brackets: None,
            reloads: Vec::new(),
            held: None,
            only_copy: false,
            saved_bytes: None,
            backups: None,
            untitled_name: None,
            recovered: None,
            closers: Default::default(),
            doc: Document::from_saved_rope(rope),
            sels: Selections::single(Selection::cursor(0)),
            untitled_encoding: encoding,
            file: Some(FileBinding {
                path: path.to_owned(),
                encoding,
                fingerprint,
            }),
        }
    }

    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// Take no edits, undo or redo until set back
    /// ([`Document::set_read_only`]); moving the caret, selecting and
    /// copying still work.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.doc.set_read_only(read_only);
    }

    pub fn selections(&self) -> &Selections {
        &self.sels
    }

    /// Goal columns for vertical moves, one per selection in order: the
    /// ones kept from the last Up/Down/Page move, else the current columns.
    pub fn goal_columns(&self) -> Vec<usize> {
        self.goal
            .clone()
            .filter(|g| g.len() == self.sels.len())
            .unwrap_or_else(|| sel::columns(self.doc.rope(), &self.sels))
    }

    /// Keep `goals` (one per selection) for the next vertical move, after a
    /// view moved the carets itself. Ignored when carets merged meanwhile.
    pub fn set_goal_columns(&mut self, goals: Vec<usize>) {
        self.goal = (goals.len() == self.sels.len()).then_some(goals);
    }

    pub fn file(&self) -> Option<&FileBinding> {
        self.file.as_ref()
    }

    pub fn encoding(&self) -> TextEncoding {
        self.file
            .as_ref()
            .map_or(self.untitled_encoding, |f| f.encoding)
    }

    /// The document's line-ending style, cached per revision (the status
    /// bar asks every frame). After an edit only the lines it changed are
    /// counted again (#752): scanning the whole text, linear in its size
    /// (0.39 ms for 10 MB on an Apple M5), sat in the frame of every key
    /// once the status bar was drawn after the editor (#748). The breaks
    /// are counted while a file is read, so its first edit counts only its
    /// lines too. A text not read from a file, a change of more than
    /// [`LINE_ENDING_INLINE_BYTES`] and an edit the document's log no
    /// longer holds count the whole text once: 0.55 ms for 10 MB, against
    /// the 0.39 ms scan before.
    pub fn line_ending(&self) -> LineEnding {
        let rev = self.doc.revision();
        let mut cache = self.line_ending_cache.borrow_mut();
        let detected = match cache.style {
            Some((r, le)) if r == rev => le,
            _ => {
                let rope = self.doc.rope();
                let counts = cache
                    .counts
                    .as_ref()
                    .and_then(|(r, counts, before)| {
                        // A cheap bound first, as for the word count: a
                        // large paste's edits are not collected.
                        if self.doc.inserted_bytes_since(*r)? > LINE_ENDING_INLINE_BYTES {
                            return None;
                        }
                        let edits = self.doc.edits_since(*r)?;
                        let changed = text3_core::stats::changed_lines(
                            before,
                            rope,
                            &edits,
                            LINE_ENDING_INLINE_BYTES,
                        )?;
                        Some(counts.update(before, rope, &changed))
                    })
                    .unwrap_or_else(|| LineEndingCounts::of(rope.slice(..)));
                let le = counts.style();
                *cache = LineEndingCache {
                    style: Some((rev, le)),
                    counts: Some((rev, counts, rope.clone())),
                };
                le
            }
        };
        or_default(detected, self.newline)
    }

    /// File name for titles and dialogs; `None` for an untitled buffer
    /// that was given no name.
    pub fn file_name(&self) -> Option<String> {
        match &self.file {
            Some(f) => f.path.file_name().map(|n| n.to_string_lossy().into_owned()),
            None => self.untitled_name.clone(),
        }
    }

    /// Call a buffer without a file `name`: its title, and what Save As
    /// suggests. Not kept over a restart.
    pub fn set_untitled_name(&mut self, name: String) {
        self.untitled_name = Some(name);
    }

    /// The line break to insert: the document's first existing break, so
    /// edits never mix conventions; the file's or platform's default when
    /// the document has none.
    fn newline(&self) -> &'static str {
        let rope = self.doc.rope();
        if rope.len_lines() < 2 {
            return self.newline;
        }
        let end = sel::line_content_end(rope, 0);
        let brk: String = rope.slice(end..rope.line_to_char(1)).into();
        match brk.as_str() {
            "\r\n" => "\r\n",
            "\r" => "\r",
            "\n" => "\n",
            _ => self.newline,
        }
    }

    /// Why the last command changed nothing, once.
    pub fn take_refusal(&mut self) -> Option<Refusal> {
        self.refusal.take()
    }

    /// Run a command. Returns text for the clipboard (Cut) if any.
    pub fn execute(&mut self, cmd: Command) -> Option<String> {
        // With nothing selected, Skip first selects the word like Select Next.
        let cmd = if cmd == Command::SkipOccurrence && self.sels.primary().range().is_empty() {
            Command::SelectNextOccurrence
        } else {
            cmd
        };
        if let Some(rec) = &mut self.macro_rec
            && cmd.is_recordable()
        {
            rec.push(cmd.clone());
        }
        self.refusal = None;
        let goal = self.goal.take();
        let rope = self.doc.rope();
        let (tx, next): (Option<Transaction>, Selections) = match cmd {
            Command::Insert(text) => {
                let (tx, s) = sel::insert(&self.sels, &text);
                (Some(tx), s)
            }
            Command::PasteLines(text) => {
                let (tx, s) = lines::paste_lines(rope, &self.sels, &text, self.newline());
                (Some(tx), s)
            }
            Command::Pair(open, close) => {
                let (tx, s) = sel::surround(&self.sels, open, close);
                (Some(tx), s)
            }
            Command::NewLine => {
                let (tx, s) = sel::newline_indented(rope, &self.sels, self.newline());
                (Some(tx), s)
            }
            Command::Backspace => {
                let (tx, s) = sel::delete_backward(rope, &self.sels);
                (Some(tx), s)
            }
            Command::Delete => {
                let (tx, s) = sel::delete_forward(rope, &self.sels);
                (Some(tx), s)
            }
            Command::Cut => {
                if self.copy_is_linewise() {
                    let text = lines::copied_lines(rope, &self.sels)?;
                    let (tx, s) = lines::cut_lines(rope, &self.sels);
                    self.commit(tx, s);
                    return Some(text);
                }
                let text = sel::selected_text(rope, &self.sels);
                if text.is_empty() {
                    return None;
                }
                let (tx, s) = sel::insert(&self.sels, "");
                self.commit(tx, s);
                return Some(text);
            }
            Command::WordLeft { extend } => (None, sel::move_word(rope, &self.sels, false, extend)),
            Command::WordRight { extend } => (None, sel::move_word(rope, &self.sels, true, extend)),
            Command::DeleteWordBackward => {
                let (tx, s) = sel::delete_word(rope, &self.sels, false);
                (Some(tx), s)
            }
            Command::DeleteWordForward => {
                let (tx, s) = sel::delete_word(rope, &self.sels, true);
                (Some(tx), s)
            }
            Command::Left { extend } => {
                (None, sel::move_horizontal(rope, &self.sels, false, extend))
            }
            Command::Right { extend } => {
                (None, sel::move_horizontal(rope, &self.sels, true, extend))
            }
            Command::Up { extend } | Command::Down { extend } => {
                let goals = goal
                    .filter(|g| g.len() == self.sels.len())
                    .unwrap_or_else(|| sel::columns(rope, &self.sels));
                let down = matches!(cmd, Command::Down { .. });
                let next = sel::move_vertical_to(rope, &self.sels, down, extend, &goals);
                self.goal = Some(goals);
                (None, next)
            }
            Command::Page {
                down,
                extend,
                lines,
            } => {
                let goals = goal
                    .filter(|g| g.len() == self.sels.len())
                    .unwrap_or_else(|| sel::columns(rope, &self.sels));
                let next = sel::move_vertical_by(rope, &self.sels, down, extend, &goals, lines);
                self.goal = Some(goals);
                (None, next)
            }
            Command::DocumentStart { extend } | Command::DocumentEnd { extend } => {
                let at = if matches!(cmd, Command::DocumentEnd { .. }) {
                    rope.len_chars()
                } else {
                    0
                };
                let anchor = if extend {
                    self.sels.primary().anchor
                } else {
                    at
                };
                (None, Selections::single(Selection::new(anchor, at)))
            }
            Command::DeleteLine => {
                let (tx, s) = lines::delete_lines(rope, &self.sels);
                (Some(tx), s)
            }
            Command::DuplicateLine => {
                let (tx, s) = lines::duplicate_lines(rope, &self.sels, self.newline());
                (Some(tx), s)
            }
            Command::JoinLines => {
                let (tx, s) = lines::join_lines(rope, &self.sels);
                (Some(tx), s)
            }
            Command::MoveLineUp | Command::MoveLineDown => {
                let (tx, s) = lines::move_lines(rope, &self.sels, cmd == Command::MoveLineDown);
                (Some(tx), s)
            }
            Command::LineStart { extend } => {
                (None, sel::move_line_edge(rope, &self.sels, false, extend))
            }
            Command::LineHome { extend } => (None, sel::move_line_home(rope, &self.sels, extend)),
            Command::LineEnd { extend } => {
                (None, sel::move_line_edge(rope, &self.sels, true, extend))
            }
            Command::SelectAll => (None, sel::select_all(rope)),
            Command::PlaceCaret { at, extend } => {
                let at = snap(rope, at);
                let s = if extend {
                    Selection::new(self.sels.primary().anchor, at)
                } else {
                    Selection::cursor(at)
                };
                (None, Selections::single(s))
            }
            Command::AddCaret { at } => {
                let at = snap(rope, at);
                let mut items: Vec<Selection> = self.sels.iter().copied().collect();
                let hit = items
                    .iter()
                    .position(|s| s.range().contains(&at) || s.head == at);
                match hit {
                    Some(i) if items.len() > 1 => {
                        items.remove(i);
                        let p = items.len() - 1;
                        (None, Selections::new(items, p, rope.len_chars()))
                    }
                    Some(_) => return None,
                    None => {
                        items.push(Selection::cursor(at));
                        let p = items.len() - 1;
                        (None, Selections::new(items, p, rope.len_chars()))
                    }
                }
            }
            Command::AddCaretVertical { down } => {
                let items: Vec<Selection> = self.sels.iter().copied().collect();
                let line_of = |s: &Selection| rope.char_to_line(s.head);
                let edge = if down {
                    items.iter().max_by_key(|s| line_of(s))
                } else {
                    items.iter().min_by_key(|s| line_of(s))
                };
                let edge = edge.copied()?;
                let line = line_of(&edge);
                // Repeated presses keep the first column (like Up/Down).
                let col = match goal.as_deref() {
                    Some(&[c]) => c,
                    _ => edge.head - rope.line_to_char(line),
                };
                self.goal = Some(vec![col]);
                let target = if down {
                    (line + 1 < rope.len_lines()).then_some(line + 1)
                } else {
                    line.checked_sub(1)
                };
                let t = target?;
                let start = rope.line_to_char(t);
                let at = snap(rope, (start + col).min(sel::line_content_end(rope, t)));
                let mut items = items;
                items.push(Selection::cursor(at));
                let p = items.len() - 1;
                (None, Selections::new(items, p, rope.len_chars()))
            }
            Command::SetSelections(pairs) => {
                let len = rope.len_chars();
                let items: Vec<Selection> = pairs
                    .into_iter()
                    .map(|(a, h)| Selection::new(snap(rope, a.min(len)), snap(rope, h.min(len))))
                    .collect();
                let p = items.len().saturating_sub(1);
                (None, Selections::new(items, p, len))
            }
            Command::SingleSelection => (None, Selections::single(self.sels.primary())),
            Command::IndentLines(indent) => {
                let (tx, s) = lines::indent_lines(rope, &self.sels, &indent);
                (Some(tx), s)
            }
            Command::OutdentLines(tab) => {
                let (tx, s) = lines::outdent_lines(rope, &self.sels, tab);
                (Some(tx), s)
            }
            Command::ToggleComment(prefix) => {
                let (tx, s) = lines::toggle_comment(rope, &self.sels, &prefix);
                (Some(tx), s)
            }
            Command::Markdown(md) => {
                use text3_core::markdown_edit as me;
                let (tx, s) = match md {
                    MdCmd::Bold => me::toggle_wrap(rope, &self.sels, "**"),
                    MdCmd::Italic => me::toggle_wrap(rope, &self.sels, "*"),
                    MdCmd::Code => me::toggle_wrap(rope, &self.sels, "`"),
                    MdCmd::Link => me::link(rope, &self.sels),
                    MdCmd::Heading => {
                        let level = me::next_heading(rope, &self.sels);
                        me::set_heading(rope, &self.sels, level)
                    }
                    MdCmd::Bullet => me::toggle_lines(rope, &self.sels, me::LineKind::Bullet),
                    MdCmd::Numbered => me::toggle_lines(rope, &self.sels, me::LineKind::Numbered),
                    MdCmd::Task => me::toggle_lines(rope, &self.sels, me::LineKind::Task),
                    MdCmd::Quote => me::toggle_lines(rope, &self.sels, me::LineKind::Quote),
                };
                (Some(tx), s)
            }
            Command::SkipOccurrence => {
                let primary = self.sels.primary();
                let len = rope.len_chars();
                let needle: Vec<char> = rope.slice(primary.range()).chars().collect();
                let n = needle.len();
                let end = primary.range().end;
                let others = |start: usize| {
                    self.sels
                        .iter()
                        .any(|s| *s != primary && s.range().start == start)
                };
                let matches_at = |start: usize| {
                    start + n <= len
                        && rope
                            .slice(start..start + n)
                            .chars()
                            .eq(needle.iter().copied())
                };
                let start = (end..len)
                    .chain(0..primary.range().start)
                    .find(|&s| matches_at(s) && !others(s))?;
                let mut items: Vec<Selection> = self
                    .sels
                    .iter()
                    .copied()
                    .filter(|s| *s != primary)
                    .collect();
                items.push(Selection::new(start, start + n));
                let p = items.len() - 1;
                (None, Selections::new(items, p, len))
            }
            Command::SelectNextOccurrence => {
                let primary = self.sels.primary();
                let len = rope.len_chars();
                if primary.range().is_empty() {
                    let word = word_around(rope, primary.head)?;
                    let mut items: Vec<Selection> = self.sels.iter().copied().collect();
                    let p = items.iter().position(|s| *s == primary).unwrap_or(0);
                    items[p] = Selection::new(word.start, word.end);
                    (None, Selections::new(items, p, len))
                } else {
                    let needle: Vec<char> = rope.slice(primary.range()).chars().collect();
                    let n = needle.len();
                    let last_end = self.sels.iter().map(|s| s.range().end).max().unwrap_or(0);
                    let taken = |start: usize| self.sels.iter().any(|s| s.range().start == start);
                    let matches_at = |start: usize| {
                        start + n <= len
                            && rope.char(start) == needle[0]
                            && rope
                                .slice(start..start + n)
                                .chars()
                                .eq(needle.iter().copied())
                    };
                    // Search forward from the last selection, then wrap.
                    let found = (last_end..len)
                        .chain(0..last_end)
                        .find(|&s| matches_at(s) && !taken(s));
                    let start = found?;
                    let mut items: Vec<Selection> = self.sels.iter().copied().collect();
                    items.push(Selection::new(start, start + n));
                    let p = items.len() - 1;
                    (None, Selections::new(items, p, len))
                }
            }
            Command::SelectAllOccurrences | Command::CursorsAtLineEnds => {
                let primary = self.sels.primary();
                let next = if cmd == Command::CursorsAtLineEnds {
                    sel::line_end_cursors(rope, &self.sels).ok_or(Refusal::TooMany)
                } else if primary.is_empty() {
                    match word_around(rope, primary.head) {
                        Some(w) => sel::all_occurrences(rope, Selection::new(w.start, w.end))
                            .ok_or(Refusal::TooMany),
                        None => Err(Refusal::NoWord),
                    }
                } else {
                    sel::all_occurrences(rope, primary).ok_or(Refusal::TooMany)
                };
                match next {
                    Ok(next) => {
                        self.sels = next;
                        self.unfold_around_selections();
                    }
                    Err(why) => self.refusal = Some(why),
                }
                return None;
            }
            Command::Brackets { select_inside } => {
                let carets: Vec<usize> = self.sels.iter().map(|s| s.head).collect();
                let running = AtomicBool::new(false);
                let mut left = self.playback_brackets.unwrap_or(BRACKET_LIMIT);
                let found = sel::bracket_pairs(rope, &carets, &mut left, &running);
                if let Some(shared) = &mut self.playback_brackets {
                    *shared = left;
                }
                match found {
                    Ok(pairs) => self.select_brackets(&pairs, select_inside),
                    Err(_) => self.refusal = Some(Refusal::NoBracket),
                }
                return None;
            }
            Command::Undo | Command::Redo => {
                let carets = if cmd == Command::Undo {
                    self.doc.undo_carets()
                } else {
                    self.doc.redo_carets()
                };
                self.follow_reloads();
                // Undone past the recovered text: the file's is back.
                let depth = self.doc.undo_mark();
                self.recovered = self.recovered.filter(|at| depth >= *at);
                // No carets: a reload of the encoding alone, text as it was.
                if let Some(c) = carets.filter(|c| !c.is_empty()) {
                    let len = self.doc.len_chars();
                    let list = c.into_iter().map(Selection::cursor).collect();
                    self.sels = Selections::new(list, 0, len);
                    // The undone change is not available to map folds
                    // through; open them rather than fold the wrong lines.
                    self.folds.clear();
                }
                return None;
            }
        };
        match tx {
            Some(tx) => self.commit(tx, next),
            None => self.sels = next,
        }
        self.unfold_around_caret();
        None
    }

    /// The primary selection's char range, or the whole document if the
    /// selection is empty: what a text tool acts on.
    pub fn tool_range(&self) -> std::ops::Range<usize> {
        let r = self.sels.primary().range();
        if r.is_empty() {
            0..self.doc.len_chars()
        } else {
            r
        }
    }

    /// The line ending a text tool puts in: the document's.
    pub fn tool_newline(&self) -> &'static str {
        tool_break(self.line_ending())
    }

    /// What a recipe on `ranges` (as [`Self::recipe_input`] has them)
    /// needs to know of the rest of the document to break lines as
    /// [`Self::tool_newline`] would. Scans the text outside them.
    pub fn line_context(&self, ranges: &[std::ops::Range<usize>]) -> LineContext {
        let rope = self.doc.rope();
        let mut outside = Vec::with_capacity(ranges.len() + 1);
        let mut at = 0;
        for range in ranges {
            outside.push(PieceBreaks::of(rope.slice(at..range.start)));
            at = range.end;
        }
        outside.push(PieceBreaks::of(rope.slice(at..)));
        LineContext {
            outside,
            default: self.newline,
        }
    }

    /// Replace the tool range with `f(text)` as one undoable edit. Returns
    /// whether anything changed. A selection stays selected around the
    /// result; a whole-document change leaves the caret at the start.
    pub fn transform<E>(&mut self, f: impl FnOnce(&str) -> Result<String, E>) -> Result<bool, E> {
        let range = self.tool_range();
        let whole = range.start == 0 && range.end == self.doc.len_chars();
        let before: String = self.doc.rope().slice(range.clone()).into();
        let after = f(&before)?;
        if after == before {
            return Ok(false);
        }
        let len = after.chars().count();
        self.select(range.clone());
        self.execute(Command::Insert(after));
        if whole {
            self.select(0..0);
        } else {
            self.select(range.start..range.start + len);
        }
        Ok(true)
    }

    /// Convert the text of every selection on its own with `f` (Smart
    /// Actions, #926) as one undoable edit; with no selection, the whole
    /// document. Nothing changes unless every selection converts: the
    /// error is the first one and how many selections failed. Returns
    /// whether the text changed. Empty selections among others stay as
    /// they are.
    pub fn convert_each(
        &mut self,
        mut f: impl FnMut(&str) -> Result<String, text3_tools::convert::ConvertError>,
    ) -> Result<bool, (text3_tools::convert::ConvertError, usize)> {
        use text3_tools::convert::{ConvertError, LIMIT};
        if self.doc.is_read_only() {
            return Ok(false);
        }
        let whole = self.sels.iter().all(|s| s.is_empty());
        let ranges: Vec<std::ops::Range<usize>> = if whole {
            std::iter::once(0..self.doc.len_chars()).collect()
        } else {
            self.sels.iter().map(|s| s.range()).collect()
        };
        // A chars-to-bytes bound first, so a huge selection is not copied.
        let big = ranges.iter().map(|r| r.len()).sum::<usize>() > LIMIT;
        let before: Vec<String> = if big {
            Vec::new()
        } else {
            ranges
                .iter()
                .map(|r| self.doc.rope().slice(r.clone()).into())
                .collect()
        };
        if big || before.iter().map(String::len).sum::<usize>() > LIMIT {
            return Err((ConvertError::TooLarge, 1));
        }
        let mut after = Vec::with_capacity(before.len());
        let (mut failed, mut first) = (0, None);
        for text in &before {
            if text.is_empty() {
                after.push(String::new());
                continue;
            }
            match f(text) {
                Ok(t) => after.push(t),
                Err(e) => {
                    failed += 1;
                    first.get_or_insert(e);
                }
            }
        }
        if let Some(e) = first {
            return Err((e, failed));
        }
        if after == before {
            return Ok(false);
        }
        self.apply_each(&ranges, whole, after);
        Ok(true)
    }

    /// Put the names in every selection in a case style (#1134) as one
    /// undoable edit, the results selected. With nothing selected, the
    /// word at each caret, never the whole document. Returns whether the
    /// text changed.
    pub fn change_case(&mut self, style: text3_tools::case::Style) -> bool {
        if self.doc.is_read_only() {
            return false;
        }
        let at_carets = self.sels.iter().all(|s| s.is_empty());
        let mut ranges: Vec<std::ops::Range<usize>> = if at_carets {
            self.sels.iter().map(|s| self.name_at(s.head)).collect()
        } else {
            self.sels.iter().map(|s| s.range()).collect()
        };
        if at_carets {
            ranges.retain(|r| !r.is_empty());
            ranges.dedup();
        }
        let before: Vec<String> = ranges
            .iter()
            .map(|r| self.doc.rope().slice(r.clone()).into())
            .collect();
        let after: Vec<String> = before
            .iter()
            .map(|t| text3_tools::case::convert(t, style))
            .collect();
        if after == before {
            return false;
        }
        if at_carets {
            let items = ranges.iter().map(|r| Selection::new(r.start, r.end));
            self.sels = Selections::new(items.collect(), 0, self.doc.len_chars());
        }
        self.apply_each(&ranges, false, after);
        true
    }

    /// The letters, digits and `_` around `at`; empty when there are none.
    fn name_at(&self, at: usize) -> std::ops::Range<usize> {
        let rope = self.doc.rope();
        let word = |r: &std::ops::Range<usize>| {
            !r.is_empty() && text3_core::words::is_word_char(rope.char(r.start))
        };
        let after = sel::run_at_char(rope, at);
        if word(&after) {
            return after;
        }
        let before = sel::run_at_char(rope, at.saturating_sub(1));
        if word(&before) && before.end == at {
            before
        } else {
            at..at
        }
    }

    /// What a recipe runs on (#956): every selection on its own, or the
    /// whole document when nothing is selected, the same as
    /// [`Self::convert_each`]. `None` for a read-only document.
    pub fn recipe_input(&self) -> Option<RecipeInput> {
        if self.doc.is_read_only() {
            return None;
        }
        let whole = self.sels.iter().all(|s| s.is_empty());
        let ranges: Vec<std::ops::Range<usize>> = if whole {
            std::iter::once(0..self.doc.len_chars()).collect()
        } else {
            self.sels.iter().map(|s| s.range()).collect()
        };
        let texts = ranges
            .iter()
            .map(|r| self.doc.rope().slice(r.clone()).into())
            .collect();
        Some(RecipeInput {
            ranges,
            texts,
            whole,
            revision: self.doc.revision(),
        })
    }

    /// The selection, when it is the only one and exactly one word.
    pub fn selected_word(&self) -> Option<std::ops::Range<usize>> {
        let r = self.sels.primary().range();
        let rope = self.doc.rope();
        let one = self.sels.len() == 1 && !r.is_empty() && r.len() <= 200;
        (one && sel::is_whole_word(rope, r.clone())).then_some(r)
    }

    /// The first selection that is not empty.
    pub fn first_selected(&self) -> Option<std::ops::Range<usize>> {
        self.sels.iter().map(|s| s.range()).find(|r| !r.is_empty())
    }

    /// The text a recipe's preview runs on (#1030), `range` or the whole
    /// document, and the line endings around it. `None` when it is longer
    /// than `max` bytes: nothing is copied then. Those of a long document
    /// around a selection are not counted, which would read all of it.
    pub fn preview_input(
        &self,
        range: Option<std::ops::Range<usize>>,
        max: usize,
    ) -> Option<(String, LineContext)> {
        let rope = self.doc.rope();
        let range = range.unwrap_or(0..rope.len_chars());
        let text = rope.slice(range.clone());
        if text.len_bytes() > max {
            return None;
        }
        let lines = if rope.len_bytes() <= max {
            self.line_context(&[range])
        } else {
            LineContext {
                outside: Vec::new(),
                default: self.newline,
            }
        };
        Some((text.into(), lines))
    }

    /// Put a recipe's results back as one undoable edit. Returns false and
    /// changes nothing when the text or selection changed since
    /// [`Self::recipe_input`], or the result equals the input.
    pub fn apply_recipe(&mut self, input: &RecipeInput, after: Vec<String>) -> bool {
        let selection_changed = if input.whole {
            self.sels.iter().any(|s| !s.is_empty())
        } else {
            !self
                .sels
                .iter()
                .map(|s| s.range())
                .eq(input.ranges.iter().cloned())
        };
        if self.doc.is_read_only()
            || self.doc.revision() != input.revision
            || selection_changed
            || after.len() != input.ranges.len()
            || after == input.texts
        {
            return false;
        }
        self.apply_each(&input.ranges, input.whole, after);
        true
    }

    /// [`Self::apply_recipe`] for the result of an extension command,
    /// which a macro does not record (#1211).
    #[cfg(feature = "extension-code")]
    pub fn apply_unrecorded(&mut self, input: &RecipeInput, after: Vec<String>) -> bool {
        let recording = self.macro_rec.take();
        let applied = self.apply_recipe(input, after);
        self.macro_rec = recording;
        applied
    }

    /// Replace each range with its text in one edit, keeping the results
    /// selected (the whole document when nothing was selected).
    fn apply_each(
        &mut self,
        ranges: &[std::ops::Range<usize>],
        whole: bool,
        mut after: Vec<String>,
    ) {
        if whole {
            self.select(0..self.doc.len_chars());
            self.execute(Command::Insert(after.remove(0)));
            // The result stays selected, as when a selection is converted.
            self.select(0..self.doc.len_chars());
            return;
        }
        // Selections stay selected around the results.
        let mut shift = 0isize;
        let mut next = Vec::with_capacity(ranges.len());
        for (r, t) in ranges.iter().zip(&after) {
            let start = (r.start as isize + shift) as usize;
            let len = t.chars().count();
            shift += len as isize - r.len() as isize;
            next.push(Selection::new(start, start + len));
        }
        let primary = self
            .sels
            .iter()
            .position(|s| s.range() == self.sels.primary().range())
            .unwrap_or(0);
        self.insert_at_cursors(&after);
        self.sels = Selections::new(next, primary, self.doc.len_chars());
    }

    /// Bring the Vim layer in line with the selection on screen: it may
    /// only act on text that is shown as selected. A selection it did not
    /// make (mouse, Shift and an arrow, Select All) becomes its Visual one;
    /// when its own is gone, Visual mode is over.
    pub fn vim_sync(&self, layer: &mut VimLayer) {
        use text3_core::vim::Mode;
        let visual = matches!(layer.vim.mode(), Mode::Visual | Mode::VisualLine);
        if layer.vim.mode() == Mode::Insert {
            layer.visual = None;
            // Text changed by anything but the layer (typing over a
            // selection, several carets, Paste, Tab, undo): a count and `.`
            // must not repeat only a part of it. Keys that change nothing
            // (arrows, Copy) leave the session alone (#1048).
            let now = self.doc.revision();
            if layer.insert.replace(now).is_some_and(|r| r != now) {
                layer.vim.insert_edited_elsewhere();
            }
            return;
        }
        layer.insert = None;
        let cur = self.sels.primary();
        let (real, carets) = ((cur.anchor, cur.head), self.sels.len());
        let revision = self.doc.revision();
        if visual
            && layer
                .visual
                .is_some_and(|v| (v.real, v.carets, v.revision) == (real, carets, revision))
        {
            return;
        }
        layer.visual = None;
        if cur.anchor != cur.head {
            // An external range can end inside a cluster (including CRLF).
            // Do not turn it into a Visual range: widening it would let the
            // next operator edit characters that are not selected on screen.
            if !self.vim_selection_is_whole() {
                layer.vim.reset();
                return;
            }
            // The layer's head is on the last selected character.
            let (lo, hi) = (cur.anchor.min(cur.head), cur.anchor.max(cur.head));
            let last = text3_core::vim::last_char(self.doc.rope(), lo, hi);
            let (anchor, head) = if cur.head > cur.anchor {
                (lo, last)
            } else {
                (last, lo)
            };
            layer.vim.select(anchor);
            layer.visual = Some(VimVisual {
                anchor,
                head,
                line: false,
                real,
                carets,
                revision,
            });
        } else if visual {
            layer.vim.reset();
        }
    }

    fn vim_selection_is_whole(&self) -> bool {
        let cur = self.sels.primary();
        let rope = self.doc.rope();
        text3_core::grapheme::is_boundary(rope, cur.anchor)
            && text3_core::grapheme::is_boundary(rope, cur.head)
    }

    /// An edit that belongs to the text typed in the Vim layer's Insert
    /// mode (#1132): one undo step with it, and `.` still repeats it. Like
    /// the layer's own edits, macros do not record it.
    pub(crate) fn vim_edit(&mut self, layer: &mut VimLayer, cmd: Command) {
        let rec = self.macro_rec.take();
        let mark = self.doc.undo_mark();
        self.execute(cmd);
        self.macro_rec = rec;
        if !layer.vim.insert_typed() {
            layer.joined = Some(mark);
        } else if mark > 0 {
            self.doc.merge_undo_since(mark - 1);
        }
        layer.insert = Some(self.doc.revision());
    }

    /// One undo step for what was done since `mark`.
    pub(crate) fn merge_undo_since(&mut self, mark: usize) {
        self.doc.merge_undo_since(mark);
    }

    /// Every selection takes the content of the lines it is on; those on
    /// the same line become one.
    fn select_whole_lines(&mut self) {
        use text3_core::vim::line_content;
        let rope = self.doc.rope();
        let at = self.sels.primary().range();
        let primary = self.sels.iter().position(|s| s.range() == at).unwrap_or(0);
        let lines = self
            .sels
            .iter()
            .map(|s| {
                let r = s.range();
                let last = r.end.saturating_sub(1).max(r.start);
                Selection::new(
                    line_content(rope, r.start).start,
                    line_content(rope, last).end,
                )
            })
            .collect();
        self.sels = Selections::new(lines, primary, self.doc.len_chars());
    }

    fn vim_place(&self) -> (text3_core::Revision, usize, usize, usize) {
        let at = self.sels.primary();
        (self.doc.revision(), at.anchor, at.head, self.sels.len())
    }

    /// Feed one typed key to the Vim layer, and play the macro it asks for.
    pub fn vim_key(&mut self, layer: &mut VimLayer, key: text3_core::vim::Key) -> VimKey {
        if layer.recorded.is_some_and(|at| at != self.vim_place()) {
            layer.vim.spoil_recording();
        }
        let mut answer = self.vim_feed(layer, key);
        if let Some(play) = answer.play.take() {
            self.vim_play(layer, play, &mut answer);
        }
        layer.recorded = layer.vim.recording().map(|_| self.vim_place());
        answer
    }

    /// Type a macro's keys (#1290), as one undo step. It ends at the first
    /// command that cannot be carried out, as in Vim: that is how a macro
    /// with a large count stops at the end of the text.
    fn vim_play(&mut self, layer: &mut VimLayer, play: text3_core::vim::Play, answer: &mut VimKey) {
        use text3_core::vim::{Key, Notice, Play};
        let mut mark = self.doc.undo_mark();
        let most = self.doc.rope().len_bytes().saturating_add(MACRO_BYTES);
        let started = std::time::Instant::now();
        layer.vim.set_playing(true);
        // The macros called, each with its next key.
        let mut calls: Vec<(Play, usize)> = vec![(play, 0)];
        let mut ended = false;
        while let Some((play, at)) = calls.last_mut() {
            let Some(&key) = play.keys.get(*at) else {
                // A count left over belongs to nothing.
                layer.vim.reset_pending();
                play.count -= 1;
                *at = 0;
                if play.count == 0 {
                    calls.pop();
                }
                continue;
            };
            *at += 1;
            if *at == play.keys.len() && play.count == 1 {
                // Done with it: a macro that ends by calling itself needs
                // no room.
                calls.pop();
            }
            let r = self.vim_feed(layer, key);
            // A `u` in it can go back past its start: its own edits are
            // those after that.
            mark = mark.min(self.doc.undo_mark());
            answer.too_large |= r.too_large;
            answer.notice = r.notice.or(answer.notice);
            if r.failed || r.request.is_some() {
                ended = true;
            } else if calls.len() > MACRO_DEPTH
                || self.doc.rope().len_bytes() > most
                || started.elapsed() > MACRO_TIME
            {
                answer.notice = Some(Notice::Ended);
                ended = true;
            } else if let Some(play) = r.play {
                calls.push((play, 0));
            }
            if ended {
                break;
            }
        }
        layer.vim.reset_pending();
        if ended {
            // Nothing of it may wait for the next key typed.
            self.vim_feed(layer, Key::esc());
        }
        layer.vim.set_playing(false);
        self.doc.merge_undo_since(mark);
    }

    /// Feed one key to the Vim layer (#959) and apply its answer: edits as
    /// undo steps (`merge` joins an edit into the one before, so a command
    /// or an Insert session is one step), selections, and undo or redo with
    /// the caret from the history. Returns what the layer reported.
    fn vim_feed(&mut self, layer: &mut VimLayer, key: text3_core::vim::Key) -> VimKey {
        use text3_core::vim::{Action, KeyCode};
        self.vim_sync(layer);
        if !self.sels.primary().is_empty() && !self.vim_selection_is_whole() {
            // Keep the exact external selection visible and intact. Escape
            // dismisses it; a Vim edit must wait for a whole-cluster range.
            if key.code == KeyCode::Esc {
                let head = self.sels.primary().head;
                self.set_selection(head, head);
                layer.vim.reset();
                layer.changed_every = None;
            }
            return VimKey {
                handled: true,
                ..VimKey::default()
            };
        }
        // In Visual mode the real head is one past the layer's.
        let caret = layer.visual.map_or(self.sels.primary().head, |v| v.head);
        let vim = &mut layer.vim;
        let nl = self.newline();
        // The layer acts on one selection: with several, Visual `d`, `x`,
        // `c`, `s`, `S`, `C` and `R` act on all of them here (#1192), never
        // on one only.
        let every = self.sels.len() > 1
            && vim.mode() == text3_core::vim::Mode::Visual
            && !vim.awaits_key()
            && !(key.ctrl || key.alt || key.cmd)
            && matches!(
                key.code,
                KeyCode::Char('d' | 'x' | 'c' | 's' | 'S' | 'C' | 'R')
            );
        let mut feed = vim.feed(key, self.doc.rope(), caret, nl);
        if every {
            // The layer keeps its mode and register; the edit is ours.
            feed.actions.clear();
            let mark = self.doc.undo_mark();
            if matches!(key.code, KeyCode::Char('S' | 'C' | 'R')) {
                self.select_whole_lines();
            }
            let (tx, next) = sel::insert(&self.sels, "");
            self.goal = None;
            self.commit(tx, next);
            if vim.mode() == text3_core::vim::Mode::Insert {
                vim.insert_edited_elsewhere();
                layer.changed_every = Some(mark);
            }
        }
        let mut logical = None;
        for action in feed.actions {
            match action {
                Action::Edit { change, merge } => {
                    let mark = self.doc.undo_mark();
                    let end = change.range.start + change.text.chars().count();
                    let tx = Transaction::single(change);
                    self.goal = None;
                    self.commit(tx, Selections::single(Selection::cursor(end)));
                    if merge && mark > 0 {
                        self.doc.merge_undo_since(mark - 1);
                    }
                }
                Action::SetSelection { anchor, head } => {
                    logical = Some((anchor, head));
                    self.set_selection(anchor, head);
                }
                Action::Undo | Action::Redo => {
                    let before = self.doc.revision();
                    self.execute(if action == Action::Undo {
                        Command::Undo
                    } else {
                        Command::Redo
                    });
                    // One caret, at the start of the change (#1047).
                    let edits = self.doc.edits_since(before).unwrap_or_default();
                    if let Some(at) = text3_core::vim::caret_after_history(self.doc.rope(), &edits)
                    {
                        self.set_selection(at, at);
                    }
                }
            }
        }
        if let Some(mark) = layer.joined.take() {
            self.doc.merge_undo_since(mark);
        }
        use text3_core::vim::Mode;
        let mode = vim.mode();
        if mode != Mode::Insert
            && let Some(mark) = layer.changed_every.take()
        {
            self.doc.merge_undo_since(mark);
        }
        layer.insert = (mode == Mode::Insert).then(|| self.doc.revision());
        if matches!(mode, Mode::Visual | Mode::VisualLine) {
            let line = mode == Mode::VisualLine;
            let (anchor, head) = logical
                .or(layer.visual.map(|v| (v.anchor, v.head)))
                .unwrap_or((caret, caret));
            let mut v = VimVisual {
                anchor,
                head,
                line,
                real: (anchor, head),
                carets: 1,
                revision: self.doc.revision(),
            };
            let (a, h) = v.selection(self.doc.rope());
            self.set_selection(a, h);
            let set = self.sels.primary();
            v.real = (set.anchor, set.head);
            layer.visual = Some(v);
        } else {
            layer.visual = None;
        }
        VimKey {
            handled: feed.handled,
            too_large: feed.too_large,
            request: feed.request,
            notice: feed.notice,
            failed: feed.failed,
            play: feed.play,
        }
    }

    /// Replace a char range with `text` as one undoable edit.
    pub fn replace_range(&mut self, range: std::ops::Range<usize>, text: &str) {
        self.select(range);
        self.execute(Command::Insert(text.to_owned()));
    }

    /// Complete the word before every caret (#465): `prefix` (the same at
    /// each caret, as typed) becomes `word`, in `word`'s case, as one
    /// undoable edit; text after the carets stays. A macro records the
    /// inserted text (the rest of the word, or Delete Word Backward and
    /// the word when the case changes), so replaying needs no list.
    /// Nothing changes, and `false` is returned, unless every caret has
    /// exactly `prefix` before it with nothing selected.
    pub fn complete_word(&mut self, prefix: &str, word: &str) -> bool {
        let n = prefix.chars().count();
        let rope = self.doc.rope();
        let fits = n > 0
            && self.sels.iter().all(|s| {
                s.is_empty()
                    && s.head >= n
                    && rope.slice(s.head - n..s.head) == prefix
                    && text3_core::words::start_before(rope, s.head, n) == Some(s.head - n)
            });
        if !fits {
            return false;
        }
        if let Some(rest) = word.strip_prefix(prefix) {
            if rest.is_empty() {
                return false;
            }
            self.execute(Command::Insert(rest.to_owned()));
            return true;
        }
        let primary = self.sels.primary();
        let mut pairs: Vec<(usize, usize)> = self
            .sels
            .iter()
            .filter(|s| **s != primary)
            .map(|s| (s.head - n, s.head))
            .collect();
        pairs.push((primary.head - n, primary.head));
        let rec = self.macro_rec.take();
        self.execute(Command::SetSelections(pairs));
        self.execute(Command::Insert(word.to_owned()));
        self.macro_rec = rec;
        if let Some(r) = &mut self.macro_rec {
            r.push(Command::DeleteWordBackward);
            r.push(Command::Insert(word.to_owned()));
        }
        true
    }

    /// Insert `texts[k]` at the k-th selection in document order, replacing
    /// what it selects, as one undoable edit.
    pub fn insert_at_cursors(&mut self, texts: &[String]) {
        self.goal = None;
        let (tx, next) = sel::insert_each(&self.sels, texts);
        self.commit(tx, next);
    }

    /// Put the caret at 0-based `line`, `col` (clamped to the document
    /// and the line's length).
    pub fn go_to(&mut self, line: usize, col: usize) {
        let rope = self.doc.rope();
        let line = line.min(rope.len_lines().saturating_sub(1));
        let start = rope.line_to_char(line);
        let at = (start + col).min(sel::line_content_end(rope, line));
        self.execute(Command::PlaceCaret { at, extend: false });
    }

    /// Start recording editing commands for a macro.
    pub fn start_recording(&mut self) {
        self.macro_rec = Some(Vec::new());
    }

    pub fn is_recording(&self) -> bool {
        self.macro_rec.is_some()
    }

    /// Stop recording and return the recorded commands.
    pub fn stop_recording(&mut self) -> Vec<Command> {
        self.macro_rec.take().unwrap_or_default()
    }

    /// Run `commands` at the current selections; the edits undo as one
    /// step.
    pub fn play(&mut self, commands: &[Command]) {
        self.play_times(commands, 1);
    }

    /// Play `commands` `times` times as one undo step.
    pub fn play_times(&mut self, commands: &[Command], times: usize) {
        let mark = self.doc.undo_mark();
        let rec = self.macro_rec.take();
        self.playback_brackets = Some(BRACKET_LIMIT);
        'play: for _ in 0..times {
            for c in commands {
                self.execute(c.clone());
                // What follows would act on other cursors than recorded
                // for: stop where they were refused (#1192).
                if self.refusal.is_some() {
                    break 'play;
                }
            }
        }
        self.playback_brackets = None;
        self.macro_rec = rec;
        self.doc.merge_undo_since(mark);
    }

    /// Select `range` as the only selection (e.g. a search match).
    pub fn select(&mut self, range: std::ops::Range<usize>) {
        let len = self.doc.len_chars();
        self.goal = None;
        self.sels = Selections::single(Selection::new(range.start.min(len), range.end.min(len)));
    }

    /// Go to Matching Bracket or Select Inside Brackets (#1196) with pairs
    /// already found: what [`Command::Brackets`] does after its search, for
    /// a search run outside this editor. Recorded in a macro as that
    /// command.
    pub fn apply_bracket_pairs(&mut self, pairs: &[sel::BracketPair], select_inside: bool) {
        if let Some(rec) = &mut self.macro_rec {
            rec.push(Command::Brackets { select_inside });
        }
        self.refusal = None;
        self.goal = None;
        self.select_brackets(pairs, select_inside);
    }

    fn select_brackets(&mut self, pairs: &[sel::BracketPair], select_inside: bool) {
        let rope = self.doc.rope();
        let items = pairs
            .iter()
            .map(|p| {
                if select_inside {
                    // Forward past a combining mark on the opening bracket:
                    // the bracket itself is never selected.
                    let end = snap(rope, p.close);
                    let mut start = p.open + 1;
                    if !text3_core::grapheme::is_boundary(rope, start) {
                        start = text3_core::grapheme::next_boundary(rope, start);
                    }
                    Selection::new(start.min(end), end)
                } else {
                    Selection::cursor(snap(rope, p.to))
                }
            })
            .collect();
        // One pair for each selection, in order: the primary stays primary.
        let primary = self.sels.primary_index();
        self.sels = Selections::new(items, primary, self.doc.len_chars());
        self.unfold_around_selections();
    }

    /// Replace every match in one undoable step; returns how many.
    pub fn replace_all(&mut self, matcher: &text3_core::search::Matcher, with: &str) -> usize {
        if self.doc.is_read_only() {
            return 0;
        }
        let (tx, n) = matcher.replace_all(self.doc.rope(), with);
        self.apply_replacement(&tx);
        n
    }

    /// Apply a prepared replace-all transaction as one undoable step.
    pub fn apply_replacement(&mut self, tx: &Transaction) {
        if tx.is_empty() {
            return;
        }
        let first = tx.caret_positions().first().copied().unwrap_or(0);
        if self.doc.apply(tx).is_ok() {
            self.sels = Selections::single(Selection::cursor(first.min(self.doc.len_chars())));
        }
    }

    /// Replace the primary selection if it is exactly a match. Returns
    /// whether a replacement happened.
    pub fn replace_selected(&mut self, matcher: &text3_core::search::Matcher, with: &str) -> bool {
        let range = self.sels.primary().range();
        if range.is_empty() || self.doc.is_read_only() {
            return false;
        }
        match matcher.replacement_for(self.doc.rope(), range.clone(), with) {
            Some(text) => {
                self.select(range);
                self.execute(Command::Insert(text));
                true
            }
            None => false,
        }
    }

    /// True when Copy/Cut use entire lines rather than selections.
    pub fn copy_is_linewise(&self) -> bool {
        self.sels.iter().all(Selection::is_empty)
    }

    /// Clipboard availability for menu state without materializing line text.
    pub fn can_copy(&self) -> bool {
        if !self.copy_is_linewise() {
            return true;
        }
        let rope = self.doc.rope();
        self.sels
            .iter()
            .any(|s| rope.line_to_char(rope.char_to_line(s.head)) < rope.len_chars())
    }

    /// Text of the current selections, or whole caret lines, for Copy.
    pub fn copy(&self) -> Option<String> {
        if self.copy_is_linewise() {
            return lines::copied_lines(self.doc.rope(), &self.sels);
        }
        self.selected_text()
    }

    /// Selected text only, for actions such as Find that do not use linewise Copy.
    pub fn selected_text(&self) -> Option<String> {
        if self.copy_is_linewise() {
            return None;
        }
        let t = sel::selected_text(self.doc.rope(), &self.sels);
        (!t.is_empty()).then_some(t)
    }

    fn commit(&mut self, tx: Transaction, next: Selections) {
        // Commands build transactions from current selections, which are
        // always within bounds; a failure here is a bug, and the document
        // is left unchanged by `apply` in that case.
        // Cheap: ropes share structure.
        let before = self.doc.rope().clone();
        let was = self.doc.revision();
        if self.doc.apply(&tx).is_ok() {
            self.sels = next;
            let now = self.doc.revision();
            self.lines_kept = if keeps_lines(&before, self.doc.rope(), &tx) {
                match self.lines_kept {
                    Some((from, to)) if to == was => Some((from, now)),
                    _ => Some((was, now)),
                }
            } else {
                Some((now, now))
            };
            if self.syntax_folds.is_some() {
                self.map_syntax_folds(&before, &tx);
            }
            let rope = self.doc.rope();
            let mut folds: Vec<usize> = self
                .folds
                .iter()
                .map(|&p| rope.line_to_char(rope.char_to_line(tx.map_pos(p).min(rope.len_chars()))))
                .collect();
            folds.sort_unstable();
            folds.dedup();
            self.folds = folds;
            self.unfold_around_caret();
        } else {
            // Refused while read-only (quitting, #604); anything else is a bug.
            debug_assert!(
                self.doc.is_read_only(),
                "command produced an invalid transaction"
            );
        }
    }

    /// Use syntax-tree fold ranges computed for `revision` (from
    /// [`text3_language::Highlighter::folds`]: each range starts a fold
    /// on `start` and hides `start + 1..end`). Results for an earlier
    /// revision are taken when every edit since kept every line where it
    /// was (typing faster than the worker, #821), else ignored; `None`
    /// returns to indentation folding.
    pub fn set_syntax_folds(
        &mut self,
        revision: text3_core::Revision,
        folds: Option<Vec<std::ops::Range<usize>>>,
    ) {
        if !self.syntax_folds_current(revision) {
            // The folds held are no longer the latest given.
            self.syntax_folds_as_set = false;
            return;
        }
        match folds {
            Some(f) => {
                self.syntax_folds = Some((self.doc.revision(), f));
                self.syntax_folds_as_set = true;
            }
            None => self.clear_syntax_folds(),
        }
        self.fold_cache = None;
    }

    /// Whether syntax folds found for `revision` are this revision's.
    fn syntax_folds_current(&self, revision: text3_core::Revision) -> bool {
        let now = self.doc.revision();
        revision == now
            || self
                .lines_kept
                .is_some_and(|(from, to)| to == now && (from.0..=to.0).contains(&revision.0))
    }

    /// Whether the folds held are those last given to
    /// [`Self::set_syntax_folds`], carried through the edits since
    /// without moving: the syntax worker then sends no copy of unchanged
    /// folds (#821).
    pub fn syntax_folds_held(&self) -> bool {
        self.syntax_folds_as_set
            && self
                .syntax_folds
                .as_ref()
                .is_some_and(|(r, _)| *r == self.doc.revision())
    }

    /// For syntax folds found for `revision` that equal those last given
    /// to [`Self::set_syntax_folds`] (the syntax worker sends no copy
    /// then, #821): whether nothing is to be done, the folds held being
    /// those ([`Self::syntax_folds_held`]); else they must be given again.
    /// A result that would be ignored there is ignored here too, and the
    /// folds held are then no longer the latest given.
    pub fn syntax_folds_unchanged(&mut self, revision: text3_core::Revision) -> bool {
        if !self.syntax_folds_current(revision) {
            self.syntax_folds_as_set = false;
            return true;
        }
        self.syntax_folds_held()
    }

    /// Fold by indentation (no syntax tree for this buffer).
    pub fn clear_syntax_folds(&mut self) {
        self.syntax_folds_as_set = false;
        if self.syntax_folds.take().is_some() {
            self.fold_cache = None;
        }
    }

    /// Carry syntax folds through an edit until the next parse arrives,
    /// so folded regions do not jump while typing.
    fn map_syntax_folds(&mut self, before: &ropey::Rope, tx: &Transaction) {
        let Some((rev, folds)) = self.syntax_folds.take() else {
            return;
        };
        // Unless the folds come back unmoved below.
        let as_set = std::mem::take(&mut self.syntax_folds_as_set);
        let rope = self.doc.rope();
        // Mapping costs folds × changes; large edits wait for the parse.
        if rev.0 + 1 != self.doc.revision().0 || folds.len() * tx.changes().len() > 1 << 20 {
            return;
        }
        let exact = |line: usize| {
            let at = tx.map_pos(before.line_to_char(line.min(before.len_lines())));
            rope.char_to_line(at.min(rope.len_chars()))
        };
        // One change (typing with one caret): lines above it stay, lines
        // below it move by the change in line count, and only lines it
        // touches are looked up (#435: about 4 rope lookups a fold made a
        // keystroke in 2 MiB of Markdown cost over 10 ms).
        let touched = match tx.changes() {
            [c] => {
                let first = before.char_to_line(c.range.start.min(before.len_chars()));
                let last = before.char_to_line(c.range.end.min(before.len_chars()));
                Some((first, last))
            }
            _ => None,
        };
        let shift = rope.len_lines() as isize - before.len_lines() as isize;
        let map = |line: usize| match touched {
            Some((first, _)) if line < first => line,
            Some((_, last)) if line > last && line < before.len_lines() => {
                line.saturating_add_signed(shift)
            }
            _ => exact(line),
        };
        let count = folds.len();
        let mut moved = false;
        let mut mapped: Vec<std::ops::Range<usize>> = folds
            .into_iter()
            .map(|r| {
                let end = if r.end >= before.len_lines() {
                    rope.len_lines()
                } else {
                    map(r.end)
                };
                let m = map(r.start)..end;
                moved |= m != r;
                m
            })
            .filter(|r| r.end > r.start + 1)
            .collect();
        // Unstable: equal ranges are alike, and it needs no buffer (#821).
        mapped.sort_unstable_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
        mapped.dedup_by_key(|r| r.start);
        self.syntax_folds_as_set = as_set && !moved && mapped.len() == count;
        self.syntax_folds = Some((self.doc.revision(), mapped));
    }

    /// Lines hidden when folding at `line`: from the syntax tree when
    /// available, else by indentation.
    fn fold_range(&self, line: usize, tab: usize) -> Option<std::ops::Range<usize>> {
        match &self.syntax_folds {
            Some((rev, folds)) if *rev == self.doc.revision() => {
                let i = folds.binary_search_by_key(&line, |r| r.start).ok()?;
                Some(line + 1..folds[i].end)
            }
            _ => folding::fold_range(self.doc.rope(), line, tab),
        }
    }

    /// Whether `line` starts a fold (for gutter markers).
    pub fn is_fold_start(&self, line: usize, tab: usize) -> bool {
        match &self.syntax_folds {
            Some((rev, folds)) if *rev == self.doc.revision() => {
                folds.binary_search_by_key(&line, |r| r.start).is_ok()
            }
            _ => folding::is_fold_start(self.doc.rope(), line, tab),
        }
    }

    /// Lines hidden by folds (cached per revision and fold set).
    pub fn fold_map(&mut self, tab: usize) -> &FoldMap {
        self.fold_tab = tab;
        let rev = self.doc.revision();
        let fresh = matches!(&self.fold_cache, Some((r, f, t, _)) if *r == rev && *f == self.folds && *t == tab);
        if !fresh {
            let rope = self.doc.rope();
            let ranges = self
                .folds
                .iter()
                .filter_map(|&p| self.fold_range(rope.char_to_line(p.min(rope.len_chars())), tab))
                .collect();
            self.fold_cache = Some((rev, self.folds.clone(), tab, FoldMap::new(ranges)));
        }
        match &self.fold_cache {
            Some((_, _, _, m)) => m,
            None => unreachable!("cache was just filled"),
        }
    }

    /// [`Self::is_folded`] for the line starting at char `line_start`,
    /// when the caller knows it already (the view's rows, #311).
    pub fn is_folded_at(&self, line_start: usize) -> bool {
        self.folds.contains(&line_start)
    }

    pub fn is_folded(&self, line: usize) -> bool {
        let rope = self.doc.rope();
        // No folds: no lookup (asked for every row drawn, #311).
        !self.folds.is_empty()
            && line < rope.len_lines()
            && self.folds.contains(&rope.line_to_char(line))
    }

    /// Fold or unfold at `line` if it starts a fold. Returns whether
    /// anything changed.
    pub fn toggle_fold(&mut self, line: usize, tab: usize) -> bool {
        self.fold_tab = tab;
        let rope = self.doc.rope();
        if line >= rope.len_lines() {
            return false;
        }
        let at = rope.line_to_char(line);
        if let Some(i) = self.folds.iter().position(|&p| p == at) {
            self.folds.remove(i);
            return true;
        }
        let Some(hidden) = self.fold_range(line, tab) else {
            return false;
        };
        self.folds.push(at);
        self.folds.sort_unstable();
        // Move the caret out of the hidden lines.
        let head_line = rope.char_to_line(self.sels.primary().head);
        if hidden.contains(&head_line) {
            let end = sel::line_content_end(rope, line);
            self.sels = Selections::single(Selection::cursor(end));
        }
        true
    }

    /// Fold the innermost region containing the caret.
    pub fn fold_at_caret(&mut self, tab: usize) -> bool {
        let rope = self.doc.rope();
        let line = rope.char_to_line(self.sels.primary().head);
        let start = (0..=line).rev().find(|&l| {
            l == line && self.is_fold_start(l, tab)
                || self.fold_range(l, tab).is_some_and(|r| r.contains(&line))
        });
        match start {
            Some(l) if !self.is_folded(l) => self.toggle_fold(l, tab),
            _ => false,
        }
    }

    /// Unfold the fold on the caret's line, if any.
    pub fn unfold_at_caret(&mut self) -> bool {
        let rope = self.doc.rope();
        let at = rope.line_to_char(rope.char_to_line(self.sels.primary().head));
        let before = self.folds.len();
        self.folds.retain(|&p| p != at);
        self.folds.len() != before
    }

    pub fn unfold_all(&mut self) -> bool {
        let any = !self.folds.is_empty();
        self.folds.clear();
        any
    }

    /// A caret moving into hidden lines opens the folds around it.
    fn unfold_around_caret(&mut self) {
        if self.folds.is_empty() {
            return;
        }
        let rope = self.doc.rope();
        let head = rope.char_to_line(self.sels.primary().head);
        let tab = self.fold_tab;
        let mut folds = std::mem::take(&mut self.folds);
        folds.retain(|&p| {
            let l = rope.char_to_line(p.min(rope.len_chars()));
            !self.fold_range(l, tab).is_some_and(|r| r.contains(&head))
        });
        self.folds = folds;
    }

    /// Open every fold that hides a line of a selection, so that nothing
    /// is edited out of sight.
    fn unfold_around_selections(&mut self) {
        if self.folds.is_empty() {
            return;
        }
        let rope = self.doc.rope();
        // Sorted and apart, as the selections are.
        let lines: Vec<(usize, usize)> = self
            .sels
            .iter()
            .map(|s| {
                let r = s.range();
                (rope.char_to_line(r.start), rope.char_to_line(r.end))
            })
            .collect();
        let tab = self.fold_tab;
        let mut folds = std::mem::take(&mut self.folds);
        folds.retain(|&p| {
            let l = self.doc.rope().char_to_line(p.min(self.doc.len_chars()));
            !self.fold_range(l, tab).is_some_and(|hidden| {
                let i = lines.partition_point(|&(_, end)| end < hidden.start);
                lines.get(i).is_some_and(|&(start, _)| start < hidden.end)
            })
        });
        self.folds = folds;
    }

    /// The folder for backups during a save (see
    /// [`text3_io::save_replacing`]).
    pub fn set_backups(&mut self, folder: Option<PathBuf>) {
        self.backups = folder;
    }

    pub fn save(&mut self) -> SaveOutcome {
        let Some(file) = &self.file else {
            return SaveOutcome::NeedsPath;
        };
        let (path, enc, fp) = (file.path.clone(), file.encoding, file.fingerprint.clone());
        if self.missing {
            // Deleted while the edits waited: create it again, but report a
            // conflict if a file has appeared there since.
            return self.write(&path, enc, SaveMode::CreateNew);
        }
        self.write(&path, enc, SaveMode::Expect(&fp))
    }

    /// Save the file in a different encoding (explicit conversion). Fails
    /// without writing if a character cannot be represented.
    pub fn save_with_encoding(&mut self, encoding: TextEncoding) -> SaveOutcome {
        let Some(file) = &self.file else {
            self.untitled_encoding = encoding;
            return SaveOutcome::NeedsPath;
        };
        let (path, fp) = (file.path.clone(), file.fingerprint.clone());
        self.write(&path, encoding, SaveMode::Expect(&fp))
    }

    /// Save after the user confirmed overwriting an external change.
    pub fn save_overwrite(&mut self) -> SaveOutcome {
        let Some(file) = &self.file else {
            return SaveOutcome::NeedsPath;
        };
        let (path, enc) = (file.path.clone(), file.encoding);
        self.write(&path, enc, SaveMode::Overwrite)
    }

    /// Save to a path the user chose in a native dialog. The dialog already
    /// asked about replacing an existing file.
    pub fn save_as(&mut self, path: &Path) -> SaveOutcome {
        let enc = self.encoding();
        self.write(path, enc, SaveMode::Overwrite)
    }

    /// The bytes the last successful save replaced and wrote, handed over
    /// once. Local history keeps them, so the version a file had before
    /// the first save is not lost. Each is `None` if absent or larger than
    /// [`text3_io::history::MAX_FILE_BYTES`].
    pub fn take_saved_bytes(&mut self) -> Option<SavedBytes> {
        self.saved_bytes.take()
    }

    fn write(&mut self, path: &Path, encoding: TextEncoding, mode: SaveMode<'_>) -> SaveOutcome {
        match text3_io::save_replacing(
            path,
            &self.doc.text(),
            encoding,
            mode,
            self.backups.as_deref(),
        ) {
            Ok(text3_io::Written {
                fingerprint,
                before,
                after,
            }) => {
                self.doc.mark_saved();
                self.missing = false;
                self.held = None;
                self.only_copy = false;
                // Only what local history would keep outlives the save.
                let fits = |b: &Vec<u8>| b.len() as u64 <= text3_io::history::MAX_FILE_BYTES;
                let saved = SavedBytes {
                    before: before.filter(fits),
                    after: Some(after).filter(fits),
                };
                self.saved_bytes =
                    (saved.before.is_some() || saved.after.is_some()).then_some(saved);
                self.file = Some(FileBinding {
                    path: path.to_owned(),
                    encoding,
                    fingerprint,
                });
                SaveOutcome::Saved
            }
            Err(SaveError::ExternalChange { .. }) => SaveOutcome::Conflict,
            Err(SaveError::ReadOnly { .. }) => SaveOutcome::ReadOnly,
            Err(e) => SaveOutcome::Failed(e),
        }
    }
}

/// Parse a Go to Line target: `line` or `line:column`, both 1-based.
/// Returns 0-based (line, column).
pub fn parse_line_target(s: &str) -> Option<(usize, usize)> {
    let s = s.trim();
    let (l, c) = match s.split_once([':', ',']) {
        Some((l, c)) => (l.trim(), Some(c.trim())),
        None => (s, None),
    };
    let line: usize = l.parse().ok()?;
    let col: usize = match c {
        Some(c) => c.parse().ok()?,
        None => 1,
    };
    Some((line.max(1) - 1, col.max(1) - 1))
}

/// The word at or just before `at`: what Select Next and Select All
/// Occurrences start from.
fn word_around(rope: &ropey::Rope, at: usize) -> Option<std::ops::Range<usize>> {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let (mut a, mut b) = (at, at);
    while a > 0 && is_word(rope.char(a - 1)) {
        a -= 1;
    }
    while b < rope.len_chars() && is_word(rope.char(b)) {
        b += 1;
    }
    (a < b).then_some(a..b)
}

impl Command {
    /// Whether a macro records this command. Pointer placement, undo and
    /// redo are left out: absolute positions and history steps do not
    /// replay meaningfully.
    pub fn is_recordable(&self) -> bool {
        !matches!(
            self,
            Command::PlaceCaret { .. }
                | Command::AddCaret { .. }
                | Command::SetSelections(_)
                | Command::Undo
                | Command::Redo
        )
    }
}

/// Markdown formatting commands (Edit › Markdown).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MdCmd {
    Bold,
    Italic,
    Code,
    Link,
    Heading,
    Bullet,
    Numbered,
    Task,
    Quote,
}

impl MdCmd {
    pub const ALL: [MdCmd; 9] = [
        Self::Bold,
        Self::Italic,
        Self::Code,
        Self::Link,
        Self::Heading,
        Self::Bullet,
        Self::Numbered,
        Self::Task,
        Self::Quote,
    ];

    /// The word in recorded macros.
    pub fn word(self) -> &'static str {
        match self {
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::Code => "code",
            Self::Link => "link",
            Self::Heading => "heading",
            Self::Bullet => "bullet",
            Self::Numbered => "numbered",
            Self::Task => "task",
            Self::Quote => "quote",
        }
    }
}

fn snap(rope: &ropey::Rope, at: usize) -> usize {
    let at = at.min(rope.len_chars());
    if text3_core::grapheme::is_boundary(rope, at) {
        at
    } else {
        text3_core::grapheme::prev_boundary(rope, at)
    }
}

fn platform_newline() -> &'static str {
    if cfg!(windows) { "\r\n" } else { "\n" }
}

/// [`preferred_newline`] without copying the rope: the first line break
/// decides, and a `\r` at the end of a chunk looks at the next byte.
fn preferred_newline_rope(rope: &ropey::Rope) -> &'static str {
    let mut at = 0;
    for chunk in rope.chunks() {
        if let Some(i) = chunk.find(['\n', '\r']) {
            let b = chunk.as_bytes();
            return match b[i] {
                b'\n' => "\n",
                _ if b.get(i + 1).copied().or_else(|| rope.get_byte(at + i + 1)) == Some(b'\n') => {
                    "\r\n"
                }
                _ => "\r",
            };
        }
        at += chunk.len();
    }
    platform_newline()
}

/// New lines follow the file's first line break; files without one use the
/// platform convention.
fn preferred_newline(text: &str) -> &'static str {
    match text.find(['\n', '\r']) {
        Some(i) if text[i..].starts_with("\r\n") => "\r\n",
        Some(i) if text[i..].starts_with('\r') => "\r",
        Some(_) => "\n",
        None => platform_newline(),
    }
}

/// Whether `tx`, which turned `before` into `after`, kept every line
/// where it was: it took and put no line break, and no `\r\n` was split
/// or joined (the line count is the same).
fn keeps_lines(before: &ropey::Rope, after: &ropey::Rope, tx: &Transaction) -> bool {
    let breaks = |c: char| {
        matches!(
            c,
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    };
    before.len_lines() == after.len_lines()
        && tx.changes().iter().all(|c| {
            !c.text.chars().any(breaks)
                && before
                    .get_slice(c.range.clone())
                    .is_some_and(|s| !s.chars().any(breaks))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn case_styles_change_each_selection_or_the_word_at_the_caret() {
        use text3_tools::case::Style;
        let mut ed = Editor::new();
        ed.execute(Command::Insert("total_price = tax_rate;\nnet sum".into()));
        // In the word, at its end; not the whole document.
        ed.select(3..3);
        assert!(ed.change_case(Style::Camel));
        assert_eq!(ed.document().text(), "totalPrice = tax_rate;\nnet sum");
        assert_eq!(ed.selections().primary().range(), 0..10);
        ed.select(21..21);
        assert!(ed.change_case(Style::Constant));
        assert_eq!(ed.document().text(), "totalPrice = TAX_RATE;\nnet sum");
        // Beside no word.
        ed.select(12..12);
        assert!(!ed.change_case(Style::Kebab));
        // Two selections, one undo step, both still selected.
        let two = vec![Selection::new(0, 10), Selection::new(23, 30)];
        ed.sels = Selections::new(two, 0, ed.document().len_chars());
        assert!(ed.change_case(Style::Snake));
        assert_eq!(ed.document().text(), "total_price = TAX_RATE;\nnet_sum");
        let ranges: Vec<_> = ed.selections().iter().map(|s| s.range()).collect();
        assert_eq!(ranges, [0..11, 24..31]);
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "totalPrice = TAX_RATE;\nnet sum");
    }

    #[test]
    fn vim_visual_selects_and_deletes_whole_graphemes_in_both_directions() {
        use text3_core::vim::Key;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clusters.txt");
        fs::write(&path, "e\u{301}🇫🇮👨‍👩‍👧z").unwrap();

        let mut forward = Editor::open(&path).unwrap();
        let mut layer = VimLayer::default();
        forward.vim_key(&mut layer, Key::ch('v'));
        forward.vim_key(&mut layer, Key::ch('l'));
        let selection = forward.selections().primary();
        assert_eq!((selection.anchor, selection.head), (0, 4));
        forward.vim_key(&mut layer, Key::ch('d'));
        assert_eq!(forward.document().text(), "👨‍👩‍👧z");

        let mut backward = Editor::open(&path).unwrap();
        backward.set_selection(4, 4);
        let mut layer = VimLayer::default();
        backward.vim_key(&mut layer, Key::ch('v'));
        backward.vim_key(&mut layer, Key::ch('h'));
        let selection = backward.selections().primary();
        assert_eq!((selection.anchor, selection.head), (9, 2));
        backward.vim_key(&mut layer, Key::ch('d'));
        assert_eq!(backward.document().text(), "e\u{301}z");
    }

    #[test]
    fn vim_external_partial_cluster_selection_cannot_delete_outside_it() {
        use text3_core::vim::{Key, Mode};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("clusters.txt");
        let original = "e\u{301}🇫🇮👨‍👩‍👧z";
        fs::write(&path, original).unwrap();

        for (anchor, head) in [(1, 3), (3, 1)] {
            let mut editor = Editor::open(&path).unwrap();
            editor.set_selection(anchor, head);
            let mut layer = VimLayer::default();
            editor.vim_sync(&mut layer);
            assert_eq!(layer.vim.mode(), Mode::Normal);
            for key in ['d', 'c', 'x'] {
                assert!(editor.vim_key(&mut layer, Key::ch(key)).handled);
                assert_eq!(editor.document().text(), original);
                let selection = editor.selections().primary();
                assert_eq!((selection.anchor, selection.head), (anchor, head));
            }
            editor.vim_key(&mut layer, Key::esc());
            assert!(editor.selections().primary().is_empty());
        }

        let mut editor = Editor::open(&path).unwrap();
        editor.set_selection(0, 4); // Both ends are grapheme boundaries.
        let mut layer = VimLayer::default();
        editor.vim_key(&mut layer, Key::ch('d'));
        assert_eq!(editor.document().text(), "👨‍👩‍👧z");

        fs::write(&path, "a\r\nb").unwrap();
        let mut editor = Editor::open(&path).unwrap();
        editor.set_selection(1, 2); // The CR is selected, but the LF is not.
        let mut layer = VimLayer::default();
        editor.vim_key(&mut layer, Key::ch('d'));
        assert_eq!(editor.document().text(), "a\r\nb");
        assert_eq!(editor.selections().primary().range(), 1..2);
    }

    /// #959: whatever the keys, the arrows and the selections made outside
    /// the Vim layer, a CRLF is never split, the caret is never inside one,
    /// and `d` on a shown selection removes exactly that text.
    #[test]
    fn vim_random_keys_keep_crlf_and_delete_only_what_is_selected() {
        use text3_core::vim::{Key, KeyCode, Mode};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        let texts = [
            "ab cd\r\n\r\nef.gh\r\n  x\r\n\r\nlast",
            "ab\r\ncd\r\n",
            "\r\n",
        ];
        let keys: Vec<char> = "hjklwbe0$gGdcyxpPiaIAoOvVu.123zq".chars().collect();
        let lone = |t: &str| t.replace("\r\n", "").contains(['\r', '\n']);
        let mut state = 7u64;
        let mut next = |n: usize| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as usize % n
        };
        for round in 0..300 {
            fs::write(&path, texts[round % texts.len()]).unwrap();
            let mut e = Editor::open(&path).unwrap();
            let mut layer = VimLayer::default();
            let mut log = String::new();
            // An operator's motion, so that pairs such as `de` are common.
            let mut motion = None;
            if round % 2 == 0 {
                e.execute(Command::DocumentEnd { extend: false });
            }
            for _ in 0..60 {
                let before = e.document().text();
                let step = if motion.is_some() { 39 } else { next(40) };
                let mut deletes = None;
                match step {
                    0..=5 | 11 | 12 => {
                        let extend = next(2) == 0;
                        log.push_str(if extend { "<Sel" } else { "<Move" });
                        log.push_str(&format!("{step}>"));
                        e.execute(match step {
                            0 => Command::LineEnd { extend },
                            1 => Command::LineStart { extend },
                            2 => Command::Down { extend },
                            3 => Command::Up { extend },
                            4 => Command::Left { extend },
                            11 => Command::DocumentStart { extend },
                            12 => Command::DocumentEnd { extend },
                            _ => Command::Right { extend },
                        });
                    }
                    _ => {
                        let key = match step {
                            6 | 7 => Key::esc(),
                            8 if layer.vim.mode() == Mode::Insert => Key::new(KeyCode::Enter),
                            9 if layer.vim.mode() == Mode::Insert => Key::new(KeyCode::Backspace),
                            10 => Key::ctrl('r'),
                            13..=22 if layer.vim.mode() == Mode::Normal => {
                                motion = Some(b"hjklwbe0$G"[next(10)] as char);
                                Key::ch(b"dcy"[next(3)] as char)
                            }
                            _ => {
                                let any = keys[next(keys.len())];
                                Key::ch(motion.take().unwrap_or(any))
                            }
                        };
                        let s = e.selections().primary();
                        let insert = layer.vim.mode() == Mode::Insert;
                        if insert && s.anchor != s.head && key != Key::esc() {
                            // The view gives these to the editor.
                            log.push_str("<Replace>");
                            e.execute(Command::Insert("R".into()));
                        } else {
                            e.vim_sync(&mut layer);
                            // In Visual mode with nothing pending, `d` leaves
                            // what is around the selection; a deleted last
                            // line may take the break before it.
                            let mode = layer.vim.mode();
                            if matches!(mode, Mode::Visual | Mode::VisualLine)
                                && layer.vim.pending().is_empty()
                                && !key.ctrl
                                && (matches!(key.code, KeyCode::Char('d' | 'x'))
                                    || (mode == Mode::Visual && key.code == KeyCode::Char('c')))
                            {
                                let s = e.selections().primary();
                                let (lo, hi) = (s.anchor.min(s.head), s.anchor.max(s.head));
                                let head: String = before.chars().take(lo).collect();
                                let tail: String = before.chars().skip(hi).collect();
                                let joined = (mode == Mode::VisualLine && tail.is_empty())
                                    .then(|| head.trim_end_matches("\r\n").to_owned());
                                deletes = Some((head + &tail, joined));
                            }
                            match key.code {
                                KeyCode::Char(c) if key.ctrl => log.push_str(&format!("<C-{c}>")),
                                KeyCode::Char(c) => log.push(c),
                                other => log.push_str(&format!("<{other:?}>")),
                            }
                            e.vim_key(&mut layer, key);
                        }
                    }
                }
                let text = e.document().text();
                assert!(!lone(&text), "{log}: {before:?} -> {text:?}");
                if let Some((want, joined)) = deletes {
                    let joined = joined.is_some_and(|j| {
                        text.strip_prefix(&j).is_some_and(|rest| {
                            want.strip_prefix(&j)
                                .is_some_and(|w| w.strip_suffix("\r\n") == Some(rest))
                        })
                    });
                    assert!(
                        text == want || joined,
                        "{log}: {before:?} -> {text:?}, not {want:?}"
                    );
                }
                if !text.contains("\r\n") {
                    // New breaks may be LF now.
                    break;
                }
                let rope = e.document().rope();
                for at in [
                    e.selections().primary().anchor,
                    e.selections().primary().head,
                ] {
                    let inside = at > 0
                        && rope.get_char(at - 1) == Some('\r')
                        && rope.get_char(at) == Some('\n');
                    assert!(!inside, "{log}: caret {at} in {text:?}");
                }
            }
        }
    }

    /// #312: the line-ending style found while a file is read is what a
    /// scan of the opened text finds: LF, CRLF, CR, mixed, a lone CR,
    /// none, an empty file, BOM, UTF-16 LE and BE, and a "\r\n" cut
    /// between two of the loader's pieces (its first piece is 64 KiB, the
    /// next ones 1 MiB: the cut is checked, not assumed).
    #[test]
    fn line_ending_found_while_opening_matches_the_text() {
        let dir = tempfile::tempdir().unwrap();
        let cut = 65_536 + (1 << 20);
        // Only CRLF: a CR and LF read apart would make it "mixed".
        let mut across = b"x\r\n".repeat((cut - 1) / 3);
        across.resize(cut - 1, b'y');
        across.extend_from_slice(b"\r\nb\r\n");
        assert_eq!(across[cut - 1], b'\r', "a piece ends in the CR");
        let mut bom = b"\xEF\xBB\xBFone\r\ntwo\n".to_vec();
        bom.extend_from_slice(b"three\r");
        let utf16 = |be: bool| -> Vec<u8> {
            let bom: [u8; 2] = if be { [0xFE, 0xFF] } else { [0xFF, 0xFE] };
            bom.into_iter()
                .chain(
                    "x\r\ny\r\n"
                        .encode_utf16()
                        .flat_map(move |u| if be { u.to_be_bytes() } else { u.to_le_bytes() }),
                )
                .collect()
        };
        let files: [(&str, Vec<u8>, LineEnding); 11] = [
            ("lf", b"a\nb\n".to_vec(), LineEnding::Lf),
            ("crlf", b"a\r\nb\r\n".to_vec(), LineEnding::CrLf),
            ("cr", b"a\rb\r".to_vec(), LineEnding::Cr),
            ("mixed", b"a\r\nb\nc\r".to_vec(), LineEnding::Mixed),
            ("lone cr", b"a\nb\rc\n".to_vec(), LineEnding::Mixed),
            ("none", b"no breaks".to_vec(), LineEnding::None),
            ("empty", Vec::new(), LineEnding::None),
            ("across", across, LineEnding::CrLf),
            ("bom", bom, LineEnding::Mixed),
            ("utf16le", utf16(false), LineEnding::CrLf),
            ("utf16be", utf16(true), LineEnding::CrLf),
        ];
        for (name, bytes, want) in files {
            let path = dir.path().join(name);
            fs::write(&path, &bytes).unwrap();
            if name == "across" {
                let mut pieces = Vec::new();
                text3_io::load_into(&path, &mut |s| pieces.push(s.len())).unwrap();
                assert_eq!(pieces[..2], [65_536, 1 << 20], "the loader's pieces");
            }
            let e = Editor::open(&path).unwrap();
            let scanned = LineEnding::detect_chunks(e.document().rope().chunks());
            assert_eq!(scanned, want, "{name}");
            let fresh = Editor::from_rope(
                &path,
                e.document().rope().clone(),
                e.encoding(),
                e.file().unwrap().fingerprint.clone(),
            );
            assert_eq!(e.line_ending(), fresh.line_ending(), "{name}");
        }
    }

    /// Accepting a suggestion (#465): one undo step back to the typed
    /// prefix, at every caret; a recorded macro replays the inserted text.
    #[test]
    fn complete_word_is_one_undo_step_at_every_caret_and_replays() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("conf x\nconf y\n".into()));
        ed.execute(Command::SetSelections(vec![(4, 4), (11, 11)]));
        ed.complete_word("conf", "configure");
        assert_eq!(ed.document().text(), "configure x\nconfigure y\n");
        ed.execute(Command::Undo);
        assert_eq!(
            ed.document().text(),
            "conf x\nconf y\n",
            "back to the prefix"
        );
        // Another case: the typed prefix is replaced, text after stays.
        ed.execute(Command::Redo);
        ed.execute(Command::Undo);
        ed.execute(Command::SetSelections(vec![(4, 4), (11, 11)]));
        ed.start_recording();
        ed.complete_word("conf", "Config");
        let m = ed.stop_recording();
        assert_eq!(ed.document().text(), "Config x\nConfig y\n");
        assert_eq!(
            m,
            [
                Command::DeleteWordBackward,
                Command::Insert("Config".into())
            ]
        );
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "conf x\nconf y\n", "one step");
        ed.start_recording();
        ed.complete_word("conf", "configure");
        assert_eq!(ed.stop_recording(), [Command::Insert("igure".into())]);
        // Replaying the case change needs no list.
        let mut other = Editor::new();
        other.execute(Command::Insert("conf".into()));
        other.play(&m);
        assert_eq!(other.document().text(), "Config");
        // Not the word before the caret (stale list): no edit at all.
        let mut ed = Editor::new();
        ed.execute(Command::Insert("x conf".into()));
        assert!(!ed.complete_word("cof", "Config"));
        assert!(!ed.complete_word("onf", "Config"), "a longer word");
        ed.execute(Command::Insert(" ".into()));
        assert!(
            !ed.complete_word("conf", "Config"),
            "a space before the caret"
        );
        assert_eq!(ed.document().text(), "x conf ");
    }

    #[test]
    fn macro_records_and_replays_as_one_undo() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("alpha\nbeta\ngamma\n".into()));
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        ed.start_recording();
        ed.execute(Command::Insert("- ".into()));
        ed.execute(Command::LineEnd { extend: false });
        ed.execute(Command::Insert(";".into()));
        ed.execute(Command::Down { extend: false });
        ed.execute(Command::LineStart { extend: false });
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        }); // not recorded
        let m = ed.stop_recording();
        assert_eq!(m.len(), 5);
        assert!(!ed.is_recording());
        ed.execute(Command::Undo);
        ed.execute(Command::Undo);
        ed.execute(Command::PlaceCaret {
            at: 6,
            extend: false,
        });
        ed.play(&m);
        ed.play(&m);
        assert_eq!(ed.document().text(), "alpha\n- beta;\n- gamma;\n");
        ed.execute(Command::Undo);
        assert_eq!(
            ed.document().text(),
            "alpha\n- beta;\ngamma\n",
            "one run, one undo"
        );
    }

    #[test]
    fn play_times_is_one_undo() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a\nb\nc\n".into()));
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        let cmds = vec![
            Command::Insert("- ".into()),
            Command::Down { extend: false },
            Command::LineStart { extend: false },
        ];
        ed.play_times(&cmds, 3);
        assert_eq!(ed.document().text(), "- a\n- b\n- c\n");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "a\nb\nc\n", "all runs undo together");
    }

    #[test]
    fn skip_occurrence() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("ab x ab y ab z ab".into()));
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        ed.execute(Command::SkipOccurrence);
        assert_eq!(
            ed.copy().as_deref(),
            Some("ab"),
            "empty selection: select word"
        );
        ed.execute(Command::SelectNextOccurrence); // ab at 5
        ed.execute(Command::SkipOccurrence); // 5 -> 10
        ed.execute(Command::SelectNextOccurrence); // + 15
        let starts: Vec<usize> = ed.selections().iter().map(|s| s.range().start).collect();
        assert_eq!(
            starts,
            vec![0, 10, 15],
            "the skipped occurrence is not selected"
        );
        ed.execute(Command::SkipOccurrence); // 15 wraps past taken 0 and 10 -> 5
        let starts: Vec<usize> = ed.selections().iter().map(|s| s.range().start).collect();
        assert_eq!(starts, vec![0, 5, 10]);
        ed.execute(Command::Insert("Q".into()));
        assert_eq!(ed.document().text(), "Q x Q y Q z ab");
    }

    #[test]
    fn select_next_occurrence() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("foo bar foo_x foo\nfoo".into()));
        ed.execute(Command::PlaceCaret {
            at: 1,
            extend: false,
        });
        ed.execute(Command::SelectNextOccurrence);
        assert_eq!(ed.copy().as_deref(), Some("foo"), "word at caret");
        ed.execute(Command::SelectNextOccurrence);
        ed.execute(Command::SelectNextOccurrence);
        ed.execute(Command::SelectNextOccurrence);
        let starts: Vec<usize> = ed.selections().iter().map(|s| s.range().start).collect();
        assert_eq!(
            starts,
            vec![0, 8, 14, 18],
            "substring matches too, in order"
        );
        ed.execute(Command::SelectNextOccurrence);
        assert_eq!(ed.selections().len(), 4, "all taken: no-op");
        ed.execute(Command::Insert("baz".into()));
        assert_eq!(ed.document().text(), "baz bar baz_x baz\nbaz");
        // Wraps around to occurrences before the selection.
        ed.execute(Command::PlaceCaret {
            at: 19,
            extend: false,
        });
        ed.execute(Command::SelectNextOccurrence);
        ed.execute(Command::SelectNextOccurrence);
        assert_eq!(
            ed.selections().iter().next().map(|s| s.range().start),
            Some(0)
        );
    }

    #[test]
    fn go_to_line_targets() {
        assert_eq!(parse_line_target("12"), Some((11, 0)));
        assert_eq!(parse_line_target(" 3:7 "), Some((2, 6)));
        assert_eq!(parse_line_target("3,7"), Some((2, 6)));
        assert_eq!(parse_line_target("0"), Some((0, 0)));
        for bad in ["", "x", "3:", "-1", "1:y"] {
            assert_eq!(parse_line_target(bad), None, "{bad}");
        }
        let mut ed = Editor::new();
        ed.execute(Command::Insert("one\ntwo\nthree".into()));
        ed.go_to(1, 99);
        assert_eq!(ed.selections().primary().head, 7, "clamped to line end");
        ed.go_to(99, 2);
        assert_eq!(ed.selections().primary().head, 10, "last line");
    }

    fn brackets(ed: &mut Editor, select_inside: bool) -> Vec<(usize, usize)> {
        ed.execute(Command::Brackets { select_inside });
        ed.selections().iter().map(|s| (s.anchor, s.head)).collect()
    }

    #[test]
    fn matching_bracket_goes_there_and_back() {
        for (text, start, there) in [
            ("(a)(b)", 0, 2),
            ("(a)(b)", 3, 5),
            ("()", 0, 1),
            ("((x))", 0, 4),
            ("((x))", 1, 3),
        ] {
            let mut ed = Editor::new();
            ed.execute(Command::Insert(text.into()));
            ed.select(start..start);
            assert_eq!(brackets(&mut ed, false), [(there, there)], "{text}");
            assert_eq!(brackets(&mut ed, false), [(start, start)], "{text}");
            assert_eq!(ed.document().text(), text);
        }
    }

    #[test]
    fn select_inside_brackets_takes_the_text_between_and_repeats() {
        for (text, start, inside) in [
            ("(abc)", 0, (1, 4)),
            ("(abc)", 2, (1, 4)),
            ("()", 0, (1, 1)),
            ("((a)(b))", 0, (1, 7)),
        ] {
            let mut ed = Editor::new();
            ed.execute(Command::Insert(text.into()));
            ed.select(start..start);
            assert_eq!(brackets(&mut ed, true), [inside], "{text}");
            assert_eq!(brackets(&mut ed, true), [inside], "{text} again");
            assert_eq!(ed.document().text(), text);
        }
    }

    #[test]
    fn brackets_keep_every_caret_and_the_primary_one() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("(a)(b)".into()));
        ed.execute(Command::SetSelections(vec![(3, 3), (0, 0)]));
        assert_eq!(ed.selections().primary().head, 0);
        assert_eq!(brackets(&mut ed, false), [(2, 2), (5, 5)]);
        assert_eq!(ed.selections().primary().head, 2);
    }

    #[test]
    fn unmatched_bracket_moves_nothing_and_says_so() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("(] x".into()));
        for select_inside in [false, true] {
            ed.select(0..0);
            assert_eq!(brackets(&mut ed, select_inside), [(0, 0)]);
            assert_eq!(ed.take_refusal(), Some(Refusal::NoBracket));
        }
    }

    #[test]
    fn brackets_open_the_fold_at_the_target() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a(\n  b\n  c)\nd".into()));
        ed.select(1..1);
        assert!(ed.toggle_fold(0, 4));
        brackets(&mut ed, false);
        assert!(!ed.unfold_at_caret(), "the fold is open");
        assert!(!ed.unfold_all());
    }

    #[test]
    fn macros_record_and_replay_bracket_commands() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("(ab) (cd) .".into()));
        ed.select(0..0);
        ed.start_recording();
        ed.execute(Command::Brackets {
            select_inside: true,
        });
        ed.execute(Command::Insert("x".into()));
        let found = [sel::BracketPair {
            open: 0,
            close: 2,
            to: 2,
        }];
        ed.apply_bracket_pairs(&found, false);
        let steps = ed.stop_recording();
        assert_eq!(
            steps,
            [
                Command::Brackets {
                    select_inside: true
                },
                Command::Insert("x".into()),
                Command::Brackets {
                    select_inside: false
                },
            ]
        );
        ed.select(4..4);
        ed.play(&steps[..2]);
        assert_eq!(ed.document().text(), "(x) (x) .");
        // No pair: the rest is not played where it was not meant to.
        ed.select(9..9);
        ed.play(&steps[..2]);
        assert_eq!(ed.document().text(), "(x) (x) .");
        assert_eq!(ed.take_refusal(), Some(Refusal::NoBracket));
    }

    /// One whole playback looks at [`BRACKET_LIMIT`] characters, not each
    /// step of it: the searches run on the window's thread.
    #[test]
    fn one_playback_shares_the_bracket_limit() {
        let body = BRACKET_LIMIT * 3 / 10;
        let mut ed = Editor::new();
        ed.execute(Command::Insert(format!("({})", "x".repeat(body))));
        ed.select(0..0);
        let go = [Command::Brackets {
            select_inside: false,
        }];
        ed.play_times(&go, 10);
        // Three searches fit; the fourth stops the playback.
        assert_eq!(ed.selections().primary().head, body + 1);
        assert_eq!(ed.take_refusal(), Some(Refusal::NoBracket));
        // The next command and the next playback start afresh.
        ed.execute(go[0].clone());
        assert_eq!(ed.selections().primary().head, 0);
        ed.play_times(&go, 3);
        assert_eq!(ed.selections().primary().head, body + 1);
        assert_eq!(ed.take_refusal(), None);
    }

    #[test]
    fn select_inside_leaves_a_bracket_with_a_combining_mark_alone() {
        for (text, inside) in [("(\u{301}ab)", (2, 4)), ("(\u{301})", (2, 2))] {
            let mut ed = Editor::new();
            ed.execute(Command::Insert(text.into()));
            ed.select(0..0);
            assert_eq!(brackets(&mut ed, true), [inside], "{text}");
            assert_eq!(brackets(&mut ed, true), [inside], "{text} again");
        }
    }

    #[test]
    fn creating_multiple_cursors() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abcd\nab\nabcdef\n".into()));
        ed.execute(Command::PlaceCaret {
            at: 3,
            extend: false,
        });
        ed.execute(Command::AddCaretVertical { down: true });
        ed.execute(Command::AddCaretVertical { down: true });
        let heads: Vec<usize> = ed.selections().iter().map(|s| s.head).collect();
        assert_eq!(heads, vec![3, 7, 11], "column clamped on the short line");
        ed.execute(Command::Insert("X".into()));
        assert_eq!(ed.document().text(), "abcXd\nabX\nabcXdef\n");
        ed.execute(Command::Undo);
        // Alt+click toggles: add, then remove again.
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        ed.execute(Command::AddCaret { at: 5 });
        assert_eq!(ed.selections().len(), 2);
        ed.execute(Command::AddCaret { at: 5 });
        assert_eq!(ed.selections().len(), 1);
        ed.execute(Command::AddCaret { at: 0 });
        assert_eq!(ed.selections().len(), 1, "never removes the last caret");
        // Block selection, then back to one.
        ed.execute(Command::SetSelections(vec![(1, 3), (6, 7), (9, 11)]));
        assert_eq!(ed.copy().as_deref(), Some("bc\nb\nbc"));
        assert_eq!(ed.selections().primary().head, 11);
        ed.execute(Command::SingleSelection);
        assert_eq!(ed.selections().len(), 1);
        assert_eq!(ed.selections().primary().head, 11);
    }

    #[test]
    fn replacing_whole_text_is_one_undo_step() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("version one two three\n".into()));
        let len = ed.document().len_chars();
        ed.replace_range(0..len, "version one two\n");
        ed.select(0..0);
        assert_eq!(ed.document().text(), "version one two\n");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "version one two three\n");
    }

    /// A save hands over the exact bytes it replaced and wrote, once (#367).
    #[test]
    fn save_hands_over_replaced_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cp.txt");
        let original = b"\xEF\xBB\xBF\xC3\xA4\r\nx"; // BOM, CRLF
        fs::write(&path, original).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        ed.execute(Command::Insert("y".into()));
        assert!(ed.save().is_saved());
        let got = ed.take_saved_bytes().unwrap();
        assert_eq!(got.before.as_deref(), Some(original.as_slice()));
        assert_eq!(got.after, Some(fs::read(&path).unwrap()));
        assert_eq!(ed.take_saved_bytes(), None, "handed over once");
        let mut new = Editor::new();
        new.execute(Command::Insert("z".into()));
        assert!(new.save_as(&dir.path().join("new.txt")).is_saved());
        let got = new.take_saved_bytes().unwrap();
        assert_eq!((got.before, got.after), (None, Some(b"z".to_vec())));
    }

    /// Bytes above the history size limit are not kept after the save.
    #[test]
    fn oversized_save_bytes_are_dropped() {
        let max = text3_io::history::MAX_FILE_BYTES as usize;
        let dir = tempfile::tempdir().unwrap();
        // Before too large, after fits.
        let path = dir.path().join("big.txt");
        fs::write(&path, vec![b'a'; max + 1]).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        ed.select(0..ed.document().len_chars());
        ed.execute(Command::Insert("small".into()));
        assert!(ed.save().is_saved());
        let got = ed.take_saved_bytes().unwrap();
        assert_eq!((got.before, got.after), (None, Some(b"small".to_vec())));
        // Before fits, after too large.
        ed.select(0..ed.document().len_chars());
        ed.execute(Command::Insert("b".repeat(max + 1)));
        assert!(ed.save().is_saved());
        let got = ed.take_saved_bytes().unwrap();
        assert_eq!((got.before, got.after), (Some(b"small".to_vec()), None));
        // Both too large: nothing kept.
        ed.execute(Command::Insert("c".into()));
        assert!(ed.save().is_saved());
        assert_eq!(ed.take_saved_bytes(), None);
    }

    /// #752: after each edit the line-ending style is the one a scan of
    /// the whole text gives, though only the changed lines are counted
    /// again (typing, Enter, a lone CR joining an LF, undo, a large
    /// replace), in a file of many rope chunks.
    #[test]
    fn line_ending_follows_edits_counted_by_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lf.txt");
        fs::write(&path, "line of text\n".repeat(20_000)).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        let fresh = |ed: &Editor| LineEnding::detect_chunks(ed.document().rope().chunks());
        let check = |ed: &Editor, want: LineEnding| {
            assert_eq!(fresh(ed), want);
            assert_eq!(ed.line_ending(), want);
        };
        let counted = |ed: &Editor| ed.line_ending_cache.borrow().counts.as_ref().map(|c| c.0);
        check(&ed, LineEnding::Lf);
        // Counted while the file was read (#762 review).
        assert_eq!(counted(&ed), Some(ed.document().revision()));
        let steps: Vec<(std::ops::Range<usize>, &str, LineEnding)> = vec![
            (0..0, "x", LineEnding::Lf),
            (5..5, "\r", LineEnding::Mixed),
            (5..6, "", LineEnding::Lf),
            (12..13, "\r", LineEnding::Mixed),
            (12..13, "\r\n", LineEnding::Mixed),
            (100_000..100_000, "\r\n", LineEnding::Mixed),
        ];
        for (range, text, want) in steps {
            ed.replace_range(range, text);
            check(&ed, want);
            assert_eq!(counted(&ed), Some(ed.document().revision()));
        }
        ed.execute(Command::Undo);
        check(&ed, LineEnding::Mixed);
        // A change too large to count by lines: the whole text again.
        let end = ed.document().len_chars();
        ed.replace_range(0..end, &"a\r\n".repeat(30_000));
        check(&ed, LineEnding::CrLf);
        ed.replace_range(0..1, "b");
        check(&ed, LineEnding::CrLf);
    }

    #[test]
    fn typing_newline_follows_file_convention() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("crlf.txt");
        fs::write(&path, "a\r\nb").unwrap();
        let mut ed = Editor::open(&path).unwrap();
        ed.execute(Command::LineEnd { extend: false });
        ed.execute(Command::NewLine);
        ed.execute(Command::Insert("x".into()));
        assert_eq!(ed.document().text(), "a\r\nx\r\nb");
        assert!(ed.save().is_saved());
        assert_eq!(fs::read(&path).unwrap(), b"a\r\nx\r\nb");
        assert!(!ed.document().is_dirty());
    }

    #[test]
    fn streamed_open_matches_load_and_saves_byte_exact() {
        // Over several 1 MiB load pieces, with a BOM and multi-byte text.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("big.txt");
        let body = "åäö 🙂 line\r\n".repeat(200_000);
        let bytes = [b"\xEF\xBB\xBF".as_slice(), body.as_bytes()].concat();
        fs::write(&path, &bytes).unwrap();
        let loaded = text3_io::load(&path).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        assert_eq!(ed.document().text(), loaded.text);
        assert_eq!(ed.encoding(), loaded.encoding);
        assert_eq!(ed.file().unwrap().fingerprint, loaded.fingerprint);
        ed.execute(Command::DocumentEnd { extend: false });
        ed.execute(Command::NewLine);
        assert!(ed.save().is_saved());
        assert_eq!(
            fs::read(&path).unwrap(),
            [bytes.as_slice(), b"\r\n"].concat()
        );
    }

    /// #1190: a reload replaces the changed middle only; carets and folds
    /// stay on their text, or on their line where it was replaced.
    #[test]
    fn a_reload_keeps_carets_and_folds_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        let old = "head\nfn a\n    x\nmid\ntail\n";
        std::fs::write(&path, old).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        assert!(ed.toggle_fold(1, 4));
        ed.set_selection(old.find("ail").unwrap(), old.find("id").unwrap());
        let new = "head\nfn a\n    x\nMIDDLE\nmore\ntail\n";
        std::fs::write(&path, new).unwrap();
        let job = crate::diskcheck::Job {
            tab: 1,
            path: path.clone(),
            encoding: ed.encoding(),
            fingerprint: text3_io::Fingerprint::from_parts(0, None, 0),
            revision: ed.document().revision(),
            text: Some(ed.document().rope().clone()),
            missing: false,
        };
        let crate::diskcheck::Found::Reload(reload) = crate::diskcheck::check(&job) else {
            panic!("not reloaded");
        };
        let moved = ed.reload(reload).unwrap().unwrap();
        assert_eq!(ed.document().text(), new);
        assert!(!ed.document().is_dirty());
        assert!(ed.is_folded(1));
        let s = ed.selections().primary();
        // Where its text is still there, and on its line and column where
        // it was replaced.
        assert_eq!(s.anchor, new.find("ail").unwrap());
        assert_eq!(s.head, new.find("IDDLE").unwrap());
        // "tail" moved down with its mark, the others stay.
        assert_eq!(moved.apply(&[0, 3, 4]), [0, 3, 5]);
    }

    /// #1190: typing on in Vim's Insert mode groups with the typing before
    /// it, but never takes the reload between them in.
    #[test]
    fn vim_typing_after_a_reload_leaves_it_a_step_of_its_own() {
        use text3_core::vim::Key;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, "one\r\n").unwrap();
        let mut ed = Editor::open(&path).unwrap();
        let mut layer = VimLayer::default();
        ed.vim_key(&mut layer, Key::ch('i'));
        ed.vim_key(&mut layer, Key::ch('a'));
        assert!(ed.save().is_saved());
        std::fs::write(&path, "\u{feff}theirs\n").unwrap();
        let reload =
            crate::diskcheck::read_again(&path, ed.encoding(), ed.document().rope()).unwrap();
        ed.reload(reload).unwrap();
        assert_ne!(ed.encoding(), TextEncoding::Utf8);
        ed.vim_sync(&mut layer);
        ed.vim_key(&mut layer, Key::ch('x'));
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "theirs\n");
        assert!(!ed.reload_undone());
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "aone\r\n");
        assert_eq!(ed.encoding(), TextEncoding::Utf8);
        assert!(ed.reload_undone(), "auto-save holds");
    }

    /// #1190: two reloads undone and one redone still hold.
    #[test]
    fn the_hold_lasts_while_a_reload_stays_undone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        std::fs::write(&path, "one").unwrap();
        let mut ed = Editor::open(&path).unwrap();
        let base = ed.recovery_base();
        for text in ["two", "three"] {
            std::fs::write(&path, text).unwrap();
            let reload =
                crate::diskcheck::read_again(&path, ed.encoding(), ed.document().rope()).unwrap();
            ed.reload(reload).unwrap();
        }
        assert!(!ed.reload_undone());
        ed.execute(Command::Undo);
        ed.execute(Command::Undo);
        assert!(ed.reload_undone());
        assert_eq!(ed.recovery_base(), base, "a restored tab would ask");
        ed.execute(Command::Redo);
        assert!(ed.reload_undone());
        ed.execute(Command::Redo);
        assert!(!ed.reload_undone());
        assert_eq!(ed.document().text(), "three");
    }

    #[test]
    fn untitled_needs_path_then_saves() {
        let dir = tempfile::tempdir().unwrap();
        let mut ed = Editor::new();
        ed.execute(Command::Insert("hello".into()));
        assert!(matches!(ed.save(), SaveOutcome::NeedsPath));
        let path = dir.path().join("new.txt");
        assert!(ed.save_as(&path).is_saved());
        assert_eq!(ed.file_name().as_deref(), Some("new.txt"));
        ed.execute(Command::Insert("!".into()));
        assert!(ed.save().is_saved());
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello!");
    }

    #[test]
    fn conflict_then_explicit_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("c.txt");
        fs::write(&path, "v1").unwrap();
        let mut ed = Editor::open(&path).unwrap();
        ed.execute(Command::Insert("mine ".into()));
        fs::write(&path, "theirs").unwrap();
        assert!(matches!(ed.save(), SaveOutcome::Conflict));
        assert!(ed.document().is_dirty(), "still dirty after refused save");
        assert_eq!(fs::read_to_string(&path).unwrap(), "theirs");
        assert!(ed.save_overwrite().is_saved());
        assert_eq!(fs::read_to_string(&path).unwrap(), "mine v1");
    }

    #[test]
    fn cut_copy_undo_restores_caret() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("hello world".into()));
        ed.execute(Command::PlaceCaret {
            at: 5,
            extend: false,
        });
        ed.execute(Command::PlaceCaret {
            at: 11,
            extend: true,
        });
        assert_eq!(ed.copy().as_deref(), Some(" world"));
        assert_eq!(ed.execute(Command::Cut).as_deref(), Some(" world"));
        assert_eq!(ed.document().text(), "hello");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "hello world");
        assert_eq!(ed.selections().primary(), Selection::cursor(11));
    }

    #[test]
    fn line_copy_cut_and_paste_keep_breaks_and_undo_as_one_step() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.txt");
        for (original, at, copied, after_cut) in [
            ("one\r\ntwo\r\nthree", 6, "two\r\n", "one\r\nthree"),
            ("one\ntwo", 5, "two", "one"),
            ("single", 3, "single", ""),
        ] {
            // A file keeps its own line ending on every platform.
            fs::write(&path, original).unwrap();
            let mut ed = Editor::open(&path).unwrap();
            ed.execute(Command::PlaceCaret { at, extend: false });
            assert_eq!(ed.copy().as_deref(), Some(copied));
            assert_eq!(ed.execute(Command::Cut).as_deref(), Some(copied));
            assert_eq!(ed.document().text(), after_cut);
            ed.execute(Command::Undo);
            assert_eq!(ed.document().text(), original);
            ed.execute(Command::PlaceCaret { at, extend: false });
            assert_eq!(ed.execute(Command::Cut).as_deref(), Some(copied));
            ed.execute(Command::PasteLines(copied.into()));
            let expected = if copied == "two" {
                "two\none".to_owned()
            } else if copied == "single" {
                // No line ending of its own: the platform's.
                format!("single{}", platform_newline())
            } else {
                original.to_owned()
            };
            assert_eq!(ed.document().text(), expected);
        }
    }

    #[test]
    fn line_copy_deduplicates_carets_and_line_paste_keeps_columns() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("ab\ncd\nef".into()));
        ed.execute(Command::SetSelections(vec![(1, 1), (2, 2), (4, 4)]));
        assert_eq!(ed.copy().as_deref(), Some("ab\ncd\n"));
        assert_eq!(ed.execute(Command::Cut).as_deref(), Some("ab\ncd\n"));
        assert_eq!(ed.document().text(), "ef");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "ab\ncd\nef");
        ed.execute(Command::SetSelections(vec![(1, 1), (4, 4)]));
        ed.execute(Command::PasteLines("Z\n".into()));
        assert_eq!(ed.document().text(), "Z\nab\nZ\ncd\nef");
        assert_eq!(
            ed.selections().iter().map(|s| s.head).collect::<Vec<_>>(),
            vec![3, 8]
        );
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "ab\ncd\nef");
    }

    #[test]
    fn cut_mixed_carets_at_eof_keeps_unselected_line_break() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a\nb\n".into()));
        ed.execute(Command::SetSelections(vec![(0, 0), (4, 4)]));
        assert_eq!(ed.execute(Command::Cut).as_deref(), Some("a\n"));
        assert_eq!(ed.document().text(), "b\n");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "a\nb\n");
    }

    /// #1201: Delete Line there takes the break before it; Cut, which has
    /// nothing to copy, changes nothing.
    #[test]
    fn delete_line_works_on_the_empty_last_line() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a\r\nb\r\n".into()));
        assert_eq!(ed.execute(Command::Cut), None);
        assert_eq!(ed.document().text(), "a\r\nb\r\n");
        ed.execute(Command::DeleteLine);
        assert_eq!(ed.document().text(), "a\r\nb");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "a\r\nb\r\n");
    }

    #[test]
    fn empty_copy_and_cut_do_not_change_document() {
        let mut ed = Editor::new();
        assert!(!ed.can_copy());
        assert_eq!(ed.copy(), None);
        assert_eq!(ed.execute(Command::Cut), None);
        assert!(!ed.document().can_undo());

        ed.execute(Command::Insert("x\n".into()));
        assert!(!ed.can_copy());
        assert_eq!(ed.copy(), None);
        assert_eq!(ed.execute(Command::Cut), None);
        assert_eq!(ed.document().text(), "x\n");
    }

    #[test]
    fn document_start_and_end_collapse_carets_and_extend_from_the_primary() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("one\ntwo\nthree".into()));
        ed.execute(Command::SetSelections(vec![(1, 1), (5, 6)]));
        ed.execute(Command::DocumentEnd { extend: false });
        assert_eq!(ed.selections().len(), 1);
        assert_eq!(ed.selections().primary(), Selection::cursor(13));
        ed.execute(Command::DocumentStart { extend: false });
        assert_eq!(ed.selections().primary(), Selection::cursor(0));
        ed.execute(Command::SetSelections(vec![(1, 1), (5, 6)]));
        ed.execute(Command::DocumentEnd { extend: true });
        assert_eq!(ed.selections().len(), 1);
        assert_eq!(ed.selections().primary(), Selection::new(5, 13));
        ed.execute(Command::DocumentStart { extend: true });
        assert_eq!(ed.selections().primary(), Selection::new(5, 0));
    }

    #[test]
    fn page_moves_by_lines_keep_the_goal_column_and_record() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abcdef\nx\nabcdef\nabcdef\nab".into()));
        ed.go_to(0, 5);
        ed.start_recording();
        let page = |down, extend| Command::Page {
            down,
            extend,
            lines: 2,
        };
        ed.execute(page(true, false));
        assert_eq!(ed.selections().primary(), Selection::cursor(14));
        ed.execute(page(true, false));
        assert_eq!(
            ed.selections().primary(),
            Selection::cursor(25),
            "last line"
        );
        ed.execute(page(true, true));
        assert_eq!(ed.selections().primary(), Selection::cursor(25), "end");
        ed.execute(page(false, false));
        // Back up by two lines: the goal column 5 again.
        assert_eq!(ed.selections().primary(), Selection::cursor(14));
        let steps = ed.stop_recording();
        assert_eq!(steps.len(), 4);
        let mut replay = Editor::new();
        replay.execute(Command::Insert("abcdef\nx\nabcdef\nabcdef\nab".into()));
        replay.go_to(0, 5);
        replay.play(&steps);
        assert_eq!(replay.selections().primary(), Selection::cursor(14));
    }

    #[test]
    fn vertical_moves_keep_goal_column_across_short_lines() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abcdef\nx\nabcdef".into()));
        ed.execute(Command::PlaceCaret {
            at: 5,
            extend: false,
        });
        ed.execute(Command::Down { extend: false });
        assert_eq!(
            ed.selections().primary(),
            Selection::cursor(8),
            "clamped on 'x'"
        );
        ed.execute(Command::Down { extend: false });
        assert_eq!(
            ed.selections().primary(),
            Selection::cursor(14),
            "back to column 5"
        );
        // Any other command resets the goal.
        ed.execute(Command::Left { extend: false });
        ed.execute(Command::Up { extend: false });
        assert_eq!(ed.selections().primary(), Selection::cursor(8));
    }

    #[test]
    fn new_breaks_follow_the_document_not_the_platform() {
        let mut ed = Editor::new();
        ed.newline = "\r\n"; // as on Windows
        ed.execute(Command::Insert("a\nb".into()));
        ed.execute(Command::NewLine);
        ed.execute(Command::DuplicateLine);
        assert_eq!(ed.document().text(), "a\nb\n\n");
        let mut ed = Editor::new();
        ed.newline = "\n";
        ed.execute(Command::Insert("x\r\ny".into()));
        ed.execute(Command::NewLine);
        assert_eq!(ed.document().text(), "x\r\ny\r\n");
    }

    #[test]
    fn line_commands_round_trip() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("one\ntwo".into()));
        ed.execute(Command::PlaceCaret {
            at: 1,
            extend: false,
        });
        ed.execute(Command::MoveLineDown);
        assert_eq!(ed.document().text(), "two\none");
        ed.execute(Command::DuplicateLine);
        assert_eq!(ed.document().text(), "two\none\none");
        ed.execute(Command::DeleteLine);
        assert_eq!(ed.document().text(), "two\none");
        ed.execute(Command::Undo);
        ed.execute(Command::Undo);
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "one\ntwo");
    }

    #[test]
    fn replace_selected_and_all() {
        use text3_core::search::Query;
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a1 a2 a3".into()));
        let m = Query {
            pattern: r"a(\d)".into(),
            regex: true,
            ..Default::default()
        }
        .compile()
        .unwrap()
        .unwrap();
        ed.select(0..1);
        assert!(
            !ed.replace_selected(&m, "b$1"),
            "partial match is not replaced"
        );
        ed.select(3..5);
        assert!(ed.replace_selected(&m, "b$1"));
        assert_eq!(ed.document().text(), "a1 b2 a3");
        assert_eq!(ed.replace_all(&m, "c$1"), 2);
        assert_eq!(ed.document().text(), "c1 b2 c3");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "a1 b2 a3", "replace all is one step");
    }

    #[test]
    fn transform_selection_or_whole_document_in_one_undo() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("b\na\nc".into()));
        assert_eq!(
            ed.transform(|t| Ok::<_, ()>(text3_tools::sort_lines(t, false))),
            Ok(true)
        );
        assert_eq!(ed.document().text(), "a\nb\nc");
        ed.select(0..3);
        assert_eq!(ed.transform(|t| Ok::<_, ()>(t.to_uppercase())), Ok(true));
        assert_eq!(ed.document().text(), "A\nB\nc");
        assert_eq!(ed.selections().primary().range(), 0..3);
        assert_eq!(
            ed.transform(|t| Ok::<_, ()>(t.to_owned())),
            Ok(false),
            "no-op"
        );
        assert_eq!(ed.transform(|_| Err::<String, _>("bad")), Err("bad"));
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "a\nb\nc");
    }

    #[test]
    fn convert_each_is_all_or_nothing_in_one_undo() {
        use text3_tools::convert as c;
        let mut ed = Editor::new();
        ed.execute(Command::Insert("Zm9v and YmFy and !!".into()));
        // Two selections that decode: both change, one undo step.
        let two = |a: (usize, usize), b: (usize, usize), len| {
            Selections::new(
                vec![Selection::new(a.0, a.1), Selection::new(b.0, b.1)],
                0,
                len,
            )
        };
        ed.sels = two((0, 4), (9, 13), 20);
        assert_eq!(ed.selections().len(), 2);
        assert_eq!(ed.convert_each(c::base64_decode), Ok(true));
        assert_eq!(ed.document().text(), "foo and bar and !!");
        let kept: Vec<_> = ed.selections().iter().map(|s| s.range()).collect();
        assert_eq!(kept, [0..3, 8..11], "selections stay around the results");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "Zm9v and YmFy and !!");
        // One of two fails: nothing changes and the failures are counted.
        ed.sels = two((0, 4), (18, 20), 20);
        let before = ed.document().text();
        assert_eq!(
            ed.convert_each(c::base64_decode),
            Err((c::ConvertError::Base64 { position: 1 }, 1))
        );
        assert_eq!(ed.document().text(), before);
        // No selection: the whole document, selected afterwards.
        ed.select(0..0);
        assert_eq!(ed.convert_each(|t| Ok(c::url_encode(t))), Ok(true));
        assert_eq!(ed.document().text(), "Zm9v%20and%20YmFy%20and%20%21%21");
        assert_eq!(ed.selections().primary().range(), 0..32);
    }

    #[test]
    fn recipe_result_is_one_undo_step_for_all_selections() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("Zm9v and YmFy".into()));
        ed.sels = Selections::new(vec![Selection::new(0, 4), Selection::new(9, 13)], 0, 13);
        let input = ed.recipe_input().unwrap();
        assert!(!input.whole);
        assert_eq!(input.texts, ["Zm9v", "YmFy"]);
        assert!(ed.apply_recipe(&input, vec!["foo".into(), "bar".into()]));
        assert_eq!(ed.document().text(), "foo and bar");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), "Zm9v and YmFy", "one step");
    }

    /// A selection edge inside a CRLF (a match of `\}\s` in Find) does not
    /// make two breaks of it: a recipe breaks lines as the menu does (#1094).
    #[test]
    fn recipe_counts_a_crlf_split_by_a_selection_edge_once() {
        let check = |text: &str, sels: &[(usize, usize)]| {
            let mut ed = Editor::new();
            ed.execute(Command::Insert(text.into()));
            assert_eq!(ed.document().text(), text);
            let all = sels.iter().map(|&(a, b)| Selection::new(a, b)).collect();
            ed.sels = Selections::new(all, 0, text.chars().count());
            let input = ed.recipe_input().unwrap();
            let lines = ed.line_context(&input.ranges);
            assert_eq!(
                lines.newline(&input.texts),
                ed.tool_newline(),
                "{text:?} {sels:?}"
            );
            lines
        };
        check("{}\r\n", &[(0, 3)]); // ends between CR and LF
        check("a\r\n{}", &[(2, 5)]); // begins between them
        check("a\r\n{}\r\nb", &[(2, 6)]); // both edges
        check("a\r\nb", &[(0, 2), (2, 4)]); // two selections meet there
        check("a\r\nb", &[(0, 1), (2, 4)]); // CR outside, between two
        check("a\rb\n", &[(0, 2)]); // a CR and an LF apart stay two breaks
        // The text of a later step decides, not what was selected: with the
        // CR replaced, the LF outside is a break of its own.
        let lines = check("{}\r\n", &[(0, 3)]);
        assert_eq!(lines.newline(&["{}".into()]), "\n");
        // An emptied selection lets the text around it meet.
        let lines = check("a\rx\n", &[(2, 3)]);
        assert_eq!(lines.newline(&[String::new()]), "\r\n");
    }

    #[test]
    fn recipe_without_selection_takes_the_whole_document() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abc".into()));
        ed.select(1..1);
        let input = ed.recipe_input().unwrap();
        assert!(input.whole);
        assert_eq!(input.texts, ["abc"]);
        assert!(ed.apply_recipe(&input, vec!["ABC".into()]));
        assert_eq!(ed.document().text(), "ABC");
        assert_eq!(ed.selections().primary().range(), 0..3);
    }

    #[test]
    fn recipe_result_is_dropped_when_the_text_changed_or_is_read_only() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abc".into()));
        let input = ed.recipe_input().unwrap();
        ed.execute(Command::Insert("d".into()));
        assert!(!ed.apply_recipe(&input, vec!["X".into()]), "stale");
        assert_eq!(ed.document().text(), "abcd");
        let same = ed.recipe_input().unwrap();
        assert!(!ed.apply_recipe(&same, same.texts.clone()), "no change");
        ed.set_read_only(true);
        assert!(ed.recipe_input().is_none());
    }

    #[test]
    fn recipe_result_is_dropped_when_the_selection_moved() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("one two three".into()));
        ed.select(0..3);
        let input = ed.recipe_input().unwrap();
        ed.select(4..7);
        assert!(!ed.apply_recipe(&input, vec!["ONE".into()]));
        assert_eq!(ed.document().text(), "one two three");
        assert_eq!(ed.selections().primary().range(), 4..7);

        ed.select(0..0);
        let whole = ed.recipe_input().unwrap();
        ed.select(8..13);
        assert!(!ed.apply_recipe(&whole, vec!["changed".into()]));
        assert_eq!(ed.document().text(), "one two three");
    }

    #[test]
    fn convert_each_leaves_a_read_only_document_alone() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("abc".into()));
        ed.select(1..1);
        ed.set_read_only(true);
        let r = ed.convert_each(|t| Ok(t.to_uppercase()));
        assert_eq!(r, Ok(false));
        assert_eq!(ed.document().text(), "abc");
        assert_eq!(ed.selections().primary().range(), 1..1, "caret stays");
    }

    #[test]
    fn convert_each_refuses_over_the_limit() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("x".repeat(text3_tools::convert::LIMIT + 1)));
        let r = ed.convert_each(|t| Ok(t.to_owned()));
        assert_eq!(r, Err((text3_tools::convert::ConvertError::TooLarge, 1)));
    }

    #[test]
    fn reopen_as_legacy_and_convert_to_utf8() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("w.txt");
        fs::write(&path, b"na\xEFve\n").unwrap();
        assert!(Editor::open(&path).is_err());
        let enc = TextEncoding::Legacy(encoding_rs::WINDOWS_1252);
        let mut ed = Editor::open_as(&path, enc).unwrap();
        assert_eq!(ed.document().text(), "naïve\n");
        assert_eq!(ed.encoding(), enc);
        assert!(ed.save_with_encoding(TextEncoding::Utf8).is_saved());
        assert_eq!(fs::read(&path).unwrap(), "naïve\n".as_bytes());
        assert_eq!(ed.encoding(), TextEncoding::Utf8);
        ed.execute(Command::Insert("漢".into()));
        assert!(matches!(ed.save_with_encoding(enc), SaveOutcome::Failed(_)));
        assert_eq!(fs::read(&path).unwrap(), "naïve\n".as_bytes(), "unchanged");
    }

    #[test]
    fn folds_follow_edits_and_open_for_the_caret() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("a {\n  b\n  c\n}\nd\n".into()));
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        assert!(ed.toggle_fold(0, 4));
        assert_eq!(ed.fold_map(4).hidden(), std::slice::from_ref(&(1..3)));
        // Typing above keeps the fold on its line.
        ed.execute(Command::Insert("x\n".into()));
        assert!(ed.is_folded(1));
        assert_eq!(ed.fold_map(4).hidden(), std::slice::from_ref(&(2..4)));
        // Moving into the hidden region opens it.
        ed.execute(Command::PlaceCaret {
            at: 7,
            extend: false,
        });
        assert!(ed.fold_map(4).is_empty());
        assert!(ed.fold_at_caret(4));
        assert!(!ed.fold_map(4).is_empty());
        assert!(ed.unfold_all());
    }

    /// Syntax folds carried through a one-change edit by line shift match
    /// a lookup of every fold line, also next to `\r\n` and lone `\r`
    /// line breaks that an edit joins or splits (#435).
    #[test]
    fn syntax_folds_shift_like_a_full_lookup() {
        use text3_core::{Change, Transaction};
        let src = "a\nb\r\nc\rd\n\ne\r\n\r\nf\ng\rh\n";
        let lines = ropey::Rope::from_str(src).len_lines();
        let folds: Vec<std::ops::Range<usize>> = (0..lines)
            .flat_map(|a| (a + 2..=lines + 1).map(move |b| a..b))
            .collect();
        let len = src.chars().count();
        let texts = ["", "x", "\n", "\r", "\r\n", "y\nz\r", "\n\n"];
        for start in 0..=len {
            for end in start..=(start + 3).min(len) {
                for text in texts {
                    if start == end && text.is_empty() {
                        continue;
                    }
                    let mut ed = Editor::new();
                    ed.execute(Command::Insert(src.into()));
                    let rev = ed.document().revision();
                    ed.set_syntax_folds(rev, Some(folds.clone()));
                    let before = ed.document().rope().clone();
                    ed.replace_range(start..end, text);
                    let after = ed.document().rope().clone();
                    let tx = Transaction::single(Change::replace(start..end, text));
                    let exact = |line: usize| {
                        let at = tx.map_pos(before.line_to_char(line.min(before.len_lines())));
                        after.char_to_line(at.min(after.len_chars()))
                    };
                    let mut want: Vec<std::ops::Range<usize>> = folds
                        .iter()
                        .map(|r| {
                            let end = if r.end >= before.len_lines() {
                                after.len_lines()
                            } else {
                                exact(r.end)
                            };
                            exact(r.start)..end
                        })
                        .filter(|r| r.end > r.start + 1)
                        .collect();
                    want.sort_by(|a, b| a.start.cmp(&b.start).then(b.end.cmp(&a.end)));
                    want.dedup_by_key(|r| r.start);
                    let got = ed.syntax_folds.as_ref().map(|(_, f)| f.clone());
                    assert_eq!(got, Some(want), "{start}..{end} -> {text:?}");
                }
            }
        }
    }

    /// An edit at several carets is not a line shift below one change:
    /// its folds are looked up line by line (#435).
    #[test]
    fn syntax_folds_after_a_multi_caret_edit_are_looked_up() {
        use text3_core::{Change, Transaction};
        let src = "a\nb\nc\nd\ne\nf\ng\nh\n";
        let mut ed = Editor::new();
        ed.execute(Command::Insert(src.into()));
        let folds = vec![0..3, 2..5, 4..7, 5..8];
        let rev = ed.document().revision();
        ed.set_syntax_folds(rev, Some(folds.clone()));
        let before = ed.document().rope().clone();
        // Carets at the ends of lines 1 and 4; Enter at both.
        ed.execute(Command::SetSelections(vec![(3, 3), (9, 9)]));
        ed.execute(Command::Insert("\n".into()));
        let after = ed.document().rope().clone();
        let mut tx = Transaction::new();
        tx.push(Change::insert(3, "\n"));
        tx.push(Change::insert(10, "\n"));
        assert_eq!(after.to_string(), {
            let mut r = before.clone();
            r.insert(3, "\n");
            r.insert(10, "\n");
            r.to_string()
        });
        let exact = |line: usize| {
            let at = tx.map_pos(before.line_to_char(line.min(before.len_lines())));
            after.char_to_line(at.min(after.len_chars()))
        };
        let want: Vec<std::ops::Range<usize>> =
            folds.iter().map(|r| exact(r.start)..exact(r.end)).collect();
        // Lines between the carets move by one, lines below both by two.
        assert_eq!(want, vec![0..4, 3..7, 5..9, 7..10]);
        assert_eq!(ed.syntax_folds.as_ref().map(|(_, f)| f.clone()), Some(want));
    }

    #[test]
    fn syntax_folds_replace_indentation_folds() {
        let src = "int main(void)\n{\nif (x) {\nreturn 1;\n}\n  return 0;\n    }\n";
        let mut ed = Editor::new();
        ed.execute(Command::Insert(src.into()));
        ed.execute(Command::PlaceCaret {
            at: 0,
            extend: false,
        });
        // Indentation folding finds nothing at the `if`.
        assert!(!ed.is_fold_start(2, 4));
        assert!(!ed.toggle_fold(2, 4));
        let folds = text3_language::Highlighter::new()
            .folds(text3_language::Lang::C, src.as_bytes(), None)
            .unwrap();
        // A result for an older revision is ignored.
        let rev = ed.document().revision();
        ed.set_syntax_folds(text3_core::Revision(rev.0 - 1), Some(folds.clone()));
        assert!(!ed.is_fold_start(2, 4));
        ed.set_syntax_folds(rev, Some(folds));
        assert!(ed.is_fold_start(2, 4) && ed.is_fold_start(0, 4));
        assert!(!ed.is_fold_start(3, 4));
        // Folding the `if` hides its body only; `}` stays visible.
        assert!(ed.toggle_fold(2, 4));
        assert_eq!(ed.fold_map(4).hidden(), std::slice::from_ref(&(3..4)));
        assert!(ed.toggle_fold(0, 4));
        assert_eq!(ed.fold_map(4).hidden(), std::slice::from_ref(&(1..6)));
        assert!(ed.toggle_fold(0, 4), "unfold");
        // An edit above carries the folds down a line until the next parse.
        ed.execute(Command::Insert("// x\n".into()));
        assert!(ed.is_fold_start(3, 4) && !ed.is_fold_start(0, 4));
        assert!(ed.is_folded(3));
        assert_eq!(ed.fold_map(4).hidden(), std::slice::from_ref(&(4..5)));
        assert!(ed.unfold_all());
        // Back to indentation folding.
        ed.clear_syntax_folds();
        assert!(!ed.is_fold_start(3, 4));
    }

    /// Syntax folds found for an earlier revision are taken while every
    /// edit since kept every line where it was, and folds the syntax worker
    /// reports unchanged stay only while those held are the ones it last
    /// gave, not moved by an edit since (#821).
    #[test]
    fn syntax_folds_of_earlier_revisions_and_unchanged_ones() {
        let src = "int main(void)\n{\nif (x) {\nreturn 1;\n}\n  return 0;\n    }\n";
        let mut ed = Editor::new();
        ed.execute(Command::Insert(src.into()));
        let folds = text3_language::Highlighter::new()
            .folds(text3_language::Lang::C, src.as_bytes(), None)
            .unwrap();
        let typed = |ed: &mut Editor, at: usize, s: &str| {
            ed.execute(Command::PlaceCaret { at, extend: false });
            ed.execute(Command::Insert(s.into()));
            ed.document().revision()
        };
        let rev = ed.document().revision();
        assert!(!ed.syntax_folds_held(), "none held");
        assert!(!ed.syntax_folds_unchanged(rev));
        ed.set_syntax_folds(rev, Some(folds.clone()));
        assert!(ed.syntax_folds_held() && ed.syntax_folds_unchanged(rev));
        // Typing within a line moves no fold: an earlier result is this
        // revision's.
        let typed_rev = typed(&mut ed, 4, "x");
        assert!(ed.syntax_folds_held());
        assert!(ed.syntax_folds_unchanged(rev) && ed.syntax_folds_unchanged(typed_rev));
        ed.clear_syntax_folds();
        ed.set_syntax_folds(rev, Some(folds.clone()));
        assert!(ed.is_fold_start(2, 4), "taken from the earlier revision");
        assert!(ed.syntax_folds_held());
        // A line added above them moves them: they are no longer those
        // given, and a result from before it is ignored.
        let moved = typed(&mut ed, 0, "\n");
        assert!(!ed.syntax_folds_held() && !ed.syntax_folds_unchanged(moved));
        ed.set_syntax_folds(typed_rev, Some(std::iter::once(0..5).collect()));
        assert!(!ed.is_fold_start(0, 4) && ed.is_fold_start(3, 4), "ignored");
        assert!(ed.syntax_folds_unchanged(typed_rev), "ignored there too");
        let shifted: Vec<_> = folds.iter().map(|r| r.start + 1..r.end + 1).collect();
        ed.set_syntax_folds(moved, Some(shifted.clone()));
        assert!(ed.syntax_folds_held() && ed.syntax_folds_unchanged(moved));
        // An ignored result leaves the folds held as not the latest given.
        ed.set_syntax_folds(typed_rev, Some(shifted));
        assert!(!ed.syntax_folds_held());
        ed.clear_syntax_folds();
        assert!(!ed.syntax_folds_held());
    }

    #[test]
    fn place_caret_snaps_out_of_grapheme() {
        let mut ed = Editor::new();
        ed.execute(Command::Insert("e\u{301}x".into()));
        ed.execute(Command::PlaceCaret {
            at: 1,
            extend: false,
        });
        assert_eq!(ed.selections().primary(), Selection::cursor(0));
    }

    #[test]
    fn preferred_newline_detection() {
        for t in ["a\nb\r\n", "a\r\nb\n", "a\rb", "a", "", "\r", "\r\n"] {
            assert_eq!(
                preferred_newline_rope(&ropey::Rope::from_str(t)),
                preferred_newline(t),
                "{t:?}"
            );
        }
        // A line break after many chunks.
        let mut b = ropey::RopeBuilder::new();
        b.append(&"x".repeat(5000));
        b.append("\r");
        b.append("\nrest");
        let rope = b.finish();
        assert!(rope.chunks().count() > 1);
        assert_eq!(preferred_newline_rope(&rope), "\r\n");
        assert_eq!(preferred_newline("a\nb\r\n"), "\n");
        assert_eq!(preferred_newline("a\r\nb\n"), "\r\n");
        assert_eq!(preferred_newline("a\rb"), "\r");
        assert_eq!(preferred_newline("a"), platform_newline());
    }

    impl SaveOutcome {
        fn is_saved(&self) -> bool {
            matches!(self, SaveOutcome::Saved)
        }
    }

    #[test]
    fn csv_cell_edit_is_one_undo_step_and_saves_only_that_field() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.csv");
        let original = "id,name,note\r\n1,\"Äiti\",🙂 ok\r\n2,Ville,x";
        fs::write(&path, original).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        let table = text3_tools::csv::parse(&ed.document().text(), ',');
        let edit = table.edit_cell(2, 1, "Kalle, \"K\"").unwrap();
        ed.replace_range(edit.range, &edit.text);
        let edited = "id,name,note\r\n1,\"Äiti\",🙂 ok\r\n2,\"Kalle, \"\"K\"\"\",x";
        assert_eq!(ed.document().text(), edited);
        assert!(ed.document().is_dirty());
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), original, "one undo restores all");
        assert!(!ed.document().is_dirty());
        ed.execute(Command::Redo);
        assert!(matches!(ed.save(), SaveOutcome::Saved));
        assert_eq!(fs::read(&path).unwrap(), edited.as_bytes());
    }

    #[test]
    fn json_tree_edits_are_undo_steps_and_save_only_their_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.json");
        let original = "{\r\n    \"nimi\": \"Äiti\",\r\n    \"luvut\": [\r\n        1,\r\n        2\r\n    ]\r\n}\r\n";
        fs::write(&path, original).unwrap();
        let mut ed = Editor::open(&path).unwrap();
        let doc = text3_tools::json::doc(&ed.document().text()).unwrap();
        let e = doc
            .set_value(doc.find(&[0]).unwrap(), "Isä 🙂")
            .unwrap()
            .unwrap();
        ed.replace_range(e.range, &e.text);
        let doc = text3_tools::json::doc(&ed.document().text()).unwrap();
        let e = doc.delete(doc.find(&[1, 0]).unwrap()).unwrap();
        ed.replace_range(e.range, &e.text);
        let edited =
            "{\r\n    \"nimi\": \"Isä 🙂\",\r\n    \"luvut\": [\r\n        2\r\n    ]\r\n}\r\n";
        assert_eq!(ed.document().text(), edited);
        ed.execute(Command::Undo);
        assert!(ed.document().text().contains("        1,\r\n        2\r\n"));
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), original, "one undo per edit");
        assert!(!ed.document().is_dirty());
        ed.execute(Command::Redo);
        ed.execute(Command::Redo);
        assert!(matches!(ed.save(), SaveOutcome::Saved));
        assert_eq!(fs::read(&path).unwrap(), edited.as_bytes());
    }
}
