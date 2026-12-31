//! #1192: Select All Occurrences and Add Cursors to Line Ends.

use text3_app::editor::{Command, Editor, Refusal, VimLayer};
use text3_core::vim::{Key, Mode};

fn editor(text: &str, anchor: usize, head: usize) -> Editor {
    let mut ed = Editor::new();
    ed.execute(Command::Insert(text.to_owned()));
    ed.set_selection(anchor, head);
    ed
}

fn pairs(ed: &Editor) -> Vec<(usize, usize)> {
    ed.selections()
        .iter()
        .map(|s| (s.range().start, s.range().end))
        .collect()
}

#[test]
fn the_same_matches_as_select_next_until_it_stops() {
    let text = "foo bar foo_x Foo foo\r\n\u{e4}foo \u{1F600}foo";
    for at in [1, 19, 21, text.chars().count()] {
        let mut all = editor(text, at, at);
        all.execute(Command::SelectAllOccurrences);
        let mut next = editor(text, at, at);
        loop {
            let before = pairs(&next);
            next.execute(Command::SelectNextOccurrence);
            if pairs(&next) == before {
                break;
            }
        }
        assert_eq!(pairs(&all), pairs(&next), "cursor at {at}");
        assert!(all.selections().len() > 1);
    }
}

#[test]
fn the_primary_stays_and_typing_is_one_undo_step() {
    let text = "ab\r\nab\r\nab\r\n";
    let mut ed = editor(text, 6, 4);
    ed.execute(Command::SelectAllOccurrences);
    assert_eq!(pairs(&ed), [(0, 2), (4, 6), (8, 10)]);
    let p = ed.selections().primary();
    assert_eq!((p.anchor, p.head), (6, 4));
    ed.execute(Command::Insert("X".into()));
    assert_eq!(ed.document().text(), "X\r\nX\r\nX\r\n");
    ed.execute(Command::Undo);
    assert_eq!(ed.document().text(), text);
}

#[test]
fn line_ends_then_typing_is_one_undo_step() {
    let text = "a\r\n\r\nccc\r\n";
    let mut ed = editor(text, 0, text.len());
    ed.execute(Command::CursorsAtLineEnds);
    assert_eq!(pairs(&ed), [(1, 1), (3, 3), (8, 8)]);
    ed.execute(Command::Insert(";".into()));
    assert_eq!(ed.document().text(), "a;\r\n;\r\nccc;\r\n");
    ed.execute(Command::Undo);
    assert_eq!(ed.document().text(), text);
}

#[test]
fn no_word_at_the_cursor_changes_nothing_and_says_so() {
    let mut ed = editor("a  b", 2, 2);
    ed.execute(Command::SelectAllOccurrences);
    assert_eq!(pairs(&ed), [(2, 2)]);
    assert_eq!(ed.take_refusal(), Some(Refusal::NoWord));
    assert_eq!(ed.take_refusal(), None, "once");
}

#[test]
fn ten_thousand_cursors_and_one_more() {
    let mut ed = editor(&"ab\n".repeat(10_000), 1, 1);
    ed.execute(Command::SelectAllOccurrences);
    assert_eq!(ed.selections().len(), 10_000);
    assert_eq!(ed.take_refusal(), None);

    let mut ed = editor(&"ab\n".repeat(10_001), 1, 1);
    ed.execute(Command::SelectAllOccurrences);
    assert_eq!(pairs(&ed), [(1, 1)], "not even the word is selected");
    assert_eq!(ed.take_refusal(), Some(Refusal::TooMany));

    let len = ed.document().len_chars();
    ed.set_selection(0, len);
    ed.execute(Command::CursorsAtLineEnds);
    assert_eq!(pairs(&ed), [(0, len)]);
    assert_eq!(ed.take_refusal(), Some(Refusal::TooMany));
}

#[test]
fn a_fold_that_holds_a_new_cursor_opens() {
    let text = "key\nfn a() {\n    key\n}\nfn b() {\n    other\n}\nfn c() {\n    key\n}\n";
    let folded = |ed: &mut Editor| {
        for line in [1, 4, 7] {
            assert!(ed.toggle_fold(line, 4), "{line}");
        }
    };
    let mut ed = editor(text, 0, 3);
    folded(&mut ed);
    ed.execute(Command::SelectAllOccurrences);
    assert_eq!(ed.selections().len(), 3);
    assert_eq!(
        [1, 4, 7].map(|l| ed.is_folded(l)),
        [false, true, false],
        "only the folds with a cursor open"
    );

    let mut ed = editor(text, 0, 0);
    folded(&mut ed);
    let len = ed.document().len_chars();
    ed.set_selection(0, len);
    ed.execute(Command::CursorsAtLineEnds);
    assert_eq!([1, 4, 7].map(|l| ed.is_folded(l)), [false; 3]);
}

#[test]
fn a_played_macro_stops_where_the_cursors_are_refused() {
    let mut ed = editor(&"ab\n".repeat(10_001), 0, 2);
    let text = ed.document().text();
    ed.play(&[Command::SelectAllOccurrences, Command::Insert("Q".into())]);
    assert_eq!(ed.document().text(), text, "not at one occurrence only");
    assert_eq!(ed.take_refusal(), Some(Refusal::TooMany));
}

fn keys(ed: &mut Editor, layer: &mut VimLayer, keys: &str) {
    for c in keys.chars() {
        assert!(ed.vim_key(layer, Key::ch(c)).handled);
    }
}

#[test]
fn vim_visual_d_and_c_act_on_every_selection() {
    for (key, mode) in [
        ('d', Mode::Normal),
        ('x', Mode::Normal),
        ('c', Mode::Insert),
    ] {
        let text = "ab 1\r\nab 2\r\nab 3\r\n";
        let mut ed = editor(text, 0, 2);
        let mut layer = VimLayer::default();
        ed.execute(Command::SelectAllOccurrences);
        keys(&mut ed, &mut layer, &key.to_string());
        assert_eq!(ed.document().text(), " 1\r\n 2\r\n 3\r\n", "{key}");
        assert_eq!(pairs(&ed), [(0, 0), (4, 4), (8, 8)], "{key}");
        assert_eq!(layer.vim.mode(), mode, "{key}");
        ed.execute(Command::Undo);
        assert_eq!(ed.document().text(), text, "{key}: one step");
    }
}

/// The commands in a 10 MB document: few matches, exactly the limit, far
/// past it, and every line's end; then one key at 10,000 cursors.
#[test]
#[ignore = "measurement; run with --release --ignored --nocapture"]
fn speed_in_10_mb() {
    let line = "the quick brown fox jumps over the lazy dog and runs on and on\r\n";
    let lines = (10 << 20) / line.len();
    let text = |every: usize| {
        (0..lines)
            .map(|i| {
                if i % every == 0 {
                    line.replacen("lazy", "idle", 1)
                } else {
                    line.to_owned()
                }
            })
            .collect::<String>()
    };
    let time = |name: &str, ed: &mut Editor, cmd: Command| {
        let at = std::time::Instant::now();
        ed.execute(cmd);
        let took = at.elapsed();
        eprintln!(
            "{name}: {took:?}, {} cursors, {:?}",
            ed.selections().len(),
            ed.take_refusal()
        );
    };
    let select = |name: &str, every: usize, word: &str| {
        let text = text(every);
        let at = text.find(word).expect("the word");
        for _ in 0..3 {
            let mut ed = editor(&text, at, at + word.len());
            time(name, &mut ed, Command::SelectAllOccurrences);
        }
    };
    select("16 matches", lines / 16 + 1, "idle");
    select("near the limit", lines.div_ceil(10_000), "idle");
    select("over 10,000", 1, "idle");
    select("over 10,000, one letter", 1, "o");
    let text = text(1);
    let mut ed = editor(&text, 0, 0);
    time("line ends, a cursor", &mut ed, Command::CursorsAtLineEnds);
    ed.execute(Command::SelectAll);
    time("line ends, all lines", &mut ed, Command::CursorsAtLineEnds);
    ed.set_selection(0, 10_000 * line.len());
    time(
        "line ends, 10,000 lines",
        &mut ed,
        Command::CursorsAtLineEnds,
    );
    for _ in 0..3 {
        time(
            "one key at 10,000 cursors",
            &mut ed,
            Command::Insert("x".into()),
        );
    }
}
