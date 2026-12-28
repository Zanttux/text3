use super::*;
use crate::icons::{self, Icon, OwnedSeg};
use crate::menu::MenuAction;
use crate::theme;
use eframe::egui::{self, Color32, Pos2, Rect};

const EXAMPLE: &str = include_str!("../../../../docs/wiki/examples/outline-lite.icons");
const WIKI_PAGE: &str = include_str!("../../../../docs/wiki/Make-your-own-icon-pack.md");

const SAVE: &[Seg] = &[Seg::Line(&[(1.0, 1.0), (2.0, 2.0)])];

#[test]
fn the_wiki_example_loads_without_skips() {
    let pack = parse_bytes(EXAMPLE.as_bytes()).unwrap();
    assert!(pack.skipped.is_empty(), "{:?}", pack.skipped);
    assert_eq!(pack.name.as_deref(), Some("Outline Lite"));
    assert_eq!(pack.len(), 10);
    for id in ["file.new", "tab.pin", "toolbar.more", "edit.find"] {
        assert!(pack.get(id).is_some(), "{id}");
    }
    assert!(matches!(
        pack.segs("edit.find").unwrap()[0],
        OwnedSeg::Circle(..)
    ));
    assert!(matches!(
        pack.segs("edit.undo").unwrap()[1],
        OwnedSeg::Curve(_)
    ));
}

/// Every id the wiki lists is a real command or one of the extras, and
/// every command is listed.
#[test]
fn the_wiki_lists_every_icon_id() {
    for a in MenuAction::ALL {
        assert!(
            WIKI_PAGE.contains(&format!("`{}`", a.command_id())),
            "{a:?}"
        );
    }
    for id in EXTRA_IDS {
        assert!(WIKI_PAGE.contains(&format!("`{id}`")), "{id}");
    }
    assert!(WIKI_PAGE.contains(&format!("{MAX_ICONS} icons")));
    assert!(WIKI_PAGE.contains(&format!("{MAX_SEGMENTS} strokes")));
    assert!(WIKI_PAGE.contains(&format!("{MAX_KB} KB")));
}

#[test]
fn every_id_is_valid_and_the_extras_are_not_commands() {
    for a in MenuAction::ALL {
        assert!(valid_id(a.command_id()), "{a:?}");
    }
    for id in EXTRA_IDS {
        assert!(valid_id(id));
        assert!(MenuAction::from_id(id).is_none(), "{id}");
    }
}

#[test]
fn a_bad_icon_is_skipped_and_the_others_stay() {
    let pack = parse(
        "[a]\nline 1 1 5 5\n[b]\nline 1 1 99 5\n[c]\nfoo 1 2\n[d]\ncircle 8 8 3\n[e]\ncurve 1 1 2 2 3 3\n[f]\n",
    );
    assert!(pack.get("a").is_some() && pack.get("d").is_some());
    for id in ["b", "c", "e", "f"] {
        assert!(pack.get(id).is_none(), "{id}");
    }
    let whys: Vec<_> = pack
        .skipped
        .iter()
        .map(|s| (s.id.as_str(), s.why))
        .collect();
    assert_eq!(
        whys,
        [
            ("b", Why::Range),
            ("c", Why::Syntax),
            ("e", Why::Syntax),
            ("f", Why::Syntax)
        ]
    );
    assert_eq!(pack.skipped[0].line, 4, "the line of the first problem");
}

#[test]
fn numbers_are_checked() {
    for bad in [
        "line 1 1 NaN 5",
        "line 1 1 inf 5",
        "line 1 1 -2.5 5",
        "line 1 1 18.1 5",
        "line 1 1 1e40 5",
        "line 1 1 5",
        "line 1",
        "closed 1 1 5 5",
        "circle 8 8 0",
        "circle 8 8 10.5",
        "circle 8 8 -1",
        "circle 8 8",
        "circle 8 8 2 2",
        "curve 1 1 2 2 3 3 4 4 5 5",
        "line 1,5 2,5",
    ] {
        let pack = parse(&format!("[x]\n{bad}\n"));
        assert!(pack.get("x").is_none(), "{bad}");
        assert_eq!(pack.skipped.len(), 1, "{bad}");
    }
    let edge = parse("[x]\nline -2 18 18 -2\ncircle 8 8 10\ncircle 8 8 0.1\n");
    assert_eq!(edge.segs("x").unwrap().len(), 3);
}

#[test]
fn segment_and_point_limits() {
    let seg = "line 1 1 5 5\n";
    let ok = parse(&format!("[x]\n{}", seg.repeat(MAX_SEGMENTS)));
    assert_eq!(ok.segs("x").unwrap().len(), MAX_SEGMENTS);
    let over = parse(&format!(
        "[x]\n{}[y]\ncircle 8 8 2\n",
        seg.repeat(MAX_SEGMENTS + 1)
    ));
    assert!(over.get("x").is_none());
    assert_eq!(over.skipped[0].why, Why::TooBig);
    assert!(over.get("y").is_some(), "the next icon is read");

    let pts = |n: usize| "line".to_owned() + &" 1 1".repeat(n);
    assert!(
        parse(&format!("[x]\n{}\n", pts(MAX_POINTS)))
            .get("x")
            .is_some()
    );
    let big = parse(&format!("[x]\n{}\n", pts(MAX_POINTS + 1)));
    assert!(big.get("x").is_none());
    assert_eq!(big.skipped[0].why, Why::TooBig);
}

#[test]
fn only_the_first_200_icons_are_read() {
    let text: String = (0..MAX_ICONS + 5)
        .map(|i| format!("[i{i}]\nline 1 1 5 5\n"))
        .collect();
    let pack = parse(&text);
    assert_eq!(pack.len(), MAX_ICONS);
    assert_eq!(pack.skipped.len(), 1);
    assert_eq!(pack.skipped[0].why, Why::TooMany);
}

#[test]
fn duplicates_keep_the_first() {
    let pack = parse("[x]\nline 1 1 5 5\n[x]\nline 2 2 6 6\n");
    assert_eq!(
        &**pack.segs("x").unwrap(),
        &[OwnedSeg::Line(vec![(1.0, 1.0), (5.0, 5.0)].into())]
    );
    assert_eq!(pack.skipped[0].why, Why::Duplicate);
}

#[test]
fn oversized_and_non_text_files_are_refused() {
    let big = vec![b'#'; MAX_KB as usize * 1024 + 1];
    assert_eq!(parse_bytes(&big).unwrap_err(), PackError::TooLarge);
    assert_eq!(
        parse_bytes(&[0xff, 0xfe, 0x00, 0x80]).unwrap_err(),
        PackError::Encoding
    );
    let exact = vec![b'#'; MAX_KB as usize * 1024];
    assert!(parse_bytes(&exact).unwrap().is_empty());
}

/// Hostile text never panics and never gives an unusable icon.
#[test]
fn hostile_text_is_survived() {
    let mut inputs: Vec<String> = vec![
        String::new(),
        "\u{feff}[x]\r\nline 1 1 5 5\r\n".into(),
        "[".into(),
        "]".into(),
        "[]\nline 1 1 2 2".into(),
        "[[x]]\nline 1 1 2 2".into(),
        "[X]\nline 1 1 2 2".into(),
        "[../x]\nline 1 1 2 2".into(),
        format!("[{}]\nline 1 1 2 2", "a".repeat(5000)),
        "line 1 1 2 2\n[x]".into(),
        "name = \u{0}\nauthor =\n= x".into(),
        "[x]\nline \u{0} 1 2 2".into(),
        format!("[x]\nline {}", "9".repeat(100_000)),
        "[x]\n#\n# line 1 1 2 2\nline 1 1 2 2 # trailing".into(),
    ];
    // Bytes of every value, in short runs.
    for seed in 0u32..200 {
        let mut x = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
        let s: String = (0..300)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                b"[]line closed curve circle 0123456789.-eNaN #\n=x"[(x % 48) as usize] as char
            })
            .collect();
        inputs.push(s);
    }
    for text in inputs {
        let pack = parse(&text);
        assert!(pack.len() <= MAX_ICONS);
        for id in ["x", "a"] {
            if let Some(icon) = pack.segs(id) {
                assert!(!icon.is_empty() && icon.len() <= MAX_SEGMENTS);
            }
        }
    }
    let ok = parse("[x]\nline 1 1 5 5 # trailing\n");
    assert!(ok.get("x").is_some());
    let name = parse(&format!("name = {}\n", "n".repeat(500)));
    assert_eq!(name.name.unwrap().chars().count(), 100);
    assert!(parse("[X]\nline 1 1 2 2").get("X").is_none());
    assert!(parse("[../x]\nline 1 1 2 2").is_empty());
}

#[test]
fn missing_icons_fall_back_to_the_built_in_one() {
    let pack = parse("[file.save]\nline 1 1 5 5\n[file.open]\nline 1 1 99 5\n");
    let builtin = icons::of(MenuAction::Save).unwrap();
    assert_ne!(
        pick(Some(&pack), "file.save", builtin),
        Icon::Builtin(builtin)
    );
    // Invalid in the pack, absent from the pack, no pack at all.
    assert_eq!(pick(Some(&pack), "file.open", SAVE), Icon::Builtin(SAVE));
    assert_eq!(pick(Some(&pack), "file.new", SAVE), Icon::Builtin(SAVE));
    assert_eq!(pick(None, "file.save", SAVE), Icon::Builtin(SAVE));
}

/// Pack strokes take the palette's colour and width in dark, light and
/// high contrast: nothing is stored in the pack.
#[test]
fn a_pack_follows_the_palette() {
    let pack = parse_bytes(EXAMPLE.as_bytes()).unwrap();
    let icon = pack.get("edit.find").unwrap();
    for p in [
        &theme::DARK,
        &theme::LIGHT,
        &theme::HIGH_CONTRAST,
        &theme::LIGHT_HIGH_CONTRAST,
    ] {
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(28.0, 24.0));
            icons::paint(
                ui.painter(),
                rect,
                &icon,
                p.text,
                icons::stroke_width(p.high_contrast),
            );
        });
        out.textures_delta.clear();
        assert!(!out.shapes.is_empty());
        for s in &out.shapes {
            let (colour, width) = match &s.shape {
                egui::Shape::Path(path) => (path.stroke.color.clone(), path.stroke.width),
                egui::Shape::CubicBezier(c) => (c.stroke.color.clone(), c.stroke.width),
                other => panic!("unexpected {other:?}"),
            };
            assert_ne!(p.text, Color32::TRANSPARENT);
            assert_eq!(width, if p.high_contrast { 2.0 } else { 1.5 });
            assert!(matches!(colour, egui::epaint::ColorMode::Solid(c) if c == p.text));
        }
    }
}

fn settings_dir() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("icons/mine")).unwrap();
    std::fs::create_dir_all(d.path().join("icons/empty")).unwrap();
    std::fs::write(d.path().join("icons/mine").join(FILE), EXAMPLE).unwrap();
    d
}

#[test]
fn load_reads_only_the_chosen_pack() {
    let d = settings_dir();
    assert_eq!(load(d.path(), "mine").unwrap().len(), 10);
    assert!(matches!(load(d.path(), "empty"), Err(PackError::Read(_))));
    assert!(matches!(load(d.path(), "missing"), Err(PackError::Read(_))));
    assert!(matches!(
        load(&d.path().join("none"), "mine"),
        Err(PackError::Read(_))
    ));
    for bad in ["", "..", "../mine", "a/b", "mine/", "NUL", "com1.txt"] {
        assert!(load(d.path(), bad).is_err(), "{bad:?}");
    }
}

#[test]
fn load_refuses_a_large_file_and_a_directory() {
    let d = settings_dir();
    std::fs::write(
        d.path().join("icons/empty").join(FILE),
        vec![b'#'; MAX_KB as usize * 1024 + 10],
    )
    .unwrap();
    assert_eq!(load(d.path(), "empty").unwrap_err(), PackError::TooLarge);
    std::fs::create_dir_all(d.path().join("icons/dir").join(FILE)).unwrap();
    assert!(matches!(load(d.path(), "dir"), Err(PackError::Read(_))));
}

#[test]
fn list_names_pack_folders_only() {
    let d = settings_dir();
    std::fs::write(d.path().join("icons/stray.icons"), "x").unwrap();
    assert_eq!(list(d.path()), ["mine"]);
    assert!(list(&d.path().join("none")).is_empty());
    for i in 0..MAX_PACKS + 5 {
        let p = d.path().join(format!("icons/p{i:03}"));
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join(FILE), "").unwrap();
    }
    assert_eq!(list(d.path()).len(), MAX_PACKS);
}

/// Replacing the active pack frees the old one: loading a pack again and
/// again keeps one pack alive, not one per load (no leak).
#[test]
fn replacing_a_pack_frees_it() {
    let first = parse(EXAMPLE);
    let weak = Arc::downgrade(first.segs("edit.find").unwrap());
    set_active(Some(first));
    assert!(weak.upgrade().is_some(), "alive while active");
    let mut weaks = Vec::new();
    for _ in 0..50 {
        let pack = parse_bytes(EXAMPLE.as_bytes()).unwrap();
        weaks.push(Arc::downgrade(pack.segs("edit.find").unwrap()));
        set_active(Some(pack));
    }
    assert!(weak.upgrade().is_none(), "the first pack is freed");
    assert_eq!(weaks.iter().filter(|w| w.upgrade().is_some()).count(), 1);
    set_active(None);
    assert!(weaks.iter().all(|w| w.upgrade().is_none()), "none kept");
    // With no active pack the built-in set is drawn. Checked here: the
    // active pack is shared by all tests, which run at the same time.
    assert_eq!(
        icons::themed(MenuAction::Open),
        icons::of(MenuAction::Open).map(Icon::Builtin)
    );
}
