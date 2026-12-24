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
    next: u8,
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
        b[0] = self.next.wrapping_mul(37);
        b[1] = self.next;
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
