use super::*;
use miniz_oxide::deflate::compress_to_vec;
use zipread::MAX_RATIO;

const MANIFEST_1: &[u8] = b"format = 1\nname = Demo\nversion = 1\n";

/// One entry of a test archive, written from APPNOTE.TXT; every field can
/// be made to lie.
#[derive(Clone)]
struct E {
    name: Vec<u8>,
    local_name: Vec<u8>,
    data: Vec<u8>,
    packed: Vec<u8>,
    method: u16,
    flags: u16,
    local_flags: u16,
    size: u32,
    local_size: u32,
    crc: u32,
    attributes: u32,
    extra: Vec<u8>,
    descriptor: bool,
}

fn stored(name: &str, data: &[u8]) -> E {
    E {
        name: name.into(),
        local_name: name.into(),
        data: data.to_vec(),
        packed: data.to_vec(),
        method: 0,
        flags: 0,
        local_flags: 0,
        size: data.len() as u32,
        local_size: data.len() as u32,
        crc: crc32fast::hash(data),
        attributes: 0,
        extra: Vec::new(),
        descriptor: false,
    }
}

fn deflated(name: &str, data: &[u8]) -> E {
    E {
        method: 8,
        packed: compress_to_vec(data, 6),
        ..stored(name, data)
    }
}

fn zip(entries: &[E]) -> Vec<u8> {
    let le16 = |v: &mut Vec<u8>, n: u16| v.extend(n.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, n: u32| v.extend(n.to_le_bytes());
    let (mut out, mut dir) = (Vec::new(), Vec::new());
    for e in entries {
        let at = out.len() as u32;
        let bit = if e.descriptor { 8 } else { 0 };
        le32(&mut out, 0x0403_4b50);
        le16(&mut out, 20);
        le16(&mut out, e.local_flags | bit);
        le16(&mut out, e.method);
        le32(&mut out, 0);
        let (crc, packed, size) = if e.descriptor {
            (0, 0, 0)
        } else {
            (e.crc, e.packed.len() as u32, e.local_size)
        };
        le32(&mut out, crc);
        le32(&mut out, packed);
        le32(&mut out, size);
        le16(&mut out, e.local_name.len() as u16);
        le16(&mut out, 0);
        out.extend(&e.local_name);
        out.extend(&e.packed);
        if e.descriptor {
            le32(&mut out, 0x0807_4b50);
            le32(&mut out, e.crc);
            le32(&mut out, e.packed.len() as u32);
            le32(&mut out, e.size);
        }
        le32(&mut dir, 0x0201_4b50);
        le16(&mut dir, 3 << 8 | 20);
        le16(&mut dir, 20);
        le16(&mut dir, e.flags | bit);
        le16(&mut dir, e.method);
        le32(&mut dir, 0);
        le32(&mut dir, e.crc);
        le32(&mut dir, e.packed.len() as u32);
        le32(&mut dir, e.size);
        le16(&mut dir, e.name.len() as u16);
        le16(&mut dir, e.extra.len() as u16);
        le16(&mut dir, 0);
        le16(&mut dir, 0);
        le16(&mut dir, 0);
        le32(&mut dir, e.attributes);
        le32(&mut dir, at);
        dir.extend(&e.name);
        dir.extend(&e.extra);
    }
    let (at, len) = (out.len() as u32, dir.len() as u32);
    out.extend(dir);
    le32(&mut out, 0x0605_4b50);
    le32(&mut out, 0);
    le16(&mut out, entries.len() as u16);
    le16(&mut out, entries.len() as u16);
    le32(&mut out, len);
    le32(&mut out, at);
    le16(&mut out, 0);
    out
}

/// Stands in for the loader: the manifest must be there.
fn check(work: &Path, id: &str) -> Result<String, ()> {
    fs::read_to_string(work.join(id).join(MANIFEST)).map_err(|_| ())
}

struct Home(tempfile::TempDir);

impl Home {
    fn new() -> Self {
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join("config")).unwrap();
        Home(t)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn config(&self) -> PathBuf {
        self.path().join("config")
    }

    fn archive(&self, name: &str, data: &[u8]) -> Source {
        let path = self.path().join(name);
        fs::write(&path, data).unwrap();
        Source::Archive(path)
    }

    fn prepare(&self, source: &Source) -> Result<Prepared<String>, Error<()>> {
        prepare(&self.config(), source, check)
    }

    /// Nothing was written for a refused source.
    fn refused(&self, data: &[u8]) -> Error<()> {
        let error = self.prepare(&self.archive("pack.zip", data)).unwrap_err();
        assert!(!self.config().join(FOLDER).exists(), "{error:?}");
        assert!(!self.config().join(STAGING).exists(), "{error:?}");
        error
    }
}

fn base() -> E {
    stored(MANIFEST, MANIFEST_1)
}

/// The refusal for an archive of the manifest and `e`.
fn with(e: E) -> Error<()> {
    Home::new().refused(&zip(&[base(), e]))
}

fn entry(name: &str) -> Error<()> {
    Error::Refused(Refused::Entry(name.into()))
}

const DAMAGED: Error<()> = Error::Refused(Refused::Damaged);
const TOO_BIG: Error<()> = Error::Refused(Refused::TooBig);

#[test]
fn installs_only_the_package_files_from_a_top_folder() {
    let home = Home::new();
    let data = zip(&[
        stored("pack/", b""),
        deflated("pack/package.toml", MANIFEST_1),
        E {
            descriptor: true,
            ..deflated("pack/languages/a.language", b"name = Ay\n")
        },
        stored("pack/themes/n.theme", b"name = N\n"),
        stored("pack/README.md", b"read me"),
        stored("pack/themes/deep/x.theme", b"no"),
        stored("__MACOSX/pack/._package.toml", b"apple"),
        // What `ditto -c -k` puts beside each file.
        stored("pack/themes/._n.theme", b"apple"),
    ]);
    let ready = home
        .prepare(&home.archive("other-name.zip", &data))
        .unwrap();
    assert_eq!(
        (&ready.id[..], &ready.installed),
        ("pack", &Installed::Nothing)
    );
    let shown = ready.hash;
    commit(ready).unwrap();
    let live = home.config().join("extensions/pack");
    let files = from_folder(&live).unwrap();
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        ["languages/a.language", "package.toml", "themes/n.theme"]
    );
    assert_eq!(files["languages/a.language"], b"name = Ay\n");
    assert!(!live.join("README.md").exists());
    assert_eq!(hash(&files), shown, "what was shown is what is installed");
    assert!(!home.config().join(STAGING).exists());
}

#[test]
fn a_root_manifest_takes_the_id_from_the_file_name() {
    let home = Home::new();
    let data = zip(&[base()]);
    let ready = home.prepare(&home.archive("My.ZIP", &data));
    assert_eq!(ready.unwrap_err(), Error::BadFileName);
    let ready = home.prepare(&home.archive("my-pack.ZIP", &data)).unwrap();
    assert_eq!(ready.id, "my-pack");
    drop(ready);
    for name in ["ä.zip", "con.zip", "a.b.zip", ".zip"] {
        let error = home.prepare(&home.archive(name, &data)).unwrap_err();
        assert_eq!(error, Error::BadFileName, "{name}");
    }
    // No manifest, or two places for one.
    for data in [
        zip(&[stored("readme", b"x")]),
        zip(&[stored("a/package.toml", b""), stored("b/package.toml", b"")]),
        zip(&[stored("a/b/package.toml", b"")]),
    ] {
        assert_eq!(home.refused(&data), Error::NoManifest);
    }
}

#[test]
fn paths_that_leave_the_folder_or_name_devices_are_refused() {
    for name in [
        "/etc/passwd",
        "../x",
        "a/../../x",
        "a\\..\\x",
        "C:/x",
        "./x",
        "a//x",
        "a/CON",
        "themes/aux.theme",
        "themes/lpt1.theme",
        "x.",
        "x ",
        "a\u{0}b",
        "a\nb",
    ] {
        let error = with(stored(name, b"x"));
        assert!(
            matches!(&error, Error::Refused(Refused::Entry(_))),
            "{name:?}: {error:?}"
        );
    }
    // A path made of thousands of folders must not cost their square.
    for name in ["a/".repeat(30_000) + "x", "n".repeat(MAX_PATH + 1)] {
        assert!(matches!(
            with(stored(&name, b"x")),
            Error::Refused(Refused::Entry(_))
        ));
    }
    let mut latin = stored("x", b"x");
    latin.name = b"caf\xe9".to_vec();
    latin.local_name = latin.name.clone();
    assert!(matches!(with(latin), Error::Refused(Refused::Entry(_))));
}

#[test]
fn links_and_special_files_are_refused() {
    let mode = |mode: u32| E {
        attributes: mode << 16,
        ..stored("themes/l.theme", b"/etc/passwd")
    };
    let link = Error::Refused(Refused::Link("themes/l.theme".into()));
    assert_eq!(with(mode(0o120_777)), link);
    let reparse = E {
        attributes: 0x400,
        ..mode(0)
    };
    assert_eq!(with(reparse), link);
    // FIFO, character device, block device, socket, a folder without `/`.
    for kind in [0o010_000, 0o020_000, 0o060_000, 0o140_000, 0o040_000] {
        assert_eq!(
            with(mode(kind | 0o644)),
            entry("themes/l.theme"),
            "{kind:o}"
        );
    }
}

#[test]
fn encrypted_unknown_and_zip64_entries_are_refused() {
    let flagged = |flags: u16| E {
        flags,
        local_flags: flags,
        ..stored("x", b"x")
    };
    for flags in [1, 1 << 6, 1 << 13, 1 << 4] {
        assert_eq!(with(flagged(flags)), DAMAGED, "{flags}");
    }
    let method = E {
        method: 12,
        ..stored("x", b"x")
    };
    assert_eq!(with(method), DAMAGED);
    let zip64 = E {
        extra: vec![1, 0, 0, 0],
        ..stored("x", b"x")
    };
    assert_eq!(with(zip64), DAMAGED);
    let other_name = E {
        extra: [&[0x75, 0x70, 7, 0, 1, 0, 0, 0, 0][..], b"../x"].concat(),
        ..stored("x", b"x")
    };
    assert_eq!(with(other_name), DAMAGED);
}

#[test]
fn headers_that_disagree_are_refused() {
    let x = || stored("x", b"xx");
    for e in [
        E {
            local_name: b"y".to_vec(),
            ..x()
        },
        E {
            local_flags: 1 << 11,
            ..x()
        },
        E {
            local_size: 1,
            ..x()
        },
        // Both headers agree and both lie.
        E {
            size: 1,
            local_size: 1,
            ..x()
        },
        E {
            size: 3,
            local_size: 3,
            ..x()
        },
        E { crc: 0, ..x() },
        // Bytes after the end of the deflate stream.
        E {
            method: 8,
            packed: [compress_to_vec(b"xx", 6), vec![0]].concat(),
            ..x()
        },
        E {
            method: 8,
            packed: vec![0xff; 4],
            ..x()
        },
    ] {
        assert_eq!(with(e), DAMAGED);
    }
}

#[test]
fn damaged_or_dressed_up_archives_are_refused() {
    let home = Home::new();
    let good = zip(&[base(), stored("x", b"x")]);
    assert_eq!(home.refused(b""), DAMAGED);
    assert_eq!(home.refused(b"not a zip, but long enough to look"), DAMAGED);
    assert_eq!(home.refused(&good[..good.len() - 1]), DAMAGED);
    assert_eq!(home.refused(&[&good[..], b"tail"].concat()), DAMAGED);
    assert_eq!(home.refused(&[b"stub", &good[..]].concat()), DAMAGED);
    // A local entry the directory does not list.
    let mut hidden = good.clone();
    let count = hidden.len() - 22 + 8;
    hidden[count] = 1;
    hidden[count + 2] = 1;
    assert_eq!(home.refused(&hidden), DAMAGED);
    // Several disks.
    let mut disk = good.clone();
    let at = disk.len() - 22 + 4;
    disk[at] = 1;
    assert_eq!(home.refused(&disk), DAMAGED);
    // Every cut and every changed byte is an answer, never a crash.
    let small = zip(&[deflated(MANIFEST, MANIFEST_1)]);
    for at in 0..small.len() {
        let _ = zipread::read(&small[..at], |_, _| Ok(()));
        for byte in [0, 1, 0xff, small[at] ^ 0x80] {
            let mut changed = small.clone();
            changed[at] = byte;
            let _ = zipread::read(&changed, |_, _| Ok(()));
        }
    }
}

#[test]
fn names_that_are_one_file_somewhere_are_refused() {
    for (a, b) in [
        ("x", "x"),
        ("themes/A.theme", "themes/a.theme"),
        ("themes/a.theme", "Themes/b.theme"),
        ("a", "a/b"),
        ("a/b", "a"),
        ("d/", "d/"),
    ] {
        let data = zip(&[base(), stored(a, b""), stored(b, b"")]);
        let error = Home::new().refused(&data);
        assert!(
            matches!(&error, Error::Refused(Refused::Duplicate(_))),
            "{a:?} {b:?}: {error:?}"
        );
    }
    // A folder's own entry may come before or after what is in it.
    let data = zip(&[base(), stored("d/x", b""), stored("d/", b"")]);
    let home = Home::new();
    home.prepare(&home.archive("p.zip", &data)).unwrap();
}

#[test]
fn counts_sizes_and_ratios_are_limited_by_what_is_unpacked() {
    let many = |n: usize| {
        let mut all = vec![base()];
        all.extend((1..n).map(|i| stored(&format!("f{i}"), b"")));
        zip(&all)
    };
    let home = Home::new();
    home.prepare(&home.archive("p.zip", &many(MAX_ENTRIES)))
        .unwrap();
    assert_eq!(
        Home::new().refused(&many(MAX_ENTRIES + 1)),
        Error::Refused(Refused::TooMany)
    );
    // A bomb that tells the truth, and one that claims to be small.
    let zeros = vec![0; MAX_TOTAL + 1];
    assert_eq!(with(deflated("z", &zeros)), TOO_BIG);
    let lying = E {
        size: 10,
        local_size: 10,
        ..deflated("z", &zeros)
    };
    assert_eq!(with(lying), TOO_BIG);
    // Within the total, but packed too well.
    let ratio = deflated("z", &vec![0; 1000 * MAX_RATIO]);
    assert!(ratio.data.len() > ratio.packed.len() * MAX_RATIO);
    assert_eq!(with(ratio), TOO_BIG);
    // Together over the total.
    let half = vec![7; MAX_TOTAL / 2];
    let data = zip(&[base(), stored("a", &half), stored("b", &half)]);
    assert_eq!(Home::new().refused(&data), TOO_BIG);
    assert_eq!(Home::new().refused(&vec![0; MAX_ARCHIVE + 1]), TOO_BIG);
}

/// A package folder outside the settings folder.
fn folder(home: &Home, id: &str, version: &str) -> PathBuf {
    let dir = home.path().join("src").join(id);
    fs::create_dir_all(dir.join("themes")).unwrap();
    fs::write(
        dir.join(MANIFEST),
        format!("format = 1\nname = Demo\nversion = {version}\n"),
    )
    .unwrap();
    fs::write(dir.join("themes/n.theme"), "name = N\n").unwrap();
    dir
}

fn install(home: &Home, dir: &Path) {
    let ready = home.prepare(&Source::Folder(dir.to_owned())).unwrap();
    commit(ready).unwrap();
}

fn version(home: &Home) -> Option<String> {
    let live = folder_of(&home.config().join(FOLDER), "demo")?;
    fs::read_to_string(live.join(MANIFEST))
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix("version = ").map(str::to_owned))
}

#[test]
fn a_folder_is_copied_first_and_later_changes_have_no_effect() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    fs::write(dir.join("notes.txt"), "mine").unwrap();
    fs::create_dir(dir.join(".git")).unwrap();
    let ready = home.prepare(&Source::Folder(dir.clone())).unwrap();
    let shown = ready.hash;
    fs::write(dir.join("themes/n.theme"), "name = Changed\n").unwrap();
    commit(ready).unwrap();
    let live = home.config().join("extensions/demo");
    assert_eq!(hash_folder(&live), Some(shown));
    assert_eq!(
        fs::read(live.join("themes/n.theme")).unwrap(),
        b"name = N\n"
    );
    assert!(!live.join("notes.txt").exists() && !live.join(".git").exists());
    assert_eq!(fs::read(dir.join("notes.txt")).unwrap(), b"mine");
}

#[test]
fn one_changed_byte_changes_the_hash() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let first = hash_folder(&dir).unwrap();
    fs::write(dir.join("themes/n.theme"), "name = M\n").unwrap();
    assert_ne!(hash_folder(&dir).unwrap(), first);
    // A byte moved from a name to the content is not the same package.
    let a = Files::from([("ab".into(), b"c".to_vec())]);
    let b = Files::from([("a".into(), b"bc".to_vec())]);
    assert_ne!(hash(&a), hash(&b));
}

#[test]
fn a_copy_that_changed_after_it_was_shown_is_not_installed() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let ready = home.prepare(&Source::Folder(dir)).unwrap();
    fs::write(ready.work.join("demo/themes/n.theme"), "name = M\n").unwrap();
    commit(ready).unwrap_err();
    assert_eq!(version(&home), None);
}

#[test]
fn cancelling_and_leftovers_remove_the_staging_folder() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let ready = home.prepare(&Source::Folder(dir.clone())).unwrap();
    assert!(home.config().join(STAGING).is_dir());
    drop(ready);
    assert!(!home.config().join(STAGING).exists());
    // A day old, it was left by a crash.
    #[cfg(unix)]
    {
        let dead = home.config().join(STAGING).join("dead");
        fs::create_dir_all(dead.join("demo")).unwrap();
        age(&dead, STALE);
        let ready = home.prepare(&Source::Folder(dir)).unwrap();
        assert!(!dead.exists());
        drop(ready);
    }
    // A failed check leaves nothing either.
    let empty = home.path().join("src/empty");
    fs::create_dir(&empty).unwrap();
    let error = home.prepare(&Source::Folder(empty)).unwrap_err();
    assert_eq!(error, Error::Invalid(()));
    assert!(!home.config().join(STAGING).exists());
}

#[test]
fn the_same_files_are_noticed_and_another_version_replaces() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    install(&home, &dir);
    let again = home.prepare(&Source::Folder(dir.clone())).unwrap();
    assert_eq!(again.installed, Installed::Same);
    drop(again);
    // Installing the installed folder itself changes nothing.
    let live = home.config().join("extensions/demo");
    let ready = home.prepare(&Source::Folder(live.clone())).unwrap();
    assert_eq!(ready.installed, Installed::Same);
    drop(ready);
    let old = hash_folder(&live);
    folder(&home, "demo", "2");
    let ready = home.prepare(&Source::Folder(dir)).unwrap();
    assert_eq!(
        ready.installed,
        Installed::Other {
            folder: live,
            hash: old
        }
    );
    commit(ready).unwrap();
    assert_eq!(version(&home).as_deref(), Some("2"));
    let left: Vec<_> = installed_names(&home);
    assert_eq!(left, ["demo"]);
}

fn installed_names(home: &Home) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(home.config().join(FOLDER))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A rename that fails, or a crash (a panic, so nothing is put back), at
/// each step of a replacement: the old or the new version still loads,
/// and the next install works.
#[test]
fn a_replacement_stopped_at_any_step_leaves_a_working_package() {
    for crash in [false, true] {
        for stale in [false, true] {
            for step in 0..4 {
                let home = Home::new();
                let dir = folder(&home, "demo", "1");
                install(&home, &dir);
                if stale {
                    let old = home.config().join("extensions/demo.text3-kept");
                    fs::create_dir(&old).unwrap();
                    fs::write(old.join(MANIFEST), "version = 0\n").unwrap();
                }
                folder(&home, "demo", "2");
                let ready = home.prepare(&Source::Folder(dir.clone())).unwrap();
                let mut at = 0;
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    commit_with(ready, |from, to| {
                        at += 1;
                        if at == step + 1 {
                            assert!(!crash, "stop here");
                            return Err(io::Error::other("stop here"));
                        }
                        fs::rename(from, to)
                    })
                }));
                let what = format!("crash {crash}, stale {stale}, step {step}");
                let now = version(&home);
                assert!(matches!(now.as_deref(), Some("1" | "2")), "{what}: {now:?}");
                if let Ok(Ok(())) = result {
                    assert_eq!(now.as_deref(), Some("2"), "{what}");
                }
                install(&home, &dir);
                assert_eq!(version(&home).as_deref(), Some("2"), "{what}: retry");
            }
        }
    }
}

#[test]
fn a_crash_leftover_is_the_installed_version() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    install(&home, &dir);
    let extensions = home.config().join(FOLDER);
    fs::rename(extensions.join("demo"), extensions.join("demo.text3-kept")).unwrap();
    assert_eq!(version(&home).as_deref(), Some("1"));
    folder(&home, "demo", "2");
    let ready = home.prepare(&Source::Folder(dir)).unwrap();
    assert!(
        matches!(&ready.installed, Installed::Other { folder, .. } if folder.ends_with("demo.text3-kept"))
    );
    commit(ready).unwrap();
    assert_eq!(installed_names(&home), ["demo"]);
}

#[test]
fn the_thirty_third_package_is_refused() {
    let home = Home::new();
    for i in 0..MAX_PACKAGES {
        fs::create_dir_all(home.config().join(FOLDER).join(format!("p{i}"))).unwrap();
    }
    let dir = folder(&home, "demo", "1");
    let error = home.prepare(&Source::Folder(dir)).unwrap_err();
    assert_eq!(error, Error::TooManyPackages);
    // Replacing one of them is fine.
    let dir = folder(&home, "p1", "1");
    home.prepare(&Source::Folder(dir)).unwrap();
}

#[test]
fn a_folder_with_too_much_is_refused() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let big = fs::File::create(dir.join("big.bin")).unwrap();
    big.set_len(MAX_TOTAL as u64).unwrap();
    let error = home.prepare(&Source::Folder(dir.clone())).unwrap_err();
    assert_eq!(error, TOO_BIG);
    fs::remove_file(dir.join("big.bin")).unwrap();
    for i in 0..MAX_ENTRIES {
        fs::write(dir.join(format!("f{i}")), "").unwrap();
    }
    let error = home.prepare(&Source::Folder(dir)).unwrap_err();
    assert_eq!(error, Error::Refused(Refused::TooMany));
}

#[cfg(unix)]
#[test]
fn a_folder_with_links_or_pipes_is_refused_without_waiting() {
    use std::os::unix::fs::symlink;
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let secret = home.path().join("secret");
    fs::write(&secret, "secret").unwrap();
    for name in ["themes/s.theme", "package.toml", "notes"] {
        let path = dir.join(name);
        let kept = fs::read(&path).ok();
        let _ = fs::remove_file(&path);
        symlink(&secret, &path).unwrap();
        let error = home.prepare(&Source::Folder(dir.clone())).unwrap_err();
        assert_eq!(error, Error::Refused(Refused::Link(name.into())));
        fs::remove_file(&path).unwrap();
        if let Some(bytes) = kept {
            fs::write(&path, bytes).unwrap();
        }
    }
    // The chosen folder, and the extensions folder, as links.
    let link = home.path().join("demo");
    symlink(&dir, &link).unwrap();
    let error = home.prepare(&Source::Folder(link)).unwrap_err();
    assert_eq!(error, Error::Refused(Refused::Link("demo".into())));
    let elsewhere = home.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, home.config().join(FOLDER)).unwrap();
    let error = home.prepare(&Source::Folder(dir.clone())).unwrap_err();
    assert_eq!(error, Error::Refused(Refused::Link(FOLDER.into())));
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    fs::remove_file(home.config().join(FOLDER)).unwrap();
    // A pipe: opening it for reading would wait for a writer.
    let pipe = dir.join("themes/p.theme");
    let made = std::process::Command::new("/usr/bin/mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(made.success());
    let error = home.prepare(&Source::Folder(dir.clone())).unwrap_err();
    assert_eq!(error, entry("themes/p.theme"));
    assert_eq!(
        open_plain(&pipe, 1).unwrap_err().to_string(),
        "not a regular file"
    );
    let error = home.prepare(&Source::Archive(pipe)).unwrap_err();
    assert_eq!(error, DAMAGED);
    // A link installed by hand is replaced, its target kept.
    fs::remove_file(dir.join("themes/p.theme")).unwrap();
    fs::create_dir(home.config().join(FOLDER)).unwrap();
    let target = folder(&home, "target", "0");
    symlink(&target, home.config().join("extensions/demo")).unwrap();
    install(&home, &dir);
    assert_eq!(version(&home).as_deref(), Some("1"));
    assert_eq!(installed_names(&home), ["demo"]);
    assert!(target.join(MANIFEST).is_file());
}

#[test]
fn installed_names_are_ascii_and_windows_can_hold_every_name() {
    for name in ["themes/y\u{e4}.theme", "themes/\u{e9}.theme"] {
        assert_eq!(with(stored(name, b"x")), entry(name));
    }
    // A file that is not installed only needs a path that is allowed.
    let home = Home::new();
    let data = zip(&[base(), stored("lue min\u{e4}.txt", b"x")]);
    home.prepare(&home.archive("p.zip", &data)).unwrap();
    for name in [
        "a<b",
        "a>b",
        "a\"b",
        "a|b",
        "a?b",
        "a*b",
        "themes/CONIN$",
        "conout$.x",
    ] {
        assert_eq!(with(stored(name, b"x")), entry(name), "{name}");
    }
    let dir = folder(&home, "demo", "1");
    fs::write(dir.join("themes/\u{e4}.theme"), "name = N\n").unwrap();
    let error = home.prepare(&Source::Folder(dir.clone())).unwrap_err();
    assert!(
        matches!(&error, Error::Refused(Refused::Entry(f)) if f.ends_with(".theme")),
        "{error:?}"
    );
    // A package put there by hand is still read.
    assert!(hash_folder(&dir).is_some());
}

#[test]
fn a_browser_s_copy_number_is_not_part_of_the_id() {
    let home = Home::new();
    let data = zip(&[base()]);
    for name in ["demo (1).zip", "demo(12).zip", "demo.zip"] {
        let ready = home.prepare(&home.archive(name, &data)).unwrap();
        assert_eq!(ready.id, "demo", "{name}");
    }
    for name in ["demo (a).zip", "demo ().zip", "My Theme (1).zip"] {
        let error = home.prepare(&home.archive(name, &data)).unwrap_err();
        assert_eq!(error, Error::BadFileName, "{name}");
    }
}

#[test]
fn the_users_own_old_copy_is_left_alone() {
    for is_file in [false, true] {
        let home = Home::new();
        let dir = folder(&home, "demo", "1");
        install(&home, &dir);
        let old = home.config().join("extensions/demo.old");
        let mine = if is_file {
            old.clone()
        } else {
            fs::create_dir(&old).unwrap();
            old.join("my-backup.txt")
        };
        fs::write(&mine, "mine").unwrap();
        folder(&home, "demo", "2");
        install(&home, &dir);
        assert_eq!(fs::read(&mine).unwrap(), b"mine", "file: {is_file}");
        assert_eq!(version(&home).as_deref(), Some("2"));
        // Nor is it the package when `demo` is gone.
        fs::remove_dir_all(home.config().join("extensions/demo")).unwrap();
        assert_eq!(version(&home), None);
    }
}

#[cfg(unix)]
#[test]
fn a_leftover_that_cannot_be_deleted_blocks_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path, m| fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    install(&home, &dir);
    let locked = home.config().join("extensions/demo/notes");
    fs::create_dir(&locked).unwrap();
    fs::write(locked.join("a"), "a").unwrap();
    mode(&locked, 0o500);
    folder(&home, "demo", "2");
    install(&home, &dir);
    // The next package and the next version install, also once the
    // leftover is old enough to be tried again.
    let staging = home.config().join(STAGING);
    for work in fs::read_dir(&staging).unwrap() {
        age(&work.unwrap().path(), STALE);
    }
    install(&home, &folder(&home, "other", "1"));
    folder(&home, "demo", "3");
    install(&home, &dir);
    assert_eq!(version(&home).as_deref(), Some("3"));
    for work in fs::read_dir(&staging).unwrap() {
        let notes = work.unwrap().path().join("removed/notes");
        if notes.exists() {
            mode(&notes, 0o700);
        }
    }
}

/// Make `path` look last changed longer than `by` ago.
#[cfg(unix)]
fn age(path: &Path, by: Duration) {
    let then = std::time::SystemTime::now() - by - Duration::from_secs(60);
    fs::File::open(path).unwrap().set_modified(then).unwrap();
}

#[test]
fn another_install_s_work_folder_is_kept_until_it_is_stale() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let first = home.prepare(&Source::Folder(dir.clone())).unwrap();
    let second = home.prepare(&Source::Folder(dir.clone())).unwrap();
    assert_ne!(first.work, second.work);
    assert!(first.work.is_dir(), "in use");
    #[cfg(unix)]
    {
        age(&first.work, STALE);
        let third = home.prepare(&Source::Folder(dir)).unwrap();
        assert!(!first.work.exists() && second.work.is_dir());
        commit(third).unwrap();
        assert_eq!(version(&home).as_deref(), Some("1"));
    }
}

#[test]
fn a_package_that_changed_since_it_was_shown_is_not_replaced() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let fresh = home.prepare(&Source::Folder(dir.clone())).unwrap();
    folder(&home, "demo", "2");
    install(&home, &dir);
    commit(fresh).unwrap_err();
    assert_eq!(version(&home).as_deref(), Some("2"));
}

/// A source with many files, so that two installs overlap.
fn big(home: &Home, version: &str) -> PathBuf {
    let dir = home.path().join(version).join("demo");
    fs::create_dir_all(dir.join("themes")).unwrap();
    fs::create_dir_all(dir.join("languages")).unwrap();
    fs::write(dir.join(MANIFEST), format!("version = {version}\n")).unwrap();
    for i in 0..20 {
        fs::write(dir.join(format!("themes/{i}.theme")), "x").unwrap();
        fs::write(dir.join(format!("languages/{i}.language")), "x").unwrap();
    }
    dir
}

/// What is installed is one of the two sources, whole.
fn whole(home: &Home, sources: [&Path; 2]) {
    // Observe between commits: during one there is a moment with no `demo`
    // (it is `<id>.text3-kept` while the checked copy takes its place), and
    // a listing can straddle it. The same lock as `commit` takes.
    let _lock = Lock::take(&home.config()).unwrap();
    let live = home.config().join("extensions/demo");
    let installed = hash_folder(&live);
    assert!(
        installed.is_some() && sources.map(hash_folder).contains(&installed),
        "{:?}",
        from_folder(&live).map(|f| f.len())
    );
}

/// Install `dir` into `config`: whether it was reported as installed.
/// Preparing never fails because of another install.
fn race(config: &Path, dir: &Path) -> bool {
    let ready = prepare(config, &Source::Folder(dir.to_owned()), check).unwrap();
    commit(ready).is_ok()
}

#[test]
fn two_installs_at_once_leave_a_whole_package() {
    for round in 0..24_u64 {
        let home = Home::new();
        install(&home, &folder(&home, "demo", "1"));
        let (a, b) = (big(&home, "2"), big(&home, "3"));
        let config = home.config();
        let done = std::thread::scope(|s| {
            let first = s.spawn(|| race(&config, &a));
            let second = s.spawn(|| {
                std::thread::sleep(Duration::from_micros(round * 137 % 9000));
                race(&config, &b)
            });
            [first.join().unwrap(), second.join().unwrap()]
        });
        assert!(done.contains(&true), "round {round}");
        whole(&home, [&a, &b]);
        assert_eq!(installed_names(&home), ["demo"], "round {round}");
    }
}

/// The other process of [`two_processes_at_once_leave_a_whole_package`];
/// nothing on its own.
#[test]
fn other_process() {
    let var = std::env::var_os;
    if let (Some(config), Some(dir)) = (var("TEXT3_TEST_CONFIG"), var("TEXT3_TEST_SOURCE")) {
        for _ in 0..12 {
            race(Path::new(&config), Path::new(&dir));
        }
    }
}

#[test]
fn two_processes_at_once_leave_a_whole_package() {
    let home = Home::new();
    let (a, b) = (big(&home, "2"), big(&home, "3"));
    install(&home, &a);
    let mut other = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "extinstall::tests::other_process"])
        .env("TEXT3_TEST_CONFIG", home.config())
        .env("TEXT3_TEST_SOURCE", &b)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..12 {
        race(&home.config(), &a);
        whole(&home, [&a, &b]);
    }
    assert!(other.wait().unwrap().success());
    whole(&home, [&a, &b]);
    assert_eq!(installed_names(&home), ["demo"]);
}

#[cfg(unix)]
#[test]
fn commit_does_not_write_through_a_link() {
    let home = Home::new();
    let ready = home
        .prepare(&Source::Folder(folder(&home, "demo", "1")))
        .unwrap();
    let elsewhere = home.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, home.config().join(FOLDER)).unwrap();
    commit(ready).unwrap_err();
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
}

#[test]
fn a_plain_file_under_the_kept_name_stops_nothing() {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let extensions = home.config().join(FOLDER);
    fs::create_dir(&extensions).unwrap();
    fs::write(extensions.join(format!("demo{KEPT}")), "x").unwrap();
    assert_eq!(folder_of(&extensions, "demo"), None);
    install(&home, &dir);
    assert_eq!(installed_names(&home), ["demo"]);
}

/// Commit a package after `make` has had the lock's path.
fn commit_beside(make: impl FnOnce(&Path)) -> (Home, Result<(), CommitError>) {
    let home = Home::new();
    let dir = folder(&home, "demo", "1");
    let ready = home.prepare(&Source::Folder(dir)).unwrap();
    make(&home.config().join(LOCK));
    let result = commit(ready);
    (home, result)
}

#[test]
fn a_leftover_lock_file_blocks_nothing_whatever_its_date() {
    let day = Duration::from_secs(24 * 60 * 60);
    let now = std::time::SystemTime::now();
    for then in [now - day, now, now + day] {
        let (home, result) = commit_beside(|lock| {
            fs::write(lock, "").unwrap();
            let file = fs::OpenOptions::new().write(true).open(lock).unwrap();
            file.set_modified(then).unwrap();
        });
        result.unwrap();
        assert_eq!(version(&home).as_deref(), Some("1"));
    }
}

#[test]
fn a_folder_or_a_link_at_the_lock_s_path_is_refused_at_once() {
    let at = std::time::Instant::now();
    let (home, result) = commit_beside(|lock| fs::create_dir(lock).unwrap());
    assert!(matches!(result, Err(CommitError::Write(_))), "{result:?}");
    assert_eq!(version(&home), None);
    #[cfg(unix)]
    {
        let elsewhere = home.path().join("target");
        fs::write(&elsewhere, "keep").unwrap();
        for to in [elsewhere, home.path().join("nothing")] {
            let (home, result) =
                commit_beside(|lock| std::os::unix::fs::symlink(&to, lock).unwrap());
            assert!(matches!(result, Err(CommitError::Write(_))), "{result:?}");
            assert_eq!(version(&home), None);
        }
        assert!(!home.path().join("nothing").exists());
    }
    assert!(at.elapsed() < LOCK_WAIT);
}

/// Another process of the tests below; nothing on its own. It holds the
/// lock until it is killed, or takes it in turns, alone inside each time.
#[test]
fn lock_process() {
    let var = std::env::var_os;
    let Some(config) = var("TEXT3_TEST_LOCK").map(PathBuf::from) else {
        return;
    };
    if var("TEXT3_TEST_HOLD").is_some() {
        let _lock = Lock::take(&config).unwrap();
        fs::write(config.join("held"), "").unwrap();
        std::thread::sleep(Duration::from_secs(60));
    } else {
        take_turns(&config);
    }
}

fn take_turns(config: &Path) {
    for _ in 0..100 {
        let _lock = Lock::take(config).unwrap();
        let inside = config.join("inside");
        fs::File::create_new(&inside).expect("two hold the lock");
        std::thread::sleep(Duration::from_micros(300));
        fs::remove_file(inside).unwrap();
    }
}

fn lock_process_in(config: &Path, hold: bool) -> std::process::Child {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    command
        .args(["--exact", "extinstall::tests::lock_process"])
        .env("TEXT3_TEST_LOCK", config)
        .stdout(std::process::Stdio::null());
    if hold {
        command.env("TEXT3_TEST_HOLD", "1");
    }
    command.spawn().unwrap()
}

#[test]
fn a_killed_process_leaves_the_lock_free() {
    let home = Home::new();
    let config = home.config();
    fs::create_dir_all(&config).unwrap();
    let mut other = lock_process_in(&config, true);
    let end = std::time::Instant::now() + Duration::from_secs(30);
    while !config.join("held").exists() {
        assert!(std::time::Instant::now() < end, "no lock");
        std::thread::sleep(Duration::from_millis(5));
    }
    let waited = Lock::take_within(&config, Duration::from_millis(100));
    other.kill().unwrap();
    other.wait().unwrap();
    assert!(waited.is_err(), "held by the other");
    Lock::take_within(&config, Duration::ZERO).unwrap();
}

#[test]
fn two_processes_never_hold_the_lock_together() {
    let home = Home::new();
    let config = home.config();
    fs::create_dir_all(&config).unwrap();
    let mut other = lock_process_in(&config, false);
    take_turns(&config);
    assert!(other.wait().unwrap().success());
}

/// Another install removes the staging folder when it is empty, at any
/// moment.
#[test]
fn a_staging_folder_removed_meanwhile_is_made_again() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let home = Home::new();
    let staging = home.config().join(STAGING);
    let done = AtomicBool::new(false);
    let failed = std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                let _ = fs::remove_dir(&staging);
                std::thread::sleep(Duration::from_micros(20));
            }
        });
        let failed = (0..500).find_map(|_| work_folder(&staging).and_then(fs::remove_dir).err());
        done.store(true, Ordering::Relaxed);
        failed
    });
    assert!(failed.is_none(), "{failed:?}");
}

/// Remove (#945): the kept copy goes too and first; nothing else is touched.
#[test]
fn remove_takes_the_package_and_its_kept_copy_only() {
    let t = tempfile::tempdir().unwrap();
    let ext = t.path().join(FOLDER);
    for id in ["demo", "demo.text3-kept", "other"] {
        fs::create_dir_all(ext.join(id)).unwrap();
    }
    let gone = std::cell::RefCell::new(Vec::new());
    let trash = |p: &Path| {
        gone.borrow_mut()
            .push(p.file_name().unwrap().to_str().unwrap().to_owned());
        fs::remove_dir(p)
    };
    remove(t.path(), "demo", trash).unwrap();
    assert_eq!(*gone.borrow(), ["demo.text3-kept", "demo"]);
    for bad in ["..", "../config", "", "a/b", "demo.text3-kept"] {
        assert!(remove(t.path(), bad, trash).is_err(), "{bad}");
    }
    assert!(ext.join("other").exists());
    assert_eq!(gone.borrow().len(), 2);
}

#[cfg(unix)]
#[test]
fn remove_refuses_links() {
    let t = tempfile::tempdir().unwrap();
    let out = t.path().join("out/demo");
    fs::create_dir_all(&out).unwrap();
    let trash = |_: &Path| -> io::Result<()> { panic!("nothing goes to the trash") };
    let config = t.path().join("a");
    fs::create_dir_all(config.join(FOLDER)).unwrap();
    std::os::unix::fs::symlink(&out, config.join(FOLDER).join("demo")).unwrap();
    assert!(remove(&config, "demo", trash).is_err());
    let config = t.path().join("b");
    fs::create_dir_all(&config).unwrap();
    std::os::unix::fs::symlink(t.path().join("out"), config.join(FOLDER)).unwrap();
    assert!(remove(&config, "demo", trash).is_err());
    assert!(out.exists());
}

/// Only the kept copy is there; and a trash that fails on the second move
/// leaves the package itself.
#[test]
fn remove_with_a_kept_copy_alone_and_a_trash_that_fails_half_way() {
    let t = tempfile::tempdir().unwrap();
    let ext = t.path().join(FOLDER);
    fs::create_dir_all(ext.join("demo.text3-kept")).unwrap();
    remove(t.path(), "demo", |p| fs::remove_dir(p)).unwrap();
    assert!(!ext.join("demo.text3-kept").exists());
    for id in ["demo", "demo.text3-kept"] {
        fs::create_dir_all(ext.join(id)).unwrap();
    }
    let half = remove(t.path(), "demo", |p| {
        if p.ends_with("demo") {
            return Err(io::Error::other("full"));
        }
        fs::remove_dir(p)
    });
    assert!(matches!(half, Err(RemoveError::Trash(_))));
    assert!(ext.join("demo").exists());
}

const WASM: &[u8] = b"\0asm\x01\0\0\0";

fn refused_entry(data: &[u8], name: &str) {
    assert_eq!(Home::new().refused(data), entry(name), "{name}");
}

/// A package folder `demo` beside the settings folder, with a module.
fn code_folder(home: &Home) -> PathBuf {
    let d = home.path().join("demo");
    fs::create_dir_all(d.join("code")).unwrap();
    fs::write(d.join(MANIFEST), MANIFEST_1).unwrap();
    fs::write(d.join(MODULE), WASM).unwrap();
    d
}

#[test]
fn the_module_is_installed_replaced_and_removed_with_its_package() {
    let home = Home::new();
    let d = code_folder(&home);
    // What macOS leaves beside it stays behind.
    fs::write(d.join("code/.DS_Store"), "x").unwrap();
    fs::write(d.join("code/._commands.wasm"), "x").unwrap();
    let ready = home.prepare(&Source::Folder(d.clone())).unwrap();
    let first = ready.hash;
    commit(ready).unwrap();
    let live = home.config().join("extensions/demo");
    assert_eq!(fs::read(live.join(MODULE)).unwrap(), WASM);
    assert_eq!(fs::read_dir(live.join(CODE)).unwrap().count(), 1);
    assert_eq!(hash_folder(&live), Some(first));

    // Only the module differs: another package.
    let other = [WASM, b"\0"].concat();
    fs::write(d.join(MODULE), &other).unwrap();
    let ready = home.prepare(&Source::Folder(d)).unwrap();
    assert_ne!(ready.hash, first);
    assert!(matches!(&ready.installed, Installed::Other { hash: Some(h), .. } if *h == first));
    commit(ready).unwrap();
    assert_eq!(fs::read(live.join(MODULE)).unwrap(), other);

    let bin = home.path().join("bin");
    fs::create_dir(&bin).unwrap();
    remove(&home.config(), "demo", |p| fs::rename(p, bin.join("demo"))).unwrap();
    assert!(!live.exists() && bin.join("demo/code/commands.wasm").exists());
}

#[test]
fn a_module_swapped_behind_the_dialog_is_noticed() {
    let home = Home::new();
    let d = code_folder(&home);
    commit(home.prepare(&Source::Folder(d.clone())).unwrap()).unwrap();
    fs::write(d.join(MODULE), [WASM, b"\x01"].concat()).unwrap();
    let ready = home.prepare(&Source::Folder(d)).unwrap();
    let live = home.config().join("extensions/demo");
    fs::write(live.join(MODULE), [WASM, b"\x02"].concat()).unwrap();
    assert!(matches!(commit(ready), Err(CommitError::Changed)));
}

#[test]
fn an_archive_installs_its_module_and_the_hash_covers_it() {
    for top in ["", "demo/"] {
        let home = Home::new();
        let module = [WASM, &[7; 100][..]].concat();
        let data = zip(&[
            stored(&format!("{top}package.toml"), MANIFEST_1),
            stored(&format!("{top}code/"), b""),
            deflated(&format!("{top}code/commands.wasm"), &module),
            stored(&format!("{top}code/._commands.wasm"), b"apple"),
        ]);
        let ready = home.prepare(&home.archive("demo.zip", &data)).unwrap();
        let shown = ready.hash;
        commit(ready).unwrap();
        let live = home.config().join("extensions/demo");
        let files = from_folder(&live).unwrap();
        assert_eq!(files.keys().collect::<Vec<_>>(), [MODULE, MANIFEST]);
        assert_eq!(files[MODULE], module);
        assert_eq!(hash(&files), shown);
    }
}

#[test]
fn nothing_but_the_module_is_in_code() {
    for name in [
        "code/extra.wasm",
        "code/commands.wat",
        "code/sub/commands.wasm",
        "code/Commands.WASM",
        "Code/Commands.WASM",
        "CODE/commands.wasm",
        "Code/",
    ] {
        let shown = name.trim_end_matches('/');
        refused_entry(&zip(&[base(), stored(name, b"")]), shown);
    }
    refused_entry(&zip(&[base(), stored("code", WASM)]), "code");
    refused_entry(
        &zip(&[
            stored("demo/package.toml", MANIFEST_1),
            stored("demo/code/a.txt", b"x"),
        ]),
        "code/a.txt",
    );
    let link = E {
        attributes: 0o120_777 << 16,
        ..stored(MODULE, b"/etc/passwd")
    };
    assert_eq!(with(link), Error::Refused(Refused::Link(MODULE.into())));
    let link = E {
        attributes: 0o120_777 << 16,
        ..stored("code", b"/etc")
    };
    assert_eq!(with(link), Error::Refused(Refused::Link("code".into())));

    // The same from a folder.
    let folder_refusal = |make: fn(&Path)| {
        let home = Home::new();
        let d = code_folder(&home);
        make(&d);
        let error = home.prepare(&Source::Folder(d)).unwrap_err();
        assert!(!home.config().join(FOLDER).exists());
        error
    };
    let extra = folder_refusal(|d| fs::write(d.join("code/x"), "x").unwrap());
    assert_eq!(extra, entry("code/x"));
    let deeper = folder_refusal(|d| fs::create_dir(d.join("code/sub")).unwrap());
    assert_eq!(deeper, entry("code/sub"));
    let case = folder_refusal(|d| {
        fs::remove_file(d.join(MODULE)).unwrap();
        fs::write(d.join("code/Commands.WASM"), WASM).unwrap();
    });
    assert_eq!(case, entry("code/Commands.WASM"));
    let case = folder_refusal(|d| {
        fs::remove_dir_all(d.join(CODE)).unwrap();
        fs::create_dir(d.join("Code")).unwrap();
        fs::write(d.join("Code/Commands.WASM"), WASM).unwrap();
    });
    assert_eq!(case, entry("Code"));
    let file = folder_refusal(|d| {
        fs::remove_dir_all(d.join(CODE)).unwrap();
        fs::write(d.join(CODE), WASM).unwrap();
    });
    assert_eq!(file, entry(CODE));
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_code_or_the_module_is_refused_from_a_folder() {
    use std::os::unix::fs::symlink;
    for linked in [CODE, MODULE] {
        let home = Home::new();
        let d = code_folder(&home);
        let real = home.path().join("real");
        fs::rename(d.join(linked), &real).unwrap();
        symlink(&real, d.join(linked)).unwrap();
        let error = home.prepare(&Source::Folder(d)).unwrap_err();
        assert_eq!(error, Error::Refused(Refused::Link(linked.into())));
    }
}

/// The module has its own 4 MB; the other files keep their 8 MB.
#[test]
fn the_module_and_the_other_files_have_their_own_limits() {
    let module = |n: usize| vec![0x61; n];
    let apart = || Error::<()>::Refused(Refused::Apart(MODULE.into()));
    let fill = vec![b'x'; MAX_TOTAL - MANIFEST_1.len()];
    // Both full, from an archive and from a folder.
    let home = Home::new();
    let data = zip(&[
        base(),
        stored(MODULE, &module(MAX_MODULE)),
        stored("README", &fill),
    ]);
    let ready = home.prepare(&home.archive("demo.zip", &data)).unwrap();
    drop(ready);
    let d = code_folder(&home);
    fs::write(d.join(MODULE), module(MAX_MODULE)).unwrap();
    fs::write(d.join("README"), &fill).unwrap();
    drop(home.prepare(&Source::Folder(d.clone())).unwrap());

    // One byte more of either.
    let over = [&fill[..], b"x"].concat();
    fs::write(d.join("README"), &over).unwrap();
    assert_eq!(
        home.prepare(&Source::Folder(d.clone())).unwrap_err(),
        TOO_BIG
    );
    fs::write(d.join("README"), "x").unwrap();
    fs::write(d.join(MODULE), module(MAX_MODULE + 1)).unwrap();
    assert_eq!(home.prepare(&Source::Folder(d)).unwrap_err(), apart());
    let data = zip(&[base(), stored(MODULE, &module(MAX_MODULE + 1))]);
    assert_eq!(Home::new().refused(&data), apart());
    let data = zip(&[base(), stored("README", &over)]);
    assert_eq!(Home::new().refused(&data), TOO_BIG);
    // Room the module leaves is not room for other files, nor the reverse.
    let data = zip(&[base(), stored("README", &over), stored(MODULE, WASM)]);
    assert_eq!(Home::new().refused(&data), TOO_BIG);
}

/// Only the package's own module has that room: a file of the same name
/// elsewhere in an archive is counted with the other files.
#[test]
fn only_the_package_s_own_module_has_its_own_room() {
    let own = |n: usize| stored("demo/code/commands.wasm", &vec![0x61; n]);
    let other = |n: usize| stored("other/code/commands.wasm", &vec![0x61; n]);
    let manifest = || stored("demo/package.toml", MANIFEST_1);
    for entries in [
        [manifest(), own(MAX_MODULE), other(1)],
        [manifest(), other(MAX_MODULE + 1), own(MAX_MODULE)],
    ] {
        let home = Home::new();
        drop(
            home.prepare(&home.archive("demo.zip", &zip(&entries)))
                .unwrap(),
        );
    }
    // Past the room of the other files it is the archive that is too large.
    let data = zip(&[manifest(), own(1), other(MAX_TOTAL)]);
    assert_eq!(Home::new().refused(&data), TOO_BIG);
    let data = zip(&[manifest(), other(1), own(MAX_MODULE + 1)]);
    assert_eq!(
        Home::new().refused(&data),
        Error::Refused(Refused::Apart("demo/code/commands.wasm".into()))
    );
}

/// The expansion checks hold for the module too.
#[test]
fn a_module_that_lies_or_expands_too_much_is_refused() {
    let apart = Error::Refused(Refused::Apart(MODULE.into()));
    let big = vec![0; MAX_MODULE + 1];
    // Says it is small, unpacks past the limit.
    let lie = E {
        size: 10,
        local_size: 10,
        ..deflated(MODULE, &big)
    };
    assert_eq!(with(lie), apart);
    // Says it is huge.
    let claim = E {
        size: u32::MAX,
        local_size: u32::MAX,
        ..stored(MODULE, WASM)
    };
    assert_eq!(with(claim), apart);
    let zeros = vec![0; MAX_MODULE];
    assert!(compress_to_vec(&zeros, 6).len() * MAX_RATIO < zeros.len());
    assert_eq!(with(deflated(MODULE, &zeros)), TOO_BIG);
}
