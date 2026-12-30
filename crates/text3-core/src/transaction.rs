use std::ops::Range;

use ropey::Rope;

/// Replace the chars in `range` with `text`.
///
/// `range` uses char indices into the document *as it is when this change is
/// applied*, i.e. after all earlier changes of the same transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub range: Range<usize>,
    pub text: String,
}

impl Change {
    pub fn insert(at: usize, text: impl Into<String>) -> Self {
        Self {
            range: at..at,
            text: text.into(),
        }
    }

    pub fn delete(range: Range<usize>) -> Self {
        Self {
            range,
            text: String::new(),
        }
    }

    pub fn replace(range: Range<usize>, text: impl Into<String>) -> Self {
        Self {
            range,
            text: text.into(),
        }
    }
}

/// An ordered group of changes applied and undone as one step.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Transaction {
    changes: Vec<Change>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    #[error("range {start}..{end} is outside the document (length {len})")]
    OutOfBounds {
        start: usize,
        end: usize,
        len: usize,
    },
    #[error("range start {start} is after its end {end}")]
    InvertedRange { start: usize, end: usize },
    /// The document takes no edits for now ([`crate::Document::set_read_only`]).
    #[error("the document is read-only")]
    ReadOnly,
}

impl Transaction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn single(change: Change) -> Self {
        Self {
            changes: vec![change],
        }
    }

    pub fn push(&mut self, change: Change) -> &mut Self {
        self.changes.push(change);
        self
    }

    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    pub fn is_empty(&self) -> bool {
        self.changes
            .iter()
            .all(|c| c.range.start == c.range.end && c.text.is_empty())
    }

    /// Caret positions after applying this transaction: the end of each
    /// change's inserted text, in final document coordinates, ascending.
    pub fn caret_positions(&self) -> Vec<usize> {
        if self.descending_nonoverlapping() {
            // Later changes are entirely to the left. Each earlier caret
            // receives the same displacement from all later changes.
            let mut shift = 0_i128;
            let mut carets = Vec::with_capacity(self.changes.len());
            for c in self.changes.iter().rev() {
                let inserted = c.text.chars().count();
                carets.push((c.range.start as i128 + inserted as i128 + shift) as usize);
                shift += inserted as i128 - (c.range.end - c.range.start) as i128;
            }
            carets.dedup();
            return carets;
        }
        if let Some(carets) = self.ascending_unaffected_carets() {
            return carets;
        }

        let mut carets: Vec<usize> = Vec::with_capacity(self.changes.len());
        for c in &self.changes {
            let inserted = c.text.chars().count();
            let removed = c.range.end.saturating_sub(c.range.start);
            for p in &mut carets {
                if *p >= c.range.end {
                    *p = *p + inserted - removed;
                } else if *p > c.range.start {
                    *p = c.range.start + inserted;
                }
            }
            carets.push(c.range.start + inserted);
        }
        carets.sort_unstable();
        carets.dedup();
        carets
    }

    fn ascending_unaffected_carets(&self) -> Option<Vec<usize>> {
        let mut carets = Vec::with_capacity(self.changes.len());
        for c in &self.changes {
            // A later edit can move any earlier caret at or to its right.
            // Inverses of descending line edits normally satisfy this.
            if c.range.start > c.range.end
                || carets.last().is_some_and(|&last| last >= c.range.start)
            {
                return None;
            }
            carets.push(c.range.start + c.text.chars().count());
        }
        Some(carets)
    }

    fn descending_nonoverlapping(&self) -> bool {
        self.changes.iter().all(|c| c.range.start <= c.range.end)
            && self
                .changes
                .windows(2)
                .all(|pair| pair[1].range.end <= pair[0].range.start)
    }

    /// Bytes of text this transaction inserts (for bounded logs).
    pub fn text_len(&self) -> usize {
        self.changes.iter().map(|c| c.text.len()).sum()
    }

    /// Where `pos` (a char index before the transaction) ends up after it.
    /// Positions inside a replaced range move to its start.
    pub fn map_pos(&self, mut pos: usize) -> usize {
        for c in &self.changes {
            let inserted = c.text.chars().count();
            let removed = c.range.end.saturating_sub(c.range.start);
            if pos >= c.range.end {
                pos = pos + inserted - removed;
            } else if pos > c.range.start {
                pos = c.range.start;
            }
        }
        pos
    }

    /// Map many positions through one transaction, retaining their order.
    /// The common line-edit order lets each position find its affected
    /// change by binary search instead of visiting every change.
    pub(crate) fn map_positions(&self, positions: &mut [usize]) {
        if positions.len() < 16 || self.changes.len() < 16 || !self.descending_nonoverlapping() {
            for pos in positions {
                *pos = self.map_pos(*pos);
            }
            return;
        }

        // Prefix displacements in ascending document order. Descending
        // edits have original coordinates because edits to their right do
        // not move them.
        let mut shifts = Vec::with_capacity(self.changes.len() + 1);
        shifts.push(0_i128);
        for c in self.changes.iter().rev() {
            let delta = c.text.chars().count() as i128 - (c.range.end - c.range.start) as i128;
            shifts.push(shifts.last().copied().unwrap_or(0) + delta);
        }
        for pos in positions {
            let right = self.changes.partition_point(|c| c.range.end > *pos);
            let left_count = self.changes.len() - right;
            let base = if right > 0 && *pos > self.changes[right - 1].range.start {
                self.changes[right - 1].range.start
            } else {
                *pos
            };
            *pos = (base as i128 + shifts[left_count]) as usize;
        }
    }

    /// Apply to `rope`, returning the exact inverse.
    ///
    /// Validation happens against a scratch copy first so a failing
    /// transaction never leaves the rope partially edited. Cloning a rope is
    /// O(1) (shared nodes).
    pub(crate) fn apply(&self, rope: &mut Rope) -> Result<Transaction, EditError> {
        let mut scratch = rope.clone();
        let mut inverse = Vec::with_capacity(self.changes.len());
        for change in &self.changes {
            let Range { start, end } = change.range;
            if start > end {
                return Err(EditError::InvertedRange { start, end });
            }
            let len = scratch.len_chars();
            if end > len {
                return Err(EditError::OutOfBounds { start, end, len });
            }
            let removed: String = scratch.slice(start..end).into();
            scratch.remove(start..end);
            scratch.insert(start, &change.text);
            inverse.push(Change {
                range: start..start + change.text.chars().count(),
                text: removed,
            });
        }
        *rope = scratch;
        inverse.reverse();
        Ok(Transaction { changes: inverse })
    }
}

#[cfg(test)]
mod tests {
    use super::{Change, Transaction};
    use proptest::prelude::*;
    use ropey::Rope;

    // The original all-orders algorithm is kept as an independent oracle.
    fn reference_carets(tx: &Transaction) -> Vec<usize> {
        let mut carets = Vec::new();
        for c in tx.changes() {
            let inserted = c.text.chars().count();
            let removed = c.range.end.saturating_sub(c.range.start);
            for p in &mut carets {
                if *p >= c.range.end {
                    *p = *p + inserted - removed;
                } else if *p > c.range.start {
                    *p = c.range.start + inserted;
                }
            }
            carets.push(c.range.start + inserted);
        }
        carets.sort_unstable();
        carets.dedup();
        carets
    }

    fn transaction(spec: &[(u8, u8, u8)], descending: bool) -> Transaction {
        let mut spec = spec.to_vec();
        if descending {
            spec.sort_unstable_by_key(|(start, _, _)| std::cmp::Reverse(*start));
        }
        let mut tx = Transaction::new();
        let mut previous_start = usize::MAX;
        for (start, width, text) in spec {
            let start = usize::from(start);
            let end = if descending {
                (start + usize::from(width)).min(previous_start)
            } else {
                start + usize::from(width)
            };
            let inserted = match text {
                0 => "",
                1 => "a",
                2 => "é🙂",
                _ => "\n  ",
            };
            tx.push(Change::replace(start..end, inserted));
            previous_start = start;
        }
        tx
    }

    proptest! {
        #[test]
        fn random_transactions_match_reference(
            spec in prop::collection::vec((0u8..80, 0u8..8, 0u8..4), 0..40),
            positions in prop::collection::vec(0usize..100, 0..50),
        ) {
            for descending in [false, true] {
                let tx = transaction(&spec, descending);
                prop_assert_eq!(tx.caret_positions(), reference_carets(&tx));
                let expected: Vec<_> = positions.iter().map(|&p| tx.map_pos(p)).collect();
                let mut actual = positions.clone();
                tx.map_positions(&mut actual);
                prop_assert_eq!(actual, expected);
            }

            let mut insertion_points: Vec<_> = spec.iter().map(|(start, _, text)| (*start, *text)).collect();
            insertion_points.sort_unstable_by_key(|(start, _)| std::cmp::Reverse(*start));
            let mut inserts = Transaction::new();
            for (start, text) in insertion_points {
                inserts.push(Change::insert(usize::from(start), match text {
                    0 => "",
                    1 => "a",
                    2 => "é🙂",
                    _ => "  ",
                }));
            }
            let inverse = inserts.apply(&mut Rope::from_str(&"x".repeat(80))).unwrap();
            prop_assert_eq!(inverse.caret_positions(), reference_carets(&inverse));
        }
    }
}
