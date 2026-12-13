//! The toolbar's items (#548): which commands it shows, in which order.
//!
//! Items are the keymap's stable command ids (`file.save`) and
//! [`SEPARATOR`]s, stored in the settings file as one comma-separated
//! `toolbar_items` value. Ids this build does not know (from a newer or
//! older version, or a command missing from this build) are kept in the
//! list but not shown, so a downgrade loses nothing. Rows are what
//! Settings › Toolbar lists: the shown items, as indices into the list.

/// A thin divider line between two groups of buttons.
pub const SEPARATOR: &str = "|";

/// More items than this are dropped when read (a hand-edited file).
pub const MAX_ITEMS: usize = 200;
/// The longest command id kept.
const MAX_ID: usize = 64;

/// The default toolbar: New Tab, Open, Save (and Print where this build
/// prints) | Undo, Redo | Find, Replace | Word Wrap, Markdown Source and
/// Preview (#548).
pub fn default_items(print: bool) -> Vec<String> {
    let mut out = vec!["file.new", "file.open", "file.save"];
    if print {
        out.push("file.print");
    }
    out.extend([
        SEPARATOR,
        "edit.undo",
        "edit.redo",
        SEPARATOR,
        "edit.find",
        "edit.replace",
        SEPARATOR,
        "view.word-wrap",
        "view.markdown-split",
    ]);
    out.into_iter().map(str::to_owned).collect()
}

/// Whether `token` can be an item: a separator, or an id of lower-case
/// letters, digits, dots and hyphens.
fn valid(token: &str) -> bool {
    token == SEPARATOR
        || (!token.is_empty()
            && token.len() <= MAX_ID
            && token
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-'))
}

/// The items of a `toolbar_items` value. Empty and malformed entries are
/// dropped; unknown ids are kept.
pub fn parse(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|t| valid(t))
        .take(MAX_ITEMS)
        .map(str::to_owned)
        .collect()
}

/// The `toolbar_items` value of `items`.
pub fn encode(items: &[String]) -> String {
    items.join(",")
}

/// Whether `item` is shown: a separator, or a command `known` to this
/// build.
fn shown(item: &str, known: &impl Fn(&str) -> bool) -> bool {
    item == SEPARATOR || known(item)
}

/// The rows Settings lists: indices of the shown items, in order.
pub fn rows(items: &[String], known: impl Fn(&str) -> bool) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| shown(&items[i], &known))
        .collect()
}

/// What the bar draws: the rows without a separator at either end or
/// right after another one (an unknown command between two separators,
/// or a separator left at an end by a removal).
pub fn bar(items: &[String], known: impl Fn(&str) -> bool) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for i in rows(items, known) {
        let sep = items[i] == SEPARATOR;
        let after_sep = out.last().is_none_or(|&j| items[j] == SEPARATOR);
        if sep && after_sep {
            continue;
        }
        out.push(i);
    }
    while out.last().is_some_and(|&j| items[j] == SEPARATOR) {
        out.pop();
    }
    out
}

/// Whether command `id` is on the toolbar.
pub fn contains(items: &[String], id: &str) -> bool {
    items.iter().any(|i| i == id)
}

/// Move row `row` one row up or down, past the neighbouring row (hidden
/// items keep their places). Returns the row it is now at, or `None` when
/// it cannot move.
pub fn move_row(
    items: &mut [String],
    known: impl Fn(&str) -> bool,
    row: usize,
    up: bool,
) -> Option<usize> {
    let rows = rows(items, known);
    let other = if up { row.checked_sub(1)? } else { row + 1 };
    let (&a, &b) = (rows.get(row)?, rows.get(other)?);
    items.swap(a, b);
    Some(other)
}

/// Move row `from` so that it lands before row `to` of the list as it
/// was (`to` = the row count: to the end), as a drag drops it. Returns
/// the row it is now at.
pub fn move_to(
    items: &mut Vec<String>,
    known: impl Fn(&str) -> bool,
    from: usize,
    to: usize,
) -> Option<usize> {
    let rows = rows(items, &known);
    let &a = rows.get(from)?;
    if to > rows.len() {
        return None;
    }
    // Where the item goes, as an index into the list before removal.
    let at = rows.get(to).copied().unwrap_or(items.len());
    let item = items.remove(a);
    let at = if at > a { at - 1 } else { at };
    items.insert(at, item);
    Some(if to > from { to - 1 } else { to })
}

/// Remove row `row`. Returns the row to select next: the one that took
/// its place, else the one before, `None` when the list is empty.
pub fn remove_row(
    items: &mut Vec<String>,
    known: impl Fn(&str) -> bool,
    row: usize,
) -> Option<usize> {
    let rows = rows(items, &known);
    let &i = rows.get(row)?;
    items.remove(i);
    let left = rows.len() - 1;
    (left > 0).then(|| row.min(left - 1))
}

/// Insert `item` after row `after` (at the end when `None` or past the
/// end). Returns its row.
pub fn insert_after(
    items: &mut Vec<String>,
    known: impl Fn(&str) -> bool,
    after: Option<usize>,
    item: &str,
) -> usize {
    let rows = rows(items, &known);
    match after.and_then(|r| rows.get(r).map(|&i| (r, i))) {
        Some((r, i)) => {
            items.insert(i + 1, item.to_owned());
            r + 1
        }
        None => {
            items.push(item.to_owned());
            rows.len()
        }
    }
}

/// Label treatment for toolbar commands. The default retains the compact row.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    #[default]
    Icons,
    IconsAndText,
    Text,
}

/// Persistent appearance; icon values are command ids from our own icon set.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Appearance {
    pub display: Display,
    pub large: bool,
    pub icons: std::collections::BTreeMap<String, String>,
}

impl Appearance {
    /// Keep a bounded, forward-compatible pair from the settings file.
    pub fn read_icon(&mut self, value: &str) {
        if let Some((action, icon)) = value.split_once(':')
            && self.icons.len() < MAX_ITEMS
            && action != SEPARATOR
            && icon != SEPARATOR
            && valid(action)
            && valid(icon)
        {
            self.icons.insert(action.to_owned(), icon.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(id: &str) -> bool {
        !id.starts_with("future.")
    }

    fn list(s: &str) -> Vec<String> {
        parse(s)
    }

    #[test]
    fn default_set_is_the_designers_and_print_where_it_prints() {
        let without = default_items(false);
        assert_eq!(
            encode(&without),
            "file.new,file.open,file.save,|,edit.undo,edit.redo,|,edit.find,edit.replace,|,view.word-wrap,view.markdown-split"
        );
        let with = default_items(true);
        assert_eq!(with[3], "file.print");
        assert_eq!(with.len(), without.len() + 1);
    }

    #[test]
    fn parse_keeps_unknown_ids_and_drops_malformed_ones() {
        let items = list(" file.save , future.thing,,|,Bad Id,x=y,edit.undo ");
        assert_eq!(items, ["file.save", "future.thing", "|", "edit.undo"]);
        assert_eq!(parse(""), Vec::<String>::new());
        assert_eq!(parse(&encode(&items)), items, "round trip");
        let many = vec!["edit.undo"; MAX_ITEMS + 10].join(",");
        assert_eq!(parse(&many).len(), MAX_ITEMS);
        assert!(parse(&"a".repeat(MAX_ID + 1)).is_empty());
    }

    #[test]
    fn rows_hide_unknown_ids_and_the_bar_tidies_separators() {
        let items = list("|,file.save,|,future.x,|,edit.undo,future.y,|");
        assert_eq!(rows(&items, known), [0, 1, 2, 4, 5, 7]);
        assert_eq!(bar(&items, known), [1, 2, 5]);
        assert!(bar(&list("|,|"), known).is_empty());
        assert!(bar(&[], known).is_empty());
    }

    #[test]
    fn moving_skips_hidden_items_and_keeps_them() {
        let mut items = list("file.new,future.x,file.save,edit.undo");
        assert_eq!(move_row(&mut items, known, 1, true), Some(0));
        assert_eq!(items, ["file.save", "future.x", "file.new", "edit.undo"]);
        assert_eq!(move_row(&mut items, known, 0, true), None);
        assert_eq!(move_row(&mut items, known, 2, false), None);
        assert_eq!(move_row(&mut items, known, 1, false), Some(2));
        assert_eq!(items, ["file.save", "future.x", "edit.undo", "file.new"]);
    }

    #[test]
    fn dragging_drops_before_the_target_row() {
        let base = list("a.a,b.b,c.c,d.d");
        let mut items = base.clone();
        assert_eq!(move_to(&mut items, known, 0, 2), Some(1));
        assert_eq!(items, ["b.b", "a.a", "c.c", "d.d"]);
        let mut items = base.clone();
        assert_eq!(move_to(&mut items, known, 3, 0), Some(0));
        assert_eq!(items, ["d.d", "a.a", "b.b", "c.c"]);
        let mut items = base.clone();
        assert_eq!(move_to(&mut items, known, 1, 4), Some(3));
        assert_eq!(items, ["a.a", "c.c", "d.d", "b.b"]);
        let mut items = base.clone();
        assert_eq!(move_to(&mut items, known, 1, 1), Some(1));
        assert_eq!(items, base, "dropped where it was");
        assert_eq!(move_to(&mut items, known, 9, 0), None);
        assert_eq!(move_to(&mut items, known, 0, 9), None);
        let mut items = list("a.a,future.x,b.b");
        assert_eq!(move_to(&mut items, known, 1, 0), Some(0));
        assert_eq!(items, ["b.b", "a.a", "future.x"]);
    }

    #[test]
    fn removing_selects_the_next_row_and_keeps_hidden_items() {
        let mut items = list("a.a,future.x,b.b,c.c");
        assert_eq!(remove_row(&mut items, known, 1), Some(1));
        assert_eq!(items, ["a.a", "future.x", "c.c"]);
        assert_eq!(remove_row(&mut items, known, 1), Some(0));
        assert_eq!(remove_row(&mut items, known, 0), None);
        assert_eq!(items, ["future.x"]);
        assert_eq!(remove_row(&mut items, known, 0), None, "no rows");
    }

    #[test]
    fn inserting_goes_after_the_selected_row() {
        let mut items = list("a.a,future.x,b.b");
        assert_eq!(insert_after(&mut items, known, Some(0), "c.c"), 1);
        assert_eq!(items, ["a.a", "c.c", "future.x", "b.b"]);
        assert_eq!(insert_after(&mut items, known, None, SEPARATOR), 3);
        assert_eq!(items.last().unwrap(), SEPARATOR);
        assert_eq!(insert_after(&mut items, known, Some(99), "d.d"), 4);
        assert!(contains(&items, "d.d"));
        let mut empty = Vec::new();
        assert_eq!(insert_after(&mut empty, known, Some(0), "a.a"), 0);
    }
}
