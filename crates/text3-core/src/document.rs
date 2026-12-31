use ropey::{Rope, RopeSlice};

use crate::transaction::{EditError, Transaction};

/// Monotonic edit counter. Increases on every applied edit, undo and redo;
/// background work tagged with an older revision is stale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(pub u64);

impl Revision {
    /// The first revision of a new document. Every document gets its own
    /// range of 2^32 revisions, so a document that replaces another under
    /// the same tab (revert, reopen with another encoding) never repeats
    /// its predecessor's revisions and caches keyed by revision cannot be
    /// mistaken for fresh. Edits still count up by one.
    pub fn fresh() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Revision(NEXT.fetch_add(1, Ordering::Relaxed) << 32)
    }
}

/// Line-ending style observed in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// No line breaks.
    None,
    Lf,
    CrLf,
    Cr,
    /// More than one style is present; the text is kept as-is.
    Mixed,
}

impl LineEnding {
    pub fn detect(text: &str) -> Self {
        Self::detect_chunks(std::iter::once(text))
    }

    /// Detect over text given in pieces (e.g. rope chunks) without
    /// joining them. Stops early once the text is known to be mixed.
    pub fn detect_chunks<'a>(chunks: impl IntoIterator<Item = &'a str>) -> Self {
        let mut scan = LineEndingScan::default();
        for chunk in chunks {
            scan.feed(chunk);
            if scan.mixed() {
                return Self::Mixed;
            }
        }
        scan.finish()
    }
}

/// [`LineEnding::detect_chunks`] one piece at a time, for text that passes
/// by once, such as a file being read (#312): the same answer for the same
/// text, however it is cut into pieces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineEndingScan {
    lf: bool,
    crlf: bool,
    cr: bool,
    /// A '\r' ending the previous piece, not yet known to start "\r\n".
    pending_cr: bool,
}

impl LineEndingScan {
    /// Read the next piece of the text.
    pub fn feed(&mut self, chunk: &str) {
        if self.mixed() {
            return;
        }
        let bytes = chunk.as_bytes();
        let mut i = 0;
        if self.pending_cr && !bytes.is_empty() {
            if bytes[0] == b'\n' {
                self.crlf = true;
                i = 1;
            } else {
                self.cr = true;
            }
            self.pending_cr = false;
        }
        // Most chunks hold no '\r', so only '\n' can be in them: two
        // memchr scans instead of a byte loop (the status bar asks
        // after every keystroke, #206).
        if !bytes[i..].contains(&b'\r') {
            self.lf = self.lf || bytes[i..].contains(&b'\n');
            return;
        }
        while i < bytes.len() {
            match bytes[i] {
                b'\r' if i + 1 == bytes.len() => self.pending_cr = true,
                b'\r' if bytes[i + 1] == b'\n' => {
                    self.crlf = true;
                    i += 1;
                }
                b'\r' => self.cr = true,
                b'\n' => self.lf = true,
                _ => {}
            }
            i += 1;
        }
    }

    /// More than one style was seen: nothing later changes the answer.
    pub fn mixed(&self) -> bool {
        u8::from(self.lf) + u8::from(self.crlf) + u8::from(self.cr) > 1
    }

    /// The style of the whole text read.
    pub fn finish(self) -> LineEnding {
        let cr = self.cr || self.pending_cr;
        match (self.lf, self.crlf, cr) {
            (false, false, false) => LineEnding::None,
            (true, false, false) => LineEnding::Lf,
            (false, true, false) => LineEnding::CrLf,
            (false, false, true) => LineEnding::Cr,
            _ => LineEnding::Mixed,
        }
    }
}

/// How many line breaks of each kind a text has (#752): kept for the
/// status bar's line-ending style, so an edit is accounted for by counting
/// the lines it changed again instead of scanning the whole text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineEndingCounts {
    pub lf: u64,
    pub crlf: u64,
    pub cr: u64,
}

impl LineEndingCounts {
    /// The breaks in `text`, a whole number of lines (or a whole text):
    /// a CR at the very end counts as a CR.
    pub fn of(text: RopeSlice<'_>) -> Self {
        let mut counter = LineEndingCounter::default();
        for chunk in text.chunks() {
            counter.feed(chunk);
        }
        counter.finish()
    }

    /// The style these breaks make: as [`LineEnding::detect`] of the text.
    pub fn style(&self) -> LineEnding {
        match (self.lf > 0, self.crlf > 0, self.cr > 0) {
            (false, false, false) => LineEnding::None,
            (true, false, false) => LineEnding::Lf,
            (false, true, false) => LineEnding::CrLf,
            (false, false, true) => LineEnding::Cr,
            _ => LineEnding::Mixed,
        }
    }

    /// These counts of `before`, for `after`, counting only the `changed`
    /// lines again (whole lines, so a CR and an LF never part at their
    /// edges; [`crate::stats::changed_lines`]).
    pub fn update(self, before: &Rope, after: &Rope, changed: &crate::stats::Changed) -> Self {
        let old = Self::of(crate::stats::lines_slice(before, changed.old.clone()));
        let new = Self::of(crate::stats::lines_slice(after, changed.new.clone()));
        debug_assert!(
            self.lf >= old.lf && self.crlf >= old.crlf && self.cr >= old.cr,
            "counts {self:?} are not of `before`"
        );
        let apply = |total: u64, minus: u64, plus: u64| total.saturating_sub(minus) + plus;
        Self {
            lf: apply(self.lf, old.lf, new.lf),
            crlf: apply(self.crlf, old.crlf, new.crlf),
            cr: apply(self.cr, old.cr, new.cr),
        }
    }
}

/// [`LineEndingCounts`] of a text given in pieces (rope chunks, or a file
/// as it is read), however it is cut: a CR ending one piece is matched
/// with an LF starting the next.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineEndingCounter {
    counts: LineEndingCounts,
    pending_cr: bool,
}

impl LineEndingCounter {
    /// Count the next piece of the text.
    pub fn feed(&mut self, chunk: &str) {
        let n = &mut self.counts;
        let bytes = chunk.as_bytes();
        let mut i = 0;
        if self.pending_cr && !bytes.is_empty() {
            if bytes[0] == b'\n' {
                n.crlf += 1;
                i = 1;
            } else {
                n.cr += 1;
            }
            self.pending_cr = false;
        }
        let rest = &bytes[i..];
        // Most pieces hold no '\r': count the '\n's alone, 64 bytes at a
        // time into a byte (at most 64 fits), which compiles to vector
        // code (#762 review: about as fast as the `contains` scan it
        // replaced, four times faster than counting one at a time).
        if !rest.contains(&b'\r') {
            n.lf += count_lf(rest);
            return;
        }
        while i < bytes.len() {
            match bytes[i] {
                b'\r' if i + 1 == bytes.len() => self.pending_cr = true,
                b'\r' if bytes[i + 1] == b'\n' => {
                    n.crlf += 1;
                    i += 1;
                }
                b'\r' => n.cr += 1,
                b'\n' => n.lf += 1,
                _ => {}
            }
            i += 1;
        }
    }

    /// The counts of the whole text fed; a CR at its very end is a CR.
    pub fn finish(self) -> LineEndingCounts {
        let mut n = self.counts;
        n.cr += u64::from(self.pending_cr);
        n
    }
}

/// How many '\n' bytes `bytes` holds.
fn count_lf(bytes: &[u8]) -> u64 {
    let (blocks, tail) = bytes.as_chunks::<64>();
    let mut n: u64 = blocks
        .iter()
        .map(|b| u64::from(b.iter().fold(0u8, |a, &x| a + u8::from(x == b'\n'))))
        .sum();
    n += tail.iter().filter(|&&b| b == b'\n').count() as u64;
    n
}

#[derive(Debug, Clone)]
pub struct Document {
    rope: Rope,
    revision: Revision,
    /// History entries are tagged with unique ids. The id of the newest
    /// undo entry identifies the current content state in history.
    /// History entries: an id and the transactions to apply, in order, to
    /// step back (or forward). Most entries hold one transaction; grouped
    /// edits (see [`Document::merge_undo_since`]) hold several.
    undo: Vec<(u64, Vec<Transaction>)>,
    redo: Vec<(u64, Vec<Transaction>)>,
    next_id: u64,
    /// Entries no group may take in (see [`Document::keep_apart`]).
    apart: Vec<u64>,
    /// History position (top undo id, `None` = empty history) of the last
    /// clean state: the loaded file, the last save, or a fresh empty buffer.
    saved: Option<u64>,
    /// The edits that produced each recent revision (the revision after
    /// them, the transactions in order), for positions that follow the
    /// text: [`Document::map_since`]. Bounded by [`LOG_ENTRIES`] and
    /// [`LOG_BYTES`].
    log: std::collections::VecDeque<(Revision, Vec<Transaction>)>,
    log_bytes: usize,
    /// No edits, undo or redo while set ([`Document::set_read_only`]).
    read_only: bool,
}

/// At most this many recent edits are kept for [`Document::map_since`].
const LOG_ENTRIES: usize = 512;
/// … holding at most this much inserted text.
const LOG_BYTES: usize = 4 << 20;

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

impl Document {
    /// An empty document. It is clean until edited.
    pub fn new() -> Self {
        Self {
            rope: Rope::new(),
            revision: Revision::fresh(),
            undo: Vec::new(),
            redo: Vec::new(),
            next_id: 0,
            apart: Vec::new(),
            saved: None,
            log: std::collections::VecDeque::new(),
            log_bytes: 0,
            read_only: false,
        }
    }

    /// A document whose content matches a file just loaded from disk.
    pub fn from_saved_text(text: &str) -> Self {
        Self::from_saved_rope(Rope::from_str(text))
    }

    /// [`Self::from_saved_text`] for a rope built while the file was read.
    pub fn from_saved_rope(rope: Rope) -> Self {
        let mut doc = Self::new();
        doc.rope = rope;
        doc
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// True when content differs from the last save, judged by history
    /// position: undoing back to the saved state makes the document clean.
    pub fn is_dirty(&self) -> bool {
        self.saved != self.position()
    }

    fn position(&self) -> Option<u64> {
        self.undo.last().map(|(id, _)| *id)
    }

    /// Record that the current content was written to disk successfully.
    /// Call only after the save has completed.
    pub fn mark_saved(&mut self) {
        self.saved = self.position();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Take no edits, undo or redo until set back (Text³ is quitting and
    /// has kept this text for the next start, #604): [`Self::apply`]
    /// fails with [`EditError::ReadOnly`], undo and redo do nothing.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.read_only = read_only;
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Apply `tx` as one undoable step. Empty transactions are ignored.
    pub fn apply(&mut self, tx: &Transaction) -> Result<(), EditError> {
        if tx.is_empty() {
            return Ok(());
        }
        self.apply_step(tx)
    }

    /// [`Self::apply`] that makes an undo step also when `tx` is empty: a
    /// reload that changed only the file's encoding (#1190).
    pub fn apply_step(&mut self, tx: &Transaction) -> Result<(), EditError> {
        if self.read_only {
            return Err(EditError::ReadOnly);
        }
        let inverse = tx.apply(&mut self.rope)?;
        let id = self.next_id;
        self.next_id += 1;
        self.undo.push((id, vec![inverse]));
        self.redo.clear();
        self.bump();
        self.record(vec![tx.clone()]);
        Ok(())
    }

    /// The history entry of the last edit made or redone (`None` before any
    /// or when everything is undone), for [`Document::is_applied`].
    pub fn last_edit(&self) -> Option<u64> {
        self.undo.last().map(|(id, _)| *id)
    }

    /// Whether history entry `edit` (from [`Document::last_edit`]) is in
    /// the text (`Some(true)`) or undone (`Some(false)`); `None` once it
    /// is gone from the history (an edit after undoing it, or grouped).
    pub fn is_applied(&self, edit: u64) -> Option<bool> {
        // Undo entries are in the order of their ids.
        if self.undo.binary_search_by_key(&edit, |(id, _)| *id).is_ok() {
            Some(true)
        } else if self.redo.iter().any(|(id, _)| *id == edit) {
            Some(false)
        } else {
            None
        }
    }

    /// The last edit made stays an undo step of its own: later grouping
    /// does not take it in (a reload from disk, #1190).
    pub fn keep_apart(&mut self) {
        let mut apart = std::mem::take(&mut self.apart);
        apart.retain(|id| self.is_applied(*id).is_some());
        apart.extend(self.last_edit());
        self.apart = apart;
    }

    /// Number of undo entries, to pass to [`Document::merge_undo_since`].
    pub fn undo_mark(&self) -> usize {
        self.undo.len()
    }

    /// Turn every undo entry added since `mark` into one, so a series of
    /// edits (a macro run) undoes in one step. Positions inside the group
    /// stop being reachable; a save point among them leaves the document
    /// dirty, as it should.
    ///
    /// An entry kept apart stays by itself: only what follows it is grouped.
    pub fn merge_undo_since(&mut self, mark: usize) {
        let after_apart = self
            .undo
            .iter()
            .rposition(|(id, _)| self.apart.contains(id))
            .map_or(0, |i| i + 1);
        let mark = mark.max(after_apart);
        if self.undo.len() <= mark + 1 {
            return;
        }
        let tail = self.undo.split_off(mark);
        let id = tail.last().map_or(0, |(id, _)| *id);
        let group: Vec<Transaction> = tail.into_iter().rev().flat_map(|(_, txs)| txs).collect();
        self.undo.push((id, group));
    }

    pub fn undo(&mut self) -> bool {
        self.step(false).is_some()
    }

    pub fn redo(&mut self) -> bool {
        self.step(true).is_some()
    }

    /// Undo and return where carets belong afterwards, or `None` if there
    /// was nothing to undo.
    pub fn undo_carets(&mut self) -> Option<Vec<usize>> {
        self.step(false)
    }

    pub fn redo_carets(&mut self) -> Option<Vec<usize>> {
        self.step(true)
    }

    fn step(&mut self, redo: bool) -> Option<Vec<usize>> {
        if self.read_only {
            return None;
        }
        let (from, to) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        let (id, txs) = from.pop()?;
        let carets = txs
            .last()
            .map(Transaction::caret_positions)
            .unwrap_or_default();
        // History entries were produced from valid edits of this exact rope
        // state, so applying them cannot fail; on error, roll back what was
        // applied and keep the entry.
        let mut inverses = Vec::with_capacity(txs.len());
        for tx in &txs {
            match tx.apply(&mut self.rope) {
                Ok(inv) => inverses.push(inv),
                Err(_) => {
                    for inv in inverses.iter().rev() {
                        let _ = inv.apply(&mut self.rope);
                    }
                    from.push((id, txs));
                    return None;
                }
            }
        }
        inverses.reverse();
        to.push((id, inverses));
        self.bump();
        self.record(txs);
        Some(carets)
    }

    fn record(&mut self, txs: Vec<Transaction>) {
        self.log_bytes += txs.iter().map(Transaction::text_len).sum::<usize>();
        self.log.push_back((self.revision, txs));
        while self.log.len() > LOG_ENTRIES || (self.log_bytes > LOG_BYTES && self.log.len() > 1) {
            if let Some((_, old)) = self.log.pop_front() {
                self.log_bytes -= old.iter().map(Transaction::text_len).sum::<usize>();
            }
        }
    }

    /// Where `positions` (char indices at revision `since`) are now, after
    /// the edits made since, in order. Returns false, leaving them alone,
    /// when those edits are no longer known (too many or too large since,
    /// or another document).
    pub fn map_since(&self, since: Revision, positions: &mut [usize]) -> bool {
        if since == self.revision {
            return true;
        }
        let Some(first) = self.log.iter().position(|(r, _)| r.0 == since.0 + 1) else {
            return false;
        };
        for (_, txs) in self.log.iter().skip(first) {
            for tx in txs {
                tx.map_positions(positions);
            }
        }
        true
    }

    /// How many bytes of text the edits since revision `since` put in,
    /// without collecting them: a cheap bound to check before
    /// [`Self::edits_since`]. `None` as there.
    pub fn inserted_bytes_since(&self, since: Revision) -> Option<usize> {
        if since == self.revision {
            return Some(0);
        }
        let first = self.log.iter().position(|(r, _)| r.0 == since.0 + 1)?;
        Some(
            self.log
                .iter()
                .skip(first)
                .flat_map(|(_, txs)| txs.iter())
                .map(Transaction::text_len)
                .sum(),
        )
    }

    /// The edits made since revision `since`, in order, each as the char
    /// range it replaced (in the text as it was then) and the number of
    /// chars it put there. `None` when those edits are no longer known
    /// (see [`Self::map_since`]).
    pub fn edits_since(&self, since: Revision) -> Option<Vec<(std::ops::Range<usize>, usize)>> {
        if since == self.revision {
            return Some(Vec::new());
        }
        let first = self.log.iter().position(|(r, _)| r.0 == since.0 + 1)?;
        Some(
            self.log
                .iter()
                .skip(first)
                .flat_map(|(_, txs)| txs.iter())
                .flat_map(|tx| tx.changes().iter())
                .map(|c| (c.range.clone(), c.text.chars().count()))
                .collect(),
        )
    }

    fn bump(&mut self) {
        self.revision = Revision(self.revision.0 + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Change;

    /// #762 review: the counter gives the same counts however the text
    /// is cut into pieces (a CR ending one piece and an LF starting the
    /// next are one CRLF), and counts '\n' right across 64-byte blocks.
    #[test]
    fn line_ending_counts_in_pieces_equal_the_whole() {
        let text = "a\nb\r\nc\rd\r\r\n\n".repeat(37) + &"x\n".repeat(100) + "\r";
        let whole = {
            let mut c = LineEndingCounter::default();
            c.feed(&text);
            c.finish()
        };
        assert_eq!(whole.lf, 37 * 2 + 100);
        assert_eq!(whole.crlf, 37 * 2);
        assert_eq!(whole.cr, 37 * 2 + 1);
        for cut in [1, 2, 3, 63, 64, 65, 200] {
            let mut c = LineEndingCounter::default();
            let bytes = text.as_bytes();
            for piece in bytes.chunks(cut) {
                c.feed(std::str::from_utf8(piece).unwrap());
            }
            assert_eq!(c.finish(), whole, "pieces of {cut}");
        }
        assert_eq!(LineEndingCounts::of(Rope::from_str(&text).slice(..)), whole);
    }

    /// #312: the line-ending scan of a file read piece by piece gives what
    /// detecting over the whole text gives, wherever the pieces are cut
    /// (also between a '\r' and its '\n').
    #[test]
    fn a_scan_in_pieces_detects_as_the_whole_text() {
        let parts = ["a", "\n", "\r\n", "\r", "é", "bc"];
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..3000 {
            let text: String = (0..next() % 12)
                .map(|_| parts[(next() % parts.len() as u64) as usize])
                .collect();
            let mut scan = LineEndingScan::default();
            let mut rest = text.as_str();
            while !rest.is_empty() {
                let mut cut = 1 + (next() % 3) as usize;
                while !rest.is_char_boundary(cut.min(rest.len())) {
                    cut += 1;
                }
                let (piece, after) = rest.split_at(cut.min(rest.len()));
                scan.feed(piece);
                scan.feed("");
                rest = after;
            }
            assert_eq!(scan.finish(), LineEnding::detect(&text), "{text:?}");
        }
    }

    #[test]
    fn a_step_kept_apart_is_never_grouped() {
        let mut doc = Document::from_saved_text("");
        let mark = doc.undo_mark();
        let add = |doc: &mut Document, t: &str| {
            let end = doc.len_chars();
            doc.apply(&Transaction::single(Change::insert(end, t)))
                .unwrap();
        };
        add(&mut doc, "a");
        add(&mut doc, "R");
        doc.keep_apart();
        add(&mut doc, "b");
        add(&mut doc, "c");
        doc.merge_undo_since(mark);
        assert!(doc.undo());
        assert_eq!(doc.text(), "aR");
        assert!(doc.undo());
        assert_eq!(doc.text(), "a");
    }

    #[test]
    fn an_empty_step_is_undone_and_redone_like_any() {
        let mut doc = Document::from_saved_text("a");
        doc.apply_step(&Transaction::new()).unwrap();
        doc.mark_saved();
        assert!(!doc.is_dirty() && doc.can_undo());
        assert!(doc.undo() && doc.is_dirty());
        assert!(doc.redo() && !doc.is_dirty());
        assert_eq!(doc.text(), "a");
    }

    #[test]
    fn positions_follow_edits_undo_and_redo() {
        let mut doc = Document::from_saved_text("one\ntwo\nthree\n");
        let start = doc.revision();
        // "two" starts at 4, "three" at 8.
        doc.apply(&Transaction::single(Change::insert(0, "zero\n")))
            .unwrap();
        let mut p = [4, 8];
        assert!(doc.map_since(start, &mut p));
        assert_eq!(p, [9, 13]);
        let mid = doc.revision();
        assert!(doc.undo());
        let mut q = [9, 13];
        assert!(doc.map_since(mid, &mut q));
        assert_eq!(q, [4, 8], "undo moves them back");
        assert!(doc.redo());
        let mut r = [4, 8];
        assert!(doc.map_since(start, &mut r));
        assert_eq!(r, [9, 13], "edit, undo and redo in a row");
        let other = Document::from_saved_text("x");
        assert!(
            !other.map_since(start, &mut [0]),
            "another document's revision"
        );
    }

    #[test]
    fn edits_since_lists_replaced_ranges_in_order() {
        let mut doc = Document::from_saved_text("one\ntwo\n");
        let start = doc.revision();
        assert_eq!(doc.edits_since(start), Some(Vec::new()));
        doc.apply(&Transaction::single(Change::replace(4..7, "zwei")))
            .unwrap();
        assert!(doc.undo());
        assert_eq!(
            doc.edits_since(start),
            Some(vec![(4..7, 4), (4..8, 3)]),
            "the edit, then its undo"
        );
        let other = Document::from_saved_text("x");
        assert_eq!(other.edits_since(start), None);
    }

    #[test]
    fn line_ending_detection_is_chunk_independent() {
        for text in [
            "",
            "a",
            "a\nb\n",
            "a\r\nb\r\n",
            "a\rb\r",
            "a\nb\r\n",
            "a\r",
            "\r\n",
            "x\r\ny\rz",
            "\r\r\n",
        ] {
            let whole = LineEnding::detect(text);
            // Every split point, including inside "\r\n".
            for k in 0..=text.len() {
                let (a, b) = text.split_at(k);
                assert_eq!(LineEnding::detect_chunks([a, b]), whole, "{text:?} at {k}");
            }
        }
        // Three chunks, each style alone or after the others.
        for (a, b, c, want) in [
            ("x\ny\n", "z\n", "w", LineEnding::Lf),
            ("x\ny\n", "z", "w\r", LineEnding::Mixed),
            ("x\r", "\ny", "z\r\n", LineEnding::CrLf),
            ("x\r", "\ny", "z\n", LineEnding::Mixed),
            ("x\r", "y", "z", LineEnding::Cr),
            ("xy", "z", "", LineEnding::None),
        ] {
            assert_eq!(
                LineEnding::detect_chunks([a, b, c]),
                want,
                "{a:?} {b:?} {c:?}"
            );
        }
        assert_eq!(LineEnding::detect("a\r\nb\r\n"), LineEnding::CrLf);
        assert_eq!(LineEnding::detect("a\r"), LineEnding::Cr);
        assert_eq!(LineEnding::detect("a\nb\r\n"), LineEnding::Mixed);
    }

    #[test]
    fn merged_edits_undo_and_redo_as_one_step() {
        let mut doc = Document::from_saved_text("abc");
        doc.apply(&Transaction::single(Change::insert(0, "0")))
            .unwrap();
        let mark = doc.undo_mark();
        doc.apply(&Transaction::single(Change::insert(4, "d")))
            .unwrap();
        doc.apply(&Transaction::single(Change::delete(1..2)))
            .unwrap();
        doc.apply(&Transaction::single(Change::insert(0, ">")))
            .unwrap();
        doc.merge_undo_since(mark);
        assert_eq!(doc.text(), ">0bcd");
        assert!(doc.undo());
        assert_eq!(doc.text(), "0abc", "the whole group at once");
        assert!(doc.redo());
        assert_eq!(doc.text(), ">0bcd");
        assert!(doc.undo() && doc.undo());
        assert_eq!(doc.text(), "abc");
        assert!(!doc.is_dirty());
        doc.merge_undo_since(doc.undo_mark()); // nothing to merge
        assert!(!doc.undo());
    }

    #[test]
    fn insert_undo_redo() {
        let mut doc = Document::from_saved_text("hello");
        doc.apply(&Transaction::single(Change::insert(5, " world")))
            .unwrap();
        assert_eq!(doc.text(), "hello world");
        assert!(doc.is_dirty());
        assert!(doc.undo());
        assert_eq!(doc.text(), "hello");
        assert!(doc.redo());
        assert_eq!(doc.text(), "hello world");
        assert!(!doc.redo());
    }

    #[test]
    fn multi_change_transaction_undoes_as_one_step() {
        let mut doc = Document::from_saved_text("abc");
        let mut tx = Transaction::new();
        tx.push(Change::insert(0, "1"))
            .push(Change::replace(2..3, "B"))
            .push(Change::delete(3..4));
        doc.apply(&tx).unwrap();
        assert_eq!(doc.text(), "1aB");
        assert!(doc.undo());
        assert_eq!(doc.text(), "abc");
        assert!(!doc.can_undo());
    }

    #[test]
    fn a_new_document_never_repeats_another_documents_revisions() {
        let mut a = Document::from_saved_text("one");
        let b = Document::from_saved_text("one");
        assert_ne!(a.revision(), b.revision());
        let start = a.revision();
        let mut tx = Transaction::new();
        tx.push(Change::insert(0, "x"));
        a.apply(&tx).unwrap();
        assert_eq!(a.revision(), Revision(start.0 + 1), "edits count by one");
        assert_ne!(Document::new().revision(), start);
    }

    #[test]
    fn invalid_transaction_leaves_document_untouched() {
        let mut doc = Document::from_saved_text("abc");
        let start = doc.revision();
        let mut tx = Transaction::new();
        tx.push(Change::insert(0, "x")).push(Change::delete(2..99));
        let err = doc.apply(&tx).unwrap_err();
        assert!(matches!(err, EditError::OutOfBounds { len: 4, .. }));
        assert_eq!(doc.text(), "abc");
        assert_eq!(doc.revision(), start);
        assert!(!doc.can_undo());
    }

    #[test]
    #[allow(clippy::reversed_empty_ranges)]
    fn inverted_range_is_rejected() {
        let mut doc = Document::from_saved_text("abc");
        let err = doc
            .apply(&Transaction::single(Change::delete(2..1)))
            .unwrap_err();
        assert_eq!(err, EditError::InvertedRange { start: 2, end: 1 });
    }

    #[test]
    fn new_edit_clears_redo() {
        let mut doc = Document::new();
        doc.apply(&Transaction::single(Change::insert(0, "a")))
            .unwrap();
        doc.undo();
        doc.apply(&Transaction::single(Change::insert(0, "b")))
            .unwrap();
        assert!(!doc.can_redo());
    }

    #[test]
    fn revision_increases_on_every_mutation() {
        let mut doc = Document::new();
        let r0 = doc.revision();
        doc.apply(&Transaction::single(Change::insert(0, "a")))
            .unwrap();
        let r1 = doc.revision();
        doc.undo();
        let r2 = doc.revision();
        assert!(r0 < r1 && r1 < r2);
    }

    #[test]
    fn empty_transaction_is_noop() {
        let mut doc = Document::from_saved_text("x");
        doc.apply(&Transaction::new()).unwrap();
        doc.apply(&Transaction::single(Change::insert(1, "")))
            .unwrap();
        assert!(!doc.is_dirty());
        assert!(!doc.can_undo());
    }

    #[test]
    fn undo_to_saved_point_is_clean_and_redo_is_dirty() {
        let mut doc = Document::from_saved_text("a");
        doc.apply(&Transaction::single(Change::insert(1, "b")))
            .unwrap();
        doc.mark_saved();
        doc.apply(&Transaction::single(Change::insert(2, "c")))
            .unwrap();
        assert!(doc.is_dirty());
        doc.undo();
        assert!(!doc.is_dirty());
        doc.undo();
        assert!(doc.is_dirty());
        doc.redo();
        assert!(!doc.is_dirty());
    }

    /// An edit's history entry is applied, undone, or gone once a new
    /// edit replaces the redo history (#568).
    #[test]
    fn edits_are_applied_undone_or_gone() {
        let mut doc = Document::from_saved_text("a");
        assert_eq!(doc.last_edit(), None);
        doc.apply(&Transaction::single(Change::insert(1, "b")))
            .unwrap();
        let first = doc.last_edit().unwrap();
        doc.apply(&Transaction::single(Change::insert(2, "c")))
            .unwrap();
        let second = doc.last_edit().unwrap();
        assert_ne!(first, second);
        assert_eq!(doc.is_applied(first), Some(true));
        doc.undo();
        assert_eq!(doc.is_applied(second), Some(false));
        assert_eq!(doc.is_applied(first), Some(true));
        doc.undo();
        assert_eq!(doc.is_applied(first), Some(false));
        doc.redo();
        assert_eq!(doc.is_applied(first), Some(true));
        assert_eq!(doc.last_edit(), Some(first));
        doc.apply(&Transaction::single(Change::insert(0, "x")))
            .unwrap();
        assert_eq!(doc.is_applied(second), None, "redo history replaced");
        assert_eq!(doc.is_applied(first), Some(true));
    }

    #[test]
    fn unreachable_save_point_stays_dirty() {
        let mut doc = Document::from_saved_text("a");
        doc.apply(&Transaction::single(Change::insert(1, "b")))
            .unwrap();
        doc.mark_saved();
        doc.undo();
        // Branching history discards the saved state from redo.
        doc.apply(&Transaction::single(Change::insert(1, "b")))
            .unwrap();
        assert_eq!(doc.text(), "ab");
        assert!(doc.is_dirty(), "content equal but save point unreachable");
    }

    #[test]
    fn new_document_is_clean_until_edited() {
        let mut doc = Document::new();
        assert!(!doc.is_dirty());
        doc.apply(&Transaction::single(Change::insert(0, "a")))
            .unwrap();
        assert!(doc.is_dirty());
        doc.mark_saved();
        assert!(!doc.is_dirty());
    }

    #[test]
    fn edits_preserve_crlf_and_non_ascii() {
        let mut doc = Document::from_saved_text("a\r\n🙂é\r\n");
        // Char indices: a=0 \r=1 \n=2 🙂=3 é=4
        doc.apply(&Transaction::single(Change::insert(4, "x")))
            .unwrap();
        assert_eq!(doc.text(), "a\r\n🙂xé\r\n");
        doc.undo();
        assert_eq!(doc.text(), "a\r\n🙂é\r\n");
    }

    #[test]
    fn read_only_takes_no_edit_undo_or_redo() {
        let mut d = Document::new();
        let mut tx = Transaction::new();
        tx.push(Change::insert(0, "ab"));
        d.apply(&tx).unwrap();
        let rev = d.revision();
        d.set_read_only(true);
        assert_eq!(d.apply(&tx), Err(EditError::ReadOnly));
        assert!(!d.undo());
        assert_eq!(d.undo_carets(), None);
        assert_eq!((d.text().as_str(), d.revision()), ("ab", rev));
        d.set_read_only(false);
        assert!(d.undo());
        assert_eq!(d.text(), "");
    }

    #[test]
    fn undo_reports_caret_positions() {
        let mut doc = Document::from_saved_text("abcd");
        let mut tx = Transaction::new();
        // Descending order, as multi-cursor commands emit.
        tx.push(Change::insert(3, "XX"))
            .push(Change::insert(1, "Y"));
        doc.apply(&tx).unwrap();
        assert_eq!(doc.text(), "aYbcXXd");
        assert_eq!(doc.undo_carets(), Some(vec![1, 3]));
        assert_eq!(doc.redo_carets(), Some(vec![2, 6]));
        assert_eq!(doc.redo_carets(), None);
    }

    #[test]
    fn map_since_many_carets_over_descending_line_edits() {
        let mut doc = Document::from_saved_text(&"x\n".repeat(32));
        let since = doc.revision();
        let mut tx = Transaction::new();
        for line in (0..32).rev() {
            tx.push(Change::insert(line * 2, "  "));
        }
        doc.apply(&tx).unwrap();
        let mut positions: Vec<_> = (0..=64).collect();
        let expected: Vec<_> = positions.iter().map(|&p| tx.map_pos(p)).collect();
        assert!(doc.map_since(since, &mut positions));
        assert_eq!(positions, expected);
    }

    #[test]
    fn line_ending_detection() {
        assert_eq!(LineEnding::detect(""), LineEnding::None);
        assert_eq!(LineEnding::detect("a\nb\n"), LineEnding::Lf);
        assert_eq!(LineEnding::detect("a\r\nb\r\n"), LineEnding::CrLf);
        assert_eq!(LineEnding::detect("a\rb"), LineEnding::Cr);
        assert_eq!(LineEnding::detect("a\r\nb\n"), LineEnding::Mixed);
    }
}
