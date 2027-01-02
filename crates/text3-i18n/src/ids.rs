//! The message ids of the languages, stored once (#1326). Every language
//! has the ids of en-US in nearly the same order, so an embedded file says
//! `= text` where its message is the one that follows in en-US. Used by
//! build.rs to write the files and by the library to read them.

/// The id of a line that starts a message or term as `id = …`.
fn id(line: &str) -> Option<&str> {
    let end = line.find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')?;
    (end > 0 && line[end..].starts_with(" =")).then(|| &line[..end])
}

/// Every id of `en`, in order.
fn ids(en: &str) -> Vec<&str> {
    en.split_inclusive('\n').filter_map(id).collect()
}

/// The place after `id`'s in `ids`; `next` when en-US does not have it.
fn after(ids: &[&str], id: &str, next: usize) -> usize {
    ids.iter().position(|i| *i == id).map_or(next, |at| at + 1)
}

/// `text` without its comments, which only the repository needs. A line of
/// a text that starts with `#` is indented, so it is none.
#[allow(dead_code, reason = "build.rs and the tests")]
pub fn without_comments(text: &str) -> String {
    let lines = text.split_inclusive('\n');
    lines.filter(|l| !l.starts_with('#')).collect()
}

/// `text` with the ids left out that [`unpack`] finds in `en`.
#[allow(dead_code, reason = "build.rs and the tests")]
pub fn pack(text: &str, en: &str) -> String {
    let ids = ids(en);
    let (mut out, mut next) = (String::with_capacity(text.len()), 0);
    for line in text.split_inclusive('\n') {
        match id(line) {
            Some(id) if ids.get(next) == Some(&id) => {
                out.push_str(&line[id.len() + 1..]);
                next += 1;
            }
            Some(id) => {
                out.push_str(line);
                next = after(&ids, id, next);
            }
            None => out.push_str(line),
        }
    }
    out
}

/// The reverse of [`pack`]. `en` is asked for only when an id was left out;
/// `None` when it cannot be read or has too few.
#[allow(dead_code, reason = "the library, not build.rs")]
pub fn unpack(text: &str, en: impl FnOnce() -> Option<String>) -> Option<String> {
    // No message starts with `=` on its own, and a text's lines are indented.
    if !text.starts_with('=') && !text.contains("\n=") {
        return Some(text.to_owned());
    }
    let en = en()?;
    let ids = ids(&en);
    let mut out = String::with_capacity(text.len() + en.len() / 2);
    let mut next = 0;
    for line in text.split_inclusive('\n') {
        if line.starts_with('=') {
            out.push_str(ids.get(next)?);
            out.push(' ');
            next += 1;
        } else if let Some(id) = id(line) {
            next = after(&ids, id, next);
        }
        out.push_str(line);
    }
    Some(out)
}
