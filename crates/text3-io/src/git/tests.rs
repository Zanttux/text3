//! Fixture repositories written byte by byte from the format
//! documentation, never by running `git`. Object ids are made up (the
//! reader does not hash), unique per object.
#![allow(clippy::unwrap_used)]

use super::*;
use miniz_oxide::deflate::compress_to_vec_zlib;
use std::fs;

/// Builds a repository folder by hand.
struct Fixture {
    dir: tempfile::TempDir,
    git: PathBuf,
    next: u32,
    hash_len: usize,
    /// Objects for a pack: id, pack type, payload (already a delta for
    /// types 6 and 7: for 6 the base's id, resolved to an offset).
    packed: Vec<(ObjectId, u8, Vec<u8>, Option<ObjectId>)>,
}

impl Fixture {
    fn new() -> Self {
        Self::with_hash(20)
    }

    fn with_hash(hash_len: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let git = dir.path().join("work").join(".git");
        fs::create_dir_all(git.join("objects/pack")).unwrap();
        fs::create_dir_all(git.join("refs/heads")).unwrap();
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        if hash_len == 32 {
            fs::write(
                git.join("config"),
                "[core]\n\trepositoryformatversion = 1\n[extensions]\n\tobjectFormat = sha256\n",
            )
            .unwrap();
        }
        Self {
            dir,
            git,
            next: 1,
            hash_len,
            packed: Vec::new(),
        }
    }

    fn work(&self) -> PathBuf {
        self.dir.path().join("work")
    }

    fn id(&mut self) -> ObjectId {
        let mut b = vec![0u8; self.hash_len];
        // Spread the first byte so the fan-out table is exercised.
        b[0] = (self.next as u8).wrapping_mul(37);
        b[1..5].copy_from_slice(&self.next.to_be_bytes());
        b[self.hash_len - 1] = 0xab;
        self.next += 1;
        ObjectId::from_bytes(&b).unwrap()
    }

    fn loose(&mut self, kind: &str, body: &[u8]) -> ObjectId {
        let id = self.id();
        let mut raw = format!("{kind} {}\0", body.len()).into_bytes();
        raw.extend_from_slice(body);
        let hex = id.hex();
        let d = self.git.join("objects").join(&hex[..2]);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(&hex[2..]), compress_to_vec_zlib(&raw, 6)).unwrap();
        id
    }

    fn tree(entries: &[(&str, &str, ObjectId)]) -> Vec<u8> {
        let mut t = Vec::new();
        for (mode, name, id) in entries {
            t.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            t.extend_from_slice(id.as_bytes());
        }
        t
    }

    fn commit_body(tree: ObjectId) -> Vec<u8> {
        format!(
            "tree {}\nauthor A <a@example.invalid> 0 +0000\ncommitter A <a@example.invalid> 0 +0000\n\nmsg\n",
            tree.hex()
        )
        .into_bytes()
    }

    fn set_main(&self, commit: ObjectId) {
        fs::write(
            self.git.join("refs/heads/main"),
            format!("{}\n", commit.hex()),
        )
        .unwrap();
    }

    fn pack_obj(&mut self, kind: u8, body: &[u8], base: Option<ObjectId>) -> ObjectId {
        let id = self.id();
        self.packed.push((id, kind, body.to_vec(), base));
        id
    }

    /// A reference delta whose base is itself.
    fn pack_self_ref(&mut self, body: &[u8]) -> ObjectId {
        let id = self.id();
        self.packed.push((id, 7, body.to_vec(), Some(id)));
        id
    }

    fn odb(&self) -> Odb {
        Odb::new(&self.git.join("objects"), self.hash_len)
    }

    fn pack_path(&self, ext: &str) -> PathBuf {
        self.git
            .join("objects/pack")
            .join(format!("pack-test.{ext}"))
    }

    /// Write the queued objects as `pack-test.pack` and its v2 index.
    fn write_pack(&mut self) {
        let mut pack = b"PACK".to_vec();
        pack.extend_from_slice(&2u32.to_be_bytes());
        pack.extend_from_slice(&(self.packed.len() as u32).to_be_bytes());
        let mut offsets: Vec<(ObjectId, u64)> = Vec::new();
        for (id, kind, body, base) in &self.packed {
            let at = pack.len() as u64;
            // Header: type and size, little-endian base-128 after 4 bits.
            let mut size = body.len();
            let mut b = (kind << 4) | (size & 0x0f) as u8;
            size >>= 4;
            while size > 0 {
                pack.push(b | 0x80);
                b = (size & 0x7f) as u8;
                size >>= 7;
            }
            pack.push(b);
            match kind {
                6 => {
                    let base_at = offsets.iter().find(|(i, _)| Some(*i) == *base).unwrap().1;
                    let mut back = at - base_at;
                    let mut bytes = vec![(back & 0x7f) as u8];
                    back >>= 7;
                    while back > 0 {
                        back -= 1;
                        bytes.push(0x80 | (back & 0x7f) as u8);
                        back >>= 7;
                    }
                    bytes.reverse();
                    pack.extend_from_slice(&bytes);
                }
                7 => pack.extend_from_slice(base.unwrap().as_bytes()),
                _ => {}
            }
            pack.extend_from_slice(&compress_to_vec_zlib(body, 6));
            offsets.push((*id, at));
        }
        pack.extend_from_slice(&vec![0u8; self.hash_len]); // trailer, unchecked
        let dir = self.git.join("objects/pack");
        fs::write(dir.join("pack-test.pack"), &pack).unwrap();

        offsets.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut idx = vec![0xff, b't', b'O', b'c', 0, 0, 0, 2];
        for first in 0..256usize {
            let n = offsets
                .iter()
                .filter(|(id, _)| (id.as_bytes()[0] as usize) <= first)
                .count() as u32;
            idx.extend_from_slice(&n.to_be_bytes());
        }
        for (id, _) in &offsets {
            idx.extend_from_slice(id.as_bytes());
        }
        for _ in &offsets {
            idx.extend_from_slice(&0u32.to_be_bytes()); // CRC, unchecked
        }
        for (_, at) in &offsets {
            idx.extend_from_slice(&(*at as u32).to_be_bytes());
        }
        fs::write(dir.join("pack-test.idx"), &idx).unwrap();
    }

    fn file(&self, rel: &str, text: &str) -> PathBuf {
        let p = self.work().join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, text).unwrap();
        p
    }
}

/// The committed bytes of `file`, through the public steps.
fn committed(file: &Path, max: usize) -> Option<FileAt> {
    let (repo, rel) = Repo::discover(file)?;
    let head = repo.head().unwrap()?;
    Some(repo.file_at(&head, &rel, max).unwrap())
}

/// A delta that copies `base[..keep]` and appends `tail`.
fn delta(base: &[u8], keep: usize, tail: &[u8]) -> Vec<u8> {
    fn size(mut n: usize, out: &mut Vec<u8>) {
        loop {
            let b = (n & 0x7f) as u8;
            n >>= 7;
            if n == 0 {
                out.push(b);
                return;
            }
            out.push(b | 0x80);
        }
    }
    let mut d = Vec::new();
    size(base.len(), &mut d);
    size(keep + tail.len(), &mut d);
    // Copy from offset 0, `keep` bytes (two size bytes).
    d.push(0x80 | 0x10 | 0x20);
    d.push((keep & 0xff) as u8);
    d.push((keep >> 8) as u8);
    for chunk in tail.chunks(127) {
        d.push(chunk.len() as u8);
        d.extend_from_slice(chunk);
    }
    d
}

#[test]
fn loose_objects_give_the_committed_file() {
    let mut f = Fixture::new();
    let blob = f.loose("blob", b"one\ntwo\n");
    let inner = f.loose("blob", b"deep\n");
    let sub = f.loose("tree", &Fixture::tree(&[("100644", "b.txt", inner)]));
    let tree = f.loose(
        "tree",
        &Fixture::tree(&[("100644", "a.txt", blob), ("40000", "src", sub)]),
    );
    let commit = f.loose("commit", &Fixture::commit_body(tree));
    f.set_main(commit);
    let a = f.file("a.txt", "one\nTWO\n");
    let b = f.file("src/b.txt", "deep\n");
    assert_eq!(
        committed(&a, 1 << 20),
        Some(FileAt::Blob(b"one\ntwo\n".to_vec()))
    );
    assert_eq!(
        committed(&b, 1 << 20),
        Some(FileAt::Blob(b"deep\n".to_vec()))
    );
    let new = f.file("new.txt", "x");
    assert_eq!(committed(&new, 1 << 20), Some(FileAt::Missing), "untracked");
    let in_sub = f.file("src/nope/c.txt", "x");
    assert_eq!(committed(&in_sub, 1 << 20), Some(FileAt::Missing));
    assert_eq!(committed(&a, 4), Some(FileAt::TooLarge), "size limit");
}

#[test]
fn packed_objects_with_deltas_and_packed_refs() {
    let mut f = Fixture::new();
    let base_text = b"alpha\nbeta\ngamma\n".repeat(20);
    let base = f.pack_obj(3, &base_text, None);
    // An offset delta on the base, then a reference delta on that one.
    let mid_text = [&base_text[..40], b"inserted\n".as_slice()].concat();
    let mid = f.pack_obj(6, &delta(&base_text, 40, b"inserted\n"), Some(base));
    let top_text = [&mid_text[..20], b"end\r\n".as_slice()].concat();
    let top = f.pack_obj(7, &delta(&mid_text, 20, b"end\r\n"), Some(mid));
    let tree_body = Fixture::tree(&[
        ("100644", "base.txt", base),
        ("100644", "mid.txt", mid),
        ("100755", "top.sh", top),
    ]);
    let tree = f.pack_obj(2, &tree_body, None);
    let commit = f.pack_obj(1, &Fixture::commit_body(tree), None);
    f.write_pack();
    fs::write(
        f.git.join("packed-refs"),
        format!(
            "# pack-refs with: peeled fully-peeled sorted \n{} refs/heads/main\n^{}\n",
            commit.hex(),
            tree.hex()
        ),
    )
    .unwrap();
    for (name, want) in [
        ("base.txt", base_text.clone()),
        ("mid.txt", mid_text),
        ("top.sh", top_text),
    ] {
        let p = f.file(name, "");
        assert_eq!(committed(&p, 1 << 20), Some(FileAt::Blob(want)), "{name}");
    }
}

#[test]
fn outside_a_work_tree_or_unborn_there_is_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("plain.txt");
    fs::write(&p, "x").unwrap();
    assert!(Repo::discover(&p).is_none(), "no repository above");

    let f = Fixture::new();
    let p = f.file("a.txt", "x");
    let (repo, rel) = Repo::discover(&p).unwrap();
    assert_eq!(rel, ["a.txt"]);
    assert_eq!(repo.head().unwrap(), None, "unborn branch: no commit yet");

    // A `.git` folder without HEAD is not a repository.
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".git/objects")).unwrap();
    let p = dir.path().join("a.txt");
    fs::write(&p, "x").unwrap();
    assert!(Repo::discover(&p).is_none());
}

#[test]
fn linked_work_tree_reads_the_shared_objects() {
    let mut f = Fixture::new();
    let blob = f.loose("blob", b"shared\n");
    let tree = f.loose("tree", &Fixture::tree(&[("100644", "s.txt", blob)]));
    let commit = f.loose("commit", &Fixture::commit_body(tree));
    // The linked work tree's own HEAD names another branch.
    let wt_git = f.git.join("worktrees/other");
    fs::create_dir_all(&wt_git).unwrap();
    fs::write(wt_git.join("HEAD"), "ref: refs/heads/topic\n").unwrap();
    fs::write(wt_git.join("commondir"), "../..\n").unwrap();
    fs::write(
        f.git.join("refs/heads/topic"),
        format!("{}\n", commit.hex()),
    )
    .unwrap();
    let other = f.dir.path().join("other");
    fs::create_dir_all(&other).unwrap();
    fs::write(
        other.join(".git"),
        format!("gitdir: {}\n", wt_git.display()),
    )
    .unwrap();
    let p = other.join("s.txt");
    fs::write(&p, "changed\n").unwrap();
    assert_eq!(committed(&p, 100), Some(FileAt::Blob(b"shared\n".to_vec())));
}

#[test]
fn sha256_repositories_and_detached_head() {
    let mut f = Fixture::with_hash(32);
    let blob = f.loose("blob", b"long ids\n");
    let tree = f.loose("tree", &Fixture::tree(&[("100644", "x.txt", blob)]));
    let commit = f.loose("commit", &Fixture::commit_body(tree));
    fs::write(f.git.join("HEAD"), format!("{}\n", commit.hex())).unwrap();
    let p = f.file("x.txt", "");
    assert_eq!(
        committed(&p, 100),
        Some(FileAt::Blob(b"long ids\n".to_vec()))
    );
}

#[test]
fn hostile_refs_and_objects_fail_without_harm() {
    let f = Fixture::new();
    fs::write(f.git.join("HEAD"), "ref: refs/../../../etc/passwd\n").unwrap();
    let p = f.file("a.txt", "x");
    let (repo, _) = Repo::discover(&p).unwrap();
    assert!(repo.head().is_err(), "a ref may not leave the repository");

    // A delta whose copy reaches past its base.
    assert!(apply_delta(b"abc", &[3, 5, 0x80 | 0x01 | 0x10, 2, 5], 100).is_err());
    // An unknown object format.
    assert_eq!(object_format("[extensions]\nobjectformat = md5\n"), None);
    assert_eq!(object_format("[core]\nbare = false\n"), Some(20));
    // Garbage where a loose object should be.
    let mut f = Fixture::new();
    let id = f.id();
    let hex = id.hex();
    let d = f.git.join("objects").join(&hex[..2]);
    fs::create_dir_all(&d).unwrap();
    fs::write(d.join(&hex[2..]), b"not zlib at all").unwrap();
    f.set_main(id);
    let p = f.file("a.txt", "x");
    let (repo, rel) = Repo::discover(&p).unwrap();
    let head = repo.head().unwrap().unwrap();
    assert!(repo.file_at(&head, &rel, 100).is_err());
}

/// A delta header claiming `base` → `target` bytes, then inserts of `n`
/// zero bytes (well compressible, so a small pack claims a lot).
fn zero_delta(base: usize, n: usize) -> Vec<u8> {
    let mut d = Vec::new();
    for mut v in [base, n] {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                d.push(b);
                break;
            }
            d.push(b | 0x80);
        }
    }
    let mut left = n;
    while left > 0 {
        let k = left.min(127);
        d.push(k as u8);
        d.extend(std::iter::repeat_n(0u8, k));
        left -= k;
    }
    d
}

/// #896 review: a reference delta that is its own base fails at once
/// instead of keeping a copy of its data per step.
#[test]
fn self_referential_delta_fails_at_once() {
    let mut f = Fixture::new();
    let id = f.pack_self_ref(&zero_delta(1 << 20, 1 << 20));
    f.write_pack();
    let t = std::time::Instant::now();
    let err = f.odb().read(&id, 8 << 20).unwrap_err();
    assert!(err.to_string().contains("loops"), "{err}");
    assert!(t.elapsed().as_secs() < 5);
}

/// Long offset-delta chains: one at Git's usual depth resolves; one past
/// the depth limit fails; the delta data kept for one object is bounded.
#[test]
fn deep_delta_chains_are_bounded() {
    // 60 deltas, each copying its base and adding a line.
    let mut f = Fixture::new();
    let mut text = b"base\n".to_vec();
    let mut prev = f.pack_obj(3, &text, None);
    for i in 0..60 {
        let tail = format!("line {i}\n");
        let d = delta(&text, text.len(), tail.as_bytes());
        text.extend_from_slice(tail.as_bytes());
        prev = f.pack_obj(6, &d, Some(prev));
    }
    f.write_pack();
    assert_eq!(f.odb().read(&prev, 1 << 20).unwrap(), (Kind::Blob, text));

    // Past the depth limit.
    let mut f = Fixture::new();
    let mut prev = f.pack_obj(3, b"x", None);
    for _ in 0..DELTA_DEPTH_MAX + 2 {
        prev = f.pack_obj(6, &delta(b"x", 1, b""), Some(prev));
    }
    f.write_pack();
    let err = f.odb().read(&prev, 1 << 20).unwrap_err();
    assert!(err.to_string().contains("too long"), "{err}");

    // 10 deltas of 64 KiB each against a 256 KiB budget: the fifth fails
    // before it is inflated.
    let mut f = Fixture::new();
    let mut prev = f.pack_obj(3, b"", None);
    for _ in 0..10 {
        prev = f.pack_obj(6, &zero_delta(0, 64 << 10), Some(prev));
    }
    f.write_pack();
    let mut odb = f.odb();
    odb.delta_budget = 256 << 10;
    let err = odb.read(&prev, 1 << 20).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::FileTooLarge, "{err}");
}

/// A loose object that inflates past the limit stops at the limit.
#[test]
fn zlib_bomb_stops_at_the_limit() {
    let mut f = Fixture::new();
    let id = f.loose("blob", &vec![0u8; 16 << 20]);
    let err = f.odb().read(&id, 1 << 20).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::FileTooLarge);
}

/// Corrupt pack indexes and packs fail without panicking.
#[test]
fn corrupt_index_and_pack_fail() {
    let build = || {
        let mut f = Fixture::new();
        let id = f.pack_obj(3, b"packed text\n", None);
        f.write_pack();
        (f, id)
    };
    // Fan-out claiming more objects than the file holds.
    let (f, id) = build();
    let mut idx = fs::read(f.pack_path("idx")).unwrap();
    let last = 8 + 255 * 4;
    idx[last..last + 4].copy_from_slice(&0x00ff_ffffu32.to_be_bytes());
    fs::write(f.pack_path("idx"), &idx).unwrap();
    assert!(f.odb().read(&id, 100).is_err());
    // Fan-out going backwards.
    let (f, id) = build();
    let mut idx = fs::read(f.pack_path("idx")).unwrap();
    let first = id.as_bytes()[0] as usize;
    if first > 0 {
        let p = 8 + (first - 1) * 4;
        idx[p..p + 4].copy_from_slice(&5u32.to_be_bytes());
        fs::write(f.pack_path("idx"), &idx).unwrap();
        assert!(f.odb().read(&id, 100).is_err());
    }
    // An offset past the end of the pack.
    let (f, id) = build();
    let mut idx = fs::read(f.pack_path("idx")).unwrap();
    let n = idx.len();
    idx[n - 4..].copy_from_slice(&0x7fff_0000u32.to_be_bytes());
    fs::write(f.pack_path("idx"), &idx).unwrap();
    assert!(f.odb().read(&id, 100).is_err());
    // A truncated pack.
    let (f, id) = build();
    let pack = fs::read(f.pack_path("pack")).unwrap();
    fs::write(f.pack_path("pack"), &pack[..pack.len() - 30]).unwrap();
    assert!(f.odb().read(&id, 100).is_err());
}

/// FIFOs and symlinks inside `.git`: never block, never read as refs.
#[cfg(unix)]
#[test]
fn fifos_and_symlinked_refs_do_not_block() {
    let fifo = |p: &Path| {
        let ok = std::process::Command::new("/usr/bin/mkfifo")
            .arg(p)
            .status()
            .unwrap()
            .success();
        assert!(ok, "mkfifo");
    };
    // `packed-refs` is a FIFO and the branch has no loose ref.
    let f = Fixture::new();
    fifo(&f.git.join("packed-refs"));
    let p = f.file("a.txt", "x");
    let (repo, _) = Repo::discover(&p).unwrap();
    let t = std::time::Instant::now();
    assert!(repo.head().is_err());
    assert!(t.elapsed().as_secs() < 5);

    // The branch ref is a symlink to a FIFO, then to a file outside.
    let f = Fixture::new();
    let outside = f.dir.path().join("outside");
    fifo(&outside);
    std::os::unix::fs::symlink(&outside, f.git.join("refs/heads/main")).unwrap();
    let p = f.file("a.txt", "x");
    let (repo, _) = Repo::discover(&p).unwrap();
    assert!(repo.head().is_err(), "a FIFO behind a symlink is refused");
    fs::remove_file(f.git.join("refs/heads/main")).unwrap();
    let text = f.dir.path().join("secret.txt");
    fs::write(&text, "not an object id\n").unwrap();
    std::os::unix::fs::symlink(&text, f.git.join("refs/heads/main")).unwrap();
    assert!(repo.head().is_err(), "read only as an id, which it is not");

    // A loose object that is a FIFO.
    let mut f = Fixture::new();
    let id = f.id();
    let hex = id.hex();
    let d = f.git.join("objects").join(&hex[..2]);
    fs::create_dir_all(&d).unwrap();
    fifo(&d.join(&hex[2..]));
    assert!(f.odb().read(&id, 100).is_err());
}

/// #898: a FIFO opened directly (as when it replaced a file after the
/// type check) with no writer does not block the open.
#[cfg(unix)]
#[test]
fn open_of_a_fifo_with_no_writer_does_not_block() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("fifo");
    assert!(
        std::process::Command::new("/usr/bin/mkfifo")
            .arg(&p)
            .status()
            .unwrap()
            .success()
    );
    let t = std::time::Instant::now();
    let f = open_nonblocking(&p).expect("opens at once");
    assert!(t.elapsed().as_secs() < 5);
    assert!(!f.metadata().unwrap().is_file(), "and is then refused");
}

/// #898: a chain over many packs makes a bounded number of index opens.
#[test]
fn index_lookups_per_read_are_bounded() {
    let mut f = Fixture::new();
    let id = f.pack_obj(3, b"x", None);
    f.write_pack();
    let mut odb = f.odb();
    odb.idx_budget = 3;
    for _ in 0..3 {
        assert!(odb.read(&id, 100).is_ok());
    }
    let err = odb.read(&id, 100).unwrap_err();
    assert!(err.to_string().contains("too many"), "{err}");
}
