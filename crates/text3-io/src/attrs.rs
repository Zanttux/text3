//! What a file has besides its bytes, owner and mode: extended attributes
//! and the access control list (#1242, #1250). A save that
//! replaces a file through a temporary one reads them from the old file and
//! gives them to the new one, through open handles only, never by path.
//!
//! The Linux list is the attribute `system.posix_acl_access` (acl(5),
//! xattr(7)) and is copied as the bytes the kernel gives. macOS access
//! control lists are not attributes: `text3_macacl` reads and sets them.

use std::fs;
use std::io;

use rustix::fs::{XattrFlags, fgetxattr, fgetxattr_query, flistxattr, fremovexattr, fsetxattr};
use rustix::io::Errno;

use crate::encoding::TextEncoding;

const ACL: &[u8] = b"system.posix_acl_access";
const SELINUX: &[u8] = b"security.selinux";
const QUARANTINE: &[u8] = b"com.apple.quarantine";
const TEXT_ENCODING: &[u8] = b"com.apple.TextEncoding";
const CHARSET: &[u8] = b"user.charset";

/// The longest list of names that is read.
const MAX_NAMES: usize = 64 << 10;
/// The largest value that is copied.
const MAX_VALUE: usize = 1 << 20;
/// The most that is held for one file.
const MAX_TOTAL: usize = 4 << 20;

/// Which system's rules apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rules {
    Linux,
    Mac,
}

const HERE: Rules = if cfg!(target_os = "macos") {
    Rules::Mac
} else {
    Rules::Linux
};

/// The attributes of one open file. A file system without them has none, and
/// has nothing to remove.
trait Store {
    fn names(&self) -> io::Result<Vec<Vec<u8>>>;
    /// `None` when there is no such attribute; an error when it is larger
    /// than `limit`.
    fn get(&self, name: &[u8], limit: usize) -> io::Result<Option<Vec<u8>>>;
    fn set(&self, name: &[u8], value: &[u8]) -> io::Result<()>;
    /// Nothing to remove is not an error.
    fn remove(&self, name: &[u8]) -> io::Result<()>;
    /// The permission bits.
    fn mode(&self) -> io::Result<u32>;
}

/// What the new file must be given.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    /// Tests: giving these to the new file fails.
    #[cfg(test)]
    unkeepable: bool,
    rules: Option<Rules>,
    list: Option<Vec<u8>>,
    #[cfg(target_os = "macos")]
    mac_list: Option<text3_macacl::Acl>,
    values: Vec<(Vec<u8>, Vec<u8>)>,
    /// For an export, which gets no attributes: the mode the new file gets.
    mode: Option<fs::Permissions>,
}

impl Kept {
    pub(crate) fn of(old: &fs::File, document: Option<TextEncoding>) -> io::Result<Self> {
        let kept = Self::read(old, HERE, document)?;
        #[cfg(target_os = "macos")]
        let kept = Self {
            mac_list: text3_macacl::Acl::of(old)?,
            ..kept
        };
        Ok(kept)
    }

    #[cfg(test)]
    pub(crate) fn unkeepable() -> Self {
        Self {
            unkeepable: true,
            ..Self::default()
        }
    }

    /// No attributes, and `mode` for the new file. On Linux it also loses
    /// the list its folder gave it, as in a save (#1260).
    pub(crate) fn mode_only(mode: fs::Permissions) -> Self {
        Self {
            rules: Some(HERE),
            mode: Some(mode),
            ..Self::default()
        }
    }

    /// Also give the new file `list`.
    #[cfg(target_os = "macos")]
    pub(crate) fn with_list(self, list: Option<text3_macacl::Acl>) -> Self {
        Self {
            mac_list: list,
            ..self
        }
    }

    /// Whether there is an access control list, which makes the group of the
    /// file matter whatever the mode says.
    pub(crate) fn has_list(&self) -> bool {
        #[cfg(target_os = "macos")]
        if self.mac_list.is_some() {
            return true;
        }
        self.list.is_some()
    }

    pub(crate) fn give(&self, new: &fs::File, old: fs::Permissions) -> io::Result<fs::Permissions> {
        #[cfg(test)]
        if self.unkeepable {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let permissions = self.apply(new, old)?;
        // After the attributes, which the list could refuse, and before the
        // mode, so that what it denies holds from the moment the mode opens
        // the file to anyone.
        #[cfg(target_os = "macos")]
        if let Some(list) = &self.mac_list {
            set_list(list, new)?;
        }
        Ok(permissions)
    }

    /// An error when it cannot be told whether the old file has something a
    /// new one must have: then it is written where it is.
    fn read(old: &impl Store, rules: Rules, document: Option<TextEncoding>) -> io::Result<Self> {
        let list = match rules {
            Rules::Linux => old.get(ACL, MAX_VALUE)?,
            Rules::Mac => None,
        };
        let names = match (old.names(), rules) {
            (Ok(names), _) => names,
            // `user.` attributes are kept when possible.
            (Err(_), Rules::Linux) => Vec::new(),
            (Err(e), Rules::Mac) => return Err(e),
        };
        let mut values = Vec::new();
        let mut total = 0;
        for name in names {
            if !wanted(&name, rules) {
                continue;
            }
            let value = match old.get(&name, MAX_VALUE) {
                Ok(Some(value)) => value,
                Err(e) if must_keep(&name, rules) => return Err(e),
                Ok(None) | Err(_) => continue,
            };
            let claim = name == TEXT_ENCODING || name == CHARSET;
            if claim && !names_encoding(&value, document) {
                continue;
            }
            if total + value.len() > MAX_TOTAL && !must_keep(&name, rules) {
                continue;
            }
            total += value.len();
            values.push((name, value));
        }
        Ok(Self {
            #[cfg(test)]
            unkeepable: false,
            rules: Some(rules),
            list,
            #[cfg(target_os = "macos")]
            mac_list: None,
            values,
            mode: None,
        })
    }

    /// Give `new`, which only its owner can reach yet, the attributes. The
    /// list comes last: it opens the file to those it names and decides its
    /// mode, so the returned permissions, which the caller sets next, take
    /// their bits from it. `old` are those of the replaced file.
    fn apply(&self, new: &impl Store, old: fs::Permissions) -> io::Result<fs::Permissions> {
        let old = self.mode.clone().unwrap_or(old);
        let Some(rules) = self.rules else {
            return Ok(old);
        };
        // While the mode still lets the owner write.
        for (name, value) in &self.values {
            if let Err(e) = new.set(name, value)
                && must_keep(name, rules)
                // A sandbox marks a new file itself and can refuse to have
                // the mark changed: the file is guarded either way.
                && !(e.kind() == io::ErrorKind::PermissionDenied
                    && matches!(new.get(name, MAX_VALUE), Ok(Some(_))))
            {
                return Err(e);
            }
        }
        if rules == Rules::Mac {
            return Ok(old);
        }
        let Some(list) = &self.list else {
            // The folder's default list must not stay: `chmod` would set its
            // mask and let in those it names.
            if new.get(ACL, MAX_VALUE)?.is_some() {
                new.remove(ACL)?;
            }
            return Ok(old);
        };
        new.set(ACL, list)?;
        let special = std::os::unix::fs::PermissionsExt::mode(&old) & 0o7000;
        let bits = new.mode()? & 0o777;
        Ok(std::os::unix::fs::PermissionsExt::from_mode(bits | special))
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn set_list(list: &text3_macacl::Acl, new: &fs::File) -> io::Result<()> {
    #[cfg(test)]
    if FAIL_LIST_SET.get() {
        return Err(io::ErrorKind::Unsupported.into());
    }
    list.set(new)
}

// Tests: setting a macOS list fails on this thread.
#[cfg(all(test, target_os = "macos"))]
thread_local!(static FAIL_LIST_SET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Whether the attribute `name` goes to a file that replaces another.
///
/// Linux: `user.` ones and the SELinux label. Not `security.capability`,
/// which a write clears, nor the rest of `security.`, `trusted.` and
/// `system.`, which belong to the system (the list is handled apart).
///
/// macOS: all, tags, Finder information, resource fork and quarantine among
/// them, but not what the system keeps itself (provenance, privacy grants,
/// `rootless`, `com.apple.system.`), the compression of the old contents, a
/// code signature of them, or a name flagged as theirs or never to be
/// preserved (see [`flagged`]).
fn wanted(name: &[u8], rules: Rules) -> bool {
    match rules {
        Rules::Linux => name.starts_with(b"user.") || name == SELINUX,
        Rules::Mac => {
            ![
                &b"com.apple.provenance"[..],
                b"com.apple.macl",
                b"com.apple.decmpfs",
                b"com.apple.rootless",
            ]
            .contains(&name)
                && !name.starts_with(b"com.apple.system.")
                && !name.starts_with(b"com.apple.cs.")
                && !flagged(name)
        }
    }
}

/// Whether the flags at the end of a name, xattr_flags(3), say it is not for a
/// file with new contents: after the last `#`, `C` (tied to the contents) or
/// `N` (never preserved). A lowercase letter takes the flag away; others say
/// nothing of these two. The letters are what `xattr_name_with_flags` writes.
fn flagged(name: &[u8]) -> bool {
    let Some(at) = name.iter().rposition(|b| *b == b'#') else {
        return false;
    };
    let (mut content, mut never) = (false, false);
    for letter in &name[at + 1..] {
        match letter {
            b'C' | b'c' => content = *letter == b'C',
            b'N' | b'n' => never = *letter == b'N',
            _ => {}
        }
    }
    content || never
}

/// Whether the file at `path`, links followed, has an access control list.
/// One that cannot be asked about is taken to have one, which only makes a
/// new file more private.
#[cfg(target_os = "macos")]
pub(crate) fn has_list_at(path: &std::path::Path) -> bool {
    !matches!(text3_macacl::Acl::at(path), Ok(None))
}

/// Whether the file at `path`, links followed, has a POSIX access control
/// list. Asking needs no right to read the file. One that cannot be asked
/// about is taken to have one, which only makes a new file more private.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn has_list_at(path: &std::path::Path) -> bool {
    match rustix::fs::getxattr_query(path, ACL) {
        Ok(_) => true,
        Err(e) => !missing(e) && !unsupported(e),
    }
}

/// Without it the new file would be less guarded than the old one.
fn must_keep(name: &[u8], rules: Rules) -> bool {
    rules == Rules::Mac && name == QUARANTINE
}

/// Whether `claim`, the value of an attribute naming the encoding of the
/// contents (`UTF-8;134217984` on macOS, `UTF-8` in `user.charset`), names
/// the one that was saved. Never for an export, whose encoding is not known.
fn names_encoding(claim: &[u8], saved: Option<TextEncoding>) -> bool {
    let name = claim.split(|b| *b == b';').next().unwrap_or_default();
    let saved = match saved {
        None => return false,
        Some(TextEncoding::Utf8 | TextEncoding::Utf8Bom) => "UTF-8",
        Some(TextEncoding::Utf16LeBom | TextEncoding::Utf16BeBom) => "UTF-16",
        Some(TextEncoding::Utf16Le) => "UTF-16LE",
        Some(TextEncoding::Utf16Be) => "UTF-16BE",
        Some(TextEncoding::Legacy(encoding)) => encoding.name(),
    };
    name.eq_ignore_ascii_case(saved.as_bytes())
}

/// The file system has no such thing.
fn unsupported(e: Errno) -> bool {
    // Not a `match`: two of these are one number on Linux.
    e == Errno::NOTSUP || e == Errno::OPNOTSUPP || e == Errno::NOSYS
}

/// There is no such attribute.
fn missing(e: Errno) -> bool {
    #[cfg(target_os = "macos")]
    return e == Errno::NOATTR;
    #[cfg(not(target_os = "macos"))]
    return e == Errno::NODATA;
}

impl Store for fs::File {
    fn names(&self) -> io::Result<Vec<Vec<u8>>> {
        // One call for the usual short list.
        let mut buffer = vec![0; 1024];
        let len = match flistxattr(self, &mut buffer[..]) {
            Ok(len) => len,
            Err(Errno::RANGE) => {
                buffer.resize(MAX_NAMES, 0);
                flistxattr(self, &mut buffer[..])?
            }
            Err(e) if unsupported(e) => 0,
            Err(e) => return Err(e.into()),
        };
        Ok(buffer[..len]
            .split(|b| *b == 0)
            .filter(|name| !name.is_empty())
            .map(<[u8]>::to_vec)
            .collect())
    }

    fn get(&self, name: &[u8], limit: usize) -> io::Result<Option<Vec<u8>>> {
        let none = |e| {
            if missing(e) || unsupported(e) {
                Ok(None)
            } else {
                Err(io::Error::from(e))
            }
        };
        let len = match fgetxattr_query(self, name) {
            Ok(len) => len,
            Err(e) => return none(e),
        };
        if len > limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let mut value = vec![0; len];
        match fgetxattr(self, name, &mut value[..]) {
            Ok(len) => {
                value.truncate(len);
                Ok(Some(value))
            }
            Err(e) => none(e),
        }
    }

    fn set(&self, name: &[u8], value: &[u8]) -> io::Result<()> {
        Ok(fsetxattr(self, name, value, XattrFlags::empty())?)
    }

    fn remove(&self, name: &[u8]) -> io::Result<()> {
        match fremovexattr(self, name) {
            Err(e) if !missing(e) && !unsupported(e) => Err(e.into()),
            _ => Ok(()),
        }
    }

    fn mode(&self) -> io::Result<u32> {
        Ok(std::os::unix::fs::MetadataExt::mode(&self.metadata()?))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    /// A file system in memory, which can refuse, and remembers what was
    /// done to it in which order and with which mode.
    #[derive(Default)]
    struct Fake {
        values: RefCell<BTreeMap<Vec<u8>, Vec<u8>>>,
        /// Reading, setting or removing these fails.
        broken: Vec<&'static [u8]>,
        /// Setting or changing these is refused; they can be read.
        refused: Vec<&'static [u8]>,
        /// The file system has no attributes at all.
        unsupported: bool,
        no_names: bool,
        mode: u32,
        done: RefCell<Vec<(&'static str, Vec<u8>)>>,
    }

    fn fake(values: &[(&[u8], &[u8])]) -> Fake {
        let values = values.iter().map(|(n, v)| (n.to_vec(), v.to_vec()));
        Fake {
            values: RefCell::new(values.collect()),
            mode: 0o600,
            ..Fake::default()
        }
    }

    impl Fake {
        fn check(&self, name: &[u8]) -> io::Result<()> {
            if self.broken.contains(&name) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            Ok(())
        }
        fn has(&self, name: &[u8]) -> bool {
            self.values.borrow().contains_key(name)
        }
    }

    impl Store for Fake {
        fn names(&self) -> io::Result<Vec<Vec<u8>>> {
            if self.no_names {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            if self.unsupported {
                return Ok(Vec::new());
            }
            Ok(self.values.borrow().keys().cloned().collect())
        }
        fn get(&self, name: &[u8], limit: usize) -> io::Result<Option<Vec<u8>>> {
            self.check(name)?;
            match self.values.borrow().get(name) {
                Some(v) if v.len() > limit => Err(io::ErrorKind::FileTooLarge.into()),
                v => Ok(v.cloned().filter(|_| !self.unsupported)),
            }
        }
        fn set(&self, name: &[u8], value: &[u8]) -> io::Result<()> {
            self.check(name)?;
            if self.refused.contains(&name) {
                return Err(io::ErrorKind::PermissionDenied.into());
            }
            if self.unsupported {
                return Err(io::ErrorKind::Unsupported.into());
            }
            self.done.borrow_mut().push(("set", name.to_vec()));
            self.values
                .borrow_mut()
                .insert(name.to_vec(), value.to_vec());
            Ok(())
        }
        fn remove(&self, name: &[u8]) -> io::Result<()> {
            self.check(name)?;
            self.done.borrow_mut().push(("remove", name.to_vec()));
            self.values.borrow_mut().remove(name);
            Ok(())
        }
        fn mode(&self) -> io::Result<u32> {
            Ok(0o100_000 | self.mode)
        }
    }

    fn perms(mode: u32) -> fs::Permissions {
        fs::Permissions::from_mode(mode)
    }

    fn copy(old: &Fake, new: &Fake, rules: Rules) -> io::Result<u32> {
        let kept = Kept::read(old, rules, Some(TextEncoding::Utf8))?;
        Ok(kept.apply(new, perms(0o100_640))?.mode() & 0o7777)
    }

    #[test]
    fn linux_keeps_the_list_user_attributes_and_the_label() {
        let old = fake(&[
            (ACL, b"list"),
            (b"user.note", b"hi"),
            (b"user.empty", b""),
            ("user.ääni väli".as_bytes(), b"odd"),
            (b"user.big", &[7; 64 << 10]),
            (SELINUX, b"label"),
        ]);
        let new = fake(&[]);
        copy(&old, &new, Rules::Linux).unwrap();
        assert_eq!(*new.values.borrow(), *old.values.borrow());
    }

    #[test]
    fn linux_leaves_capabilities_and_other_system_names() {
        let old = fake(&[
            (b"security.capability", b"cap"),
            (b"security.ima", b"x"),
            (b"trusted.x", b"x"),
            (b"system.nfs4_acl", b"x"),
        ]);
        let new = fake(&[]);
        copy(&old, &new, Rules::Linux).unwrap();
        assert!(new.values.borrow().is_empty());
    }

    /// The list is set last, when everything else that needs the right to
    /// write is done, and the mode is then the list's.
    #[test]
    fn the_list_is_set_last_and_decides_the_mode() {
        let old = fake(&[(ACL, b"list"), (b"user.z", b"1"), (SELINUX, b"s")]);
        let mut new = fake(&[]);
        new.mode = 0o640;
        let kept = Kept::read(&old, Rules::Linux, None).unwrap();
        // The old mode is stale on purpose: the list was read later.
        let mode = kept.apply(&new, perms(0o106_660)).unwrap().mode() & 0o7777;
        assert_eq!(new.done.borrow().last().unwrap().1, ACL);
        assert_eq!(mode, 0o6640, "bits from the new file, special ones kept");
        assert!(kept.has_list());
    }

    /// A folder's default list is given to the temporary file; a file that
    /// had none must not get one, or `chmod` would open it to its names.
    #[test]
    fn an_inherited_list_is_removed() {
        let new = fake(&[(ACL, b"from the folder")]);
        assert_eq!(copy(&fake(&[]), &new, Rules::Linux).unwrap(), 0o640);
        assert!(!new.has(ACL));
    }

    #[test]
    fn a_list_that_cannot_be_kept_is_an_error() {
        let old = fake(&[(ACL, b"list")]);
        let mut new = fake(&[]);
        new.broken = vec![ACL];
        assert!(copy(&old, &new, Rules::Linux).is_err(), "not set");
        // An inherited one that cannot be removed.
        let mut new = fake(&[(ACL, b"inherited")]);
        new.broken = vec![ACL];
        assert!(copy(&fake(&[]), &new, Rules::Linux).is_err(), "not removed");
        // One that cannot be read.
        let mut old = fake(&[(ACL, b"list")]);
        old.broken = vec![ACL];
        assert!(Kept::read(&old, Rules::Linux, None).is_err(), "not read");
        // One too large to hold.
        let old = fake(&[(ACL, &vec![0; MAX_VALUE + 1])]);
        assert!(Kept::read(&old, Rules::Linux, None).is_err(), "too large");
    }

    #[test]
    fn a_user_attribute_that_fails_does_not_fail_the_save() {
        let old = fake(&[(b"user.a", b"1"), (b"user.b", b"2"), (SELINUX, b"s")]);
        let mut new = fake(&[]);
        new.broken = vec![b"user.a", SELINUX];
        copy(&old, &new, Rules::Linux).unwrap();
        assert!(new.has(b"user.b") && !new.has(b"user.a"));
        let mut old = fake(&[(b"user.a", b"1")]);
        old.no_names = true;
        copy(&old, &fake(&[]), Rules::Linux).unwrap();
    }

    /// #1260, on every system: a file that gets only a mode loses the list
    /// its folder gave it, and a list that stays is an error.
    #[test]
    fn a_mode_alone_leaves_no_list() {
        let mode = || <fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o640);
        let only = Kept::mode_only(mode());
        assert!(only.rules == Some(HERE), "rules");
        let only = Kept {
            rules: Some(Rules::Linux),
            ..only
        };
        let own = <fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o600);
        let new = fake(&[(ACL, b"folder's")]);
        assert_eq!(only.apply(&new, own.clone()).unwrap(), mode());
        assert!(!new.has(ACL));
        let mut stays = fake(&[(ACL, b"folder's")]);
        stays.broken = vec![ACL];
        assert!(only.apply(&stays, own).is_err());
    }

    #[test]
    fn no_support_is_no_attributes() {
        for rules in [Rules::Linux, Rules::Mac] {
            let mut old = fake(&[]);
            old.unsupported = true;
            let mut new = fake(&[]);
            new.unsupported = true;
            assert_eq!(copy(&old, &new, rules).unwrap(), 0o640);
            assert!(new.values.borrow().is_empty());
        }
    }

    #[test]
    fn what_is_too_large_or_too_much_is_left_out() {
        let half = vec![0; MAX_VALUE];
        let names: Vec<String> = (0..6).map(|i| format!("user.{i}")).collect();
        let mut values: Vec<(&[u8], &[u8])> = names
            .iter()
            .map(|n| (n.as_bytes(), half.as_slice()))
            .collect();
        let large = vec![0; MAX_VALUE + 1];
        values.push((b"user.large", &large));
        let new = fake(&[]);
        copy(&fake(&values), &new, Rules::Linux).unwrap();
        assert!(!new.has(b"user.large"));
        let total: usize = new.values.borrow().values().map(Vec::len).sum();
        assert_eq!(total, MAX_TOTAL);
    }

    #[test]
    fn mac_keeps_tags_quarantine_and_unknown_attributes() {
        let old = fake(&[
            (b"com.apple.metadata:_kMDItemUserTags", b"tags"),
            (b"com.apple.metadata:kMDItemWhereFroms", b"from"),
            (b"com.apple.FinderInfo", &[1; 32]),
            (b"com.apple.ResourceFork", &[2; 100_000]),
            (QUARANTINE, b"0083;0;Safari;"),
            (b"org.example.note", b"n"),
        ]);
        let new = fake(&[]);
        assert_eq!(copy(&old, &new, Rules::Mac).unwrap(), 0o640);
        assert_eq!(*new.values.borrow(), *old.values.borrow());
    }

    #[test]
    fn mac_leaves_what_the_system_owns_or_what_would_be_false() {
        let old = fake(&[
            (b"com.apple.provenance", b"p"),
            (b"com.apple.macl", b"m"),
            (b"com.apple.decmpfs", b"d"),
            (b"com.apple.rootless", b"r"),
            (b"com.apple.system.Security", b"s"),
            (b"com.apple.cs.CodeSignature", b"c"),
        ]);
        let new = fake(&[]);
        copy(&old, &new, Rules::Mac).unwrap();
        assert!(new.values.borrow().is_empty(), "{:?}", new.values);
    }

    #[test]
    fn quarantine_that_cannot_be_kept_is_an_error() {
        let old = fake(&[(QUARANTINE, b"q")]);
        let mut new = fake(&[]);
        new.broken = vec![QUARANTINE];
        assert!(copy(&old, &new, Rules::Mac).is_err());
        let mut broken = fake(&[(QUARANTINE, b"q")]);
        broken.broken = vec![QUARANTINE];
        assert!(Kept::read(&broken, Rules::Mac, None).is_err());
        // Without the names nobody knows whether it is quarantined.
        let mut unlisted = fake(&[(QUARANTINE, b"q")]);
        unlisted.no_names = true;
        assert!(Kept::read(&unlisted, Rules::Mac, None).is_err());
        // Anything else is only lost.
        let mut new = fake(&[]);
        new.broken = vec![b"org.example"];
        copy(&fake(&[(b"org.example", b"1")]), &new, Rules::Mac).unwrap();
    }

    /// The Mac App Store's sandbox marks a new file itself and may not let
    /// the mark be changed: a marked file is guarded, whatever the mark says.
    #[test]
    fn a_refused_quarantine_is_fine_on_a_file_that_has_one() {
        let old = fake(&[(QUARANTINE, b"old")]);
        let mut new = fake(&[(QUARANTINE, b"the system's")]);
        new.refused = vec![QUARANTINE];
        copy(&old, &new, Rules::Mac).unwrap();
        let mut unmarked = fake(&[]);
        unmarked.refused = vec![QUARANTINE];
        assert!(copy(&old, &unmarked, Rules::Mac).is_err());
    }

    /// The flags of xattr_flags(3) after the last `#`: `C` is tied to the
    /// contents, `N` is never preserved, lowercase takes a flag away.
    #[test]
    fn mac_leaves_what_its_name_says_not_to_keep() {
        let left = [
            "a#C", "a#N", "a#CS", "a#SC", "a#PCS", "a#pN", "a#cC", "a#b#N",
        ];
        let kept = [
            "a#S", "a#P", "a#B", "a#PS", "a#Cc", "a#", "a#1", "issue#12", "a#C#S", "C", "N#x",
        ];
        for name in left {
            assert!(!wanted(name.as_bytes(), Rules::Mac), "{name}");
            assert!(wanted(format!("user.{name}").as_bytes(), Rules::Linux));
        }
        for name in kept {
            assert!(wanted(name.as_bytes(), Rules::Mac), "{name}");
        }
    }

    #[test]
    fn only_a_missing_list_fails_a_test_in_ci() {
        assert!(!saved::may_skip("system.posix_acl_access", true));
        assert!(!saved::may_skip("system.posix_acl_default", true));
        assert!(saved::may_skip("system.posix_acl_access", false));
        assert!(saved::may_skip("user.note", true));
        assert!(saved::may_skip("security.capability", true));
    }

    /// The claimed encoding is kept only when it is the one that was saved.
    #[test]
    fn a_claimed_encoding_is_kept_only_when_true() {
        use TextEncoding::{Legacy, Utf8, Utf8Bom, Utf16Be, Utf16LeBom};
        let western = Legacy(encoding_rs::WINDOWS_1252);
        let cases: &[(&[u8], Option<TextEncoding>, bool)] = &[
            (b"UTF-8;134217984", Some(Utf8), true),
            (b"utf-8", Some(Utf8Bom), true),
            (b"UTF-16;256", Some(Utf16LeBom), true),
            (b"UTF-16BE;268435712", Some(Utf16Be), true),
            (b"WINDOWS-1252;1280", Some(western), true),
            (b"MACINTOSH;0", Some(Utf8), false),
            (b"UTF-8;134217984", Some(western), false),
            (b"UTF-8;134217984", None, false),
            (b"\xff", Some(Utf8), false),
        ];
        for (value, saved, kept) in cases {
            for (rules, name) in [(Rules::Mac, TEXT_ENCODING), (Rules::Linux, CHARSET)] {
                let new = fake(&[]);
                let read = Kept::read(&fake(&[(name, value)]), rules, *saved).unwrap();
                read.apply(&new, perms(0o644)).unwrap();
                assert_eq!(new.has(name), *kept, "{value:?} {saved:?}");
            }
        }
    }
}

/// The same on real files, through [`crate::save`]. Each test says so and
/// passes where the file system or the user cannot set what it needs.
#[cfg(test)]
pub(crate) mod saved {
    use std::io::Write;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::Path;

    use super::*;
    use crate::{SaveMode, export, save};

    /// Whether a test may be skipped because `name` cannot be set. Not in CI
    /// for a list: nobody would notice that its tests never run.
    pub(super) fn may_skip(name: &str, ci: bool) -> bool {
        !(ci && name.starts_with("system.posix_acl"))
    }

    /// Set the attribute, or say that the test is skipped. Written past the
    /// test harness, which hides what a passing test prints.
    pub(crate) fn set(path: &Path, name: &str, value: &[u8]) -> bool {
        let file = fs::File::open(path).unwrap();
        match Store::set(&file, name.as_bytes(), value) {
            Ok(()) => {
                // Through the same handle: the list may forbid another read.
                let now = Store::get(&file, name.as_bytes(), MAX_VALUE).unwrap();
                assert_eq!(now.as_deref(), Some(value), "{name}");
                true
            }
            Err(e) => {
                let ci = std::env::var_os("CI").is_some();
                assert!(may_skip(name, ci), "{name} cannot be set in CI: {e}");
                let test = std::thread::current();
                let test = test.name().unwrap_or("a test");
                let mut out = std::io::stderr();
                writeln!(out, "SKIPPED {test}: {name} cannot be set here: {e}").unwrap();
                false
            }
        }
    }

    pub(crate) fn get(path: &Path, name: &str) -> Option<Vec<u8>> {
        let file = fs::File::open(path).unwrap();
        Store::get(&file, name.as_bytes(), MAX_VALUE).unwrap()
    }

    fn overwrite(path: &Path, text: &str, encoding: TextEncoding) {
        let ino = fs::metadata(path).unwrap().ino();
        save(path, text, encoding, SaveMode::Overwrite).unwrap();
        assert_ne!(fs::metadata(path).unwrap().ino(), ino, "replaced");
    }

    /// #1260: a folder's default list, which a new file gets, does not
    /// stay on a file that replaces one without a list.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_replaced_file_gets_no_list_from_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        if !set(dir.path(), "system.posix_acl_default", &one_reader()) {
            return;
        }
        export(&path, b"exported", None).unwrap();
        assert_eq!(get(&path, "system.posix_acl_access"), None, "export");
        crate::write_atomic(&path, b"recipe", None).unwrap();
        assert_eq!(get(&path, "system.posix_acl_access"), None, "recipe");
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o640);
    }

    #[test]
    fn a_save_keeps_attributes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        let big = vec![
            7;
            if cfg!(target_os = "macos") {
                200_000
            } else {
                2000
            }
        ];
        let all: [(&str, &[u8]); 4] = [
            ("user.note", b"hi"),
            ("user.empty", b""),
            ("user.\u{e4}\u{e4}ni v\u{e4}li", b"odd"),
            ("user.big", &big),
        ];
        if !all.iter().all(|(n, v)| set(&path, n, v)) {
            return;
        }
        let check = || {
            for (name, value) in all {
                assert_eq!(get(&path, name).as_deref(), Some(value), "{name}");
            }
        };
        overwrite(&path, "new", TextEncoding::Utf8);
        check();
    }

    /// An export is a new file in the old one's place, with its mode only.
    #[test]
    fn an_export_copies_no_attributes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        if !set(&path, "user.note", b"hi") {
            return;
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        export(&path, b"exported", None).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"exported");
        assert_eq!(get(&path, "user.note"), None);
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o640);
    }

    /// A read-only mode for the owner does not lose them either.
    #[test]
    fn attributes_are_set_before_the_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        if !set(&path, "user.note", b"hi") {
            return;
        }
        fs::set_permissions(&path, fs::Permissions::from_mode(0o460)).unwrap();
        overwrite(&path, "new", TextEncoding::Utf8);
        assert_eq!(get(&path, "user.note").as_deref(), Some(&b"hi"[..]));
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o460);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_keeps_tags_and_quarantine_but_not_a_false_encoding() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        let mut finder = [0; 32];
        finder[9] = 2;
        let all: [(&str, &[u8]); 4] = [
            ("com.apple.metadata:_kMDItemUserTags", b"bplist00"),
            ("com.apple.quarantine", b"0083;00000000;Safari;"),
            ("com.apple.FinderInfo", &finder),
            ("com.apple.ResourceFork", &[3; 3 << 10]),
        ];
        if !all.iter().all(|(n, v)| set(&path, n, v)) {
            return;
        }
        assert!(set(&path, "com.apple.TextEncoding", b"UTF-8;134217984"));
        overwrite(&path, "new", TextEncoding::Utf8);
        for (name, value) in all {
            assert_eq!(get(&path, name).as_deref(), Some(value), "{name}");
        }
        assert!(get(&path, "com.apple.TextEncoding").is_some());
        overwrite(&path, "new", TextEncoding::Utf16LeBom);
        assert_eq!(get(&path, "com.apple.TextEncoding"), None);
    }

    /// When the new file cannot be given what it must have, nothing is
    /// replaced: the file is written where it is, and keeps all it had.
    #[test]
    fn what_cannot_be_given_leads_to_a_save_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        let noted = set(&path, "user.note", b"hi");
        let meta = fs::metadata(&path).unwrap();
        let keep = |_: &fs::File| Ok(Kept::unkeepable());
        crate::file::write_over(&path, b"old", b"new", &meta, None, None, keep).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::metadata(&path).unwrap().ino(), meta.ino());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1, "nothing left");
        if noted {
            assert_eq!(get(&path, "user.note").as_deref(), Some(&b"hi"[..]));
        }
    }

    /// `posix_acl_xattr` of the Linux user API: version 2, then entries of
    /// tag, permissions and id, little-endian.
    #[cfg(target_os = "linux")]
    pub(crate) fn acl(entries: &[(u16, u16, u32)]) -> Vec<u8> {
        let mut out = 2u32.to_le_bytes().to_vec();
        for (tag, perm, id) in entries {
            out.extend(tag.to_le_bytes());
            out.extend(perm.to_le_bytes());
            out.extend(id.to_le_bytes());
        }
        out
    }

    #[cfg(target_os = "linux")]
    pub(crate) const NONE: u32 = u32::MAX;

    /// Owner rw, user 12345 r, owning group nothing, mask r, others nothing:
    /// mode 0640, though the group may do nothing.
    #[cfg(target_os = "linux")]
    pub(crate) fn one_reader() -> Vec<u8> {
        acl(&[
            (1, 6, NONE),
            (2, 4, 12345),
            (4, 0, NONE),
            (0x10, 4, NONE),
            (0x20, 0, NONE),
        ])
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_keeps_the_access_control_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        if !set(&path, "system.posix_acl_access", &one_reader()) {
            return;
        }
        overwrite(&path, "new", TextEncoding::Utf8);
        assert_eq!(get(&path, "system.posix_acl_access"), Some(one_reader()));
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o640);
    }

    /// The writes that carry over the mode only: with a list, its group bits
    /// are the mask, and the list may deny somebody what the mode allows.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_leaves_a_file_whose_list_is_not_kept_to_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        let mode = || fs::metadata(&path).unwrap().mode() & 0o7777;
        let listed = |list: &[u8]| {
            let _ = fs::remove_file(&path);
            fs::write(&path, "old").unwrap();
            set(&path, "system.posix_acl_access", list)
        };
        if !listed(&one_reader()) {
            return;
        }
        export(&path, b"exported", None).unwrap();
        assert_eq!(mode(), 0o600);
        assert_eq!(get(&path, "system.posix_acl_access"), None);

        // User 12345 may not read what everybody else may: without the list
        // nobody else may.
        let denied = acl(&[
            (1, 6, NONE),
            (2, 0, 12345),
            (4, 4, NONE),
            (0x10, 4, NONE),
            (0x20, 4, NONE),
        ]);
        assert!(listed(&denied));
        export(&path, b"exported", None).unwrap();
        assert_eq!(mode(), 0o600);

        // Also when the file may be written but not read.
        let write_only = acl(&[
            (1, 2, NONE),
            (2, 4, 12345),
            (4, 0, NONE),
            (0x10, 4, NONE),
            (0x20, 0, NONE),
        ]);
        assert!(listed(&write_only));
        export(&path, b"exported", None).unwrap();
        assert_eq!(mode(), 0o200);
    }

    /// The folder's default list would let user 12345 read and write a
    /// temporary file; a file without a list must not come out with it.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_gives_no_list_the_file_did_not_have() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o660)).unwrap();
        let default = acl(&[
            (1, 7, NONE),
            (2, 7, 12345),
            (4, 7, NONE),
            (0x10, 7, NONE),
            (0x20, 0, NONE),
        ]);
        if !set(dir.path(), "system.posix_acl_default", &default) {
            return;
        }
        overwrite(&path, "new", TextEncoding::Utf8);
        assert_eq!(get(&path, "system.posix_acl_access"), None);
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o7777, 0o660);
    }

    /// Only root can set one, so this mostly says it is skipped.
    #[cfg(target_os = "linux")]
    #[test]
    fn linux_does_not_copy_a_capability() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        fs::write(&path, "old").unwrap();
        // vfs_cap_data revision 2 with no capability bits.
        let mut cap = 0x0200_0000u32.to_le_bytes().to_vec();
        cap.resize(20, 0);
        if !set(&path, "security.capability", &cap) {
            return;
        }
        overwrite(&path, "new", TextEncoding::Utf8);
        assert_eq!(get(&path, "security.capability"), None);
    }
}

/// macOS access control lists (#1250), set and read with `chmod` and `ls` so
/// that the tests share no code with what they test. The group `everyone`
/// exists on every Mac.
#[cfg(test)]
#[cfg(target_os = "macos")]
mod mac_lists {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::*;
    use crate::{SaveMode, export, save, save_replacing, write_new};

    const INHERITABLE: &str = "everyone allow read,write,file_inherit,directory_inherit";

    /// A folder whose lists are removed again before it is, so that a deny
    /// entry leaves nothing behind.
    struct Dir(tempfile::TempDir);

    impl Dir {
        fn new() -> Self {
            Self(tempfile::tempdir().unwrap())
        }

        fn path(&self) -> &Path {
            self.0.path()
        }

        /// A file with the mode `mode` and the entries.
        fn file(&self, name: &str, mode: u32, entries: &[&str]) -> PathBuf {
            let path = self.path().join(name);
            fs::write(&path, "old").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
            for entry in entries {
                chmod(&["+a", entry], &path);
            }
            path
        }

        fn names(&self) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(self.path())
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = Command::new("/bin/chmod")
                .args(["-R", "-N"])
                .arg(self.0.path())
                .status();
        }
    }

    fn chmod(args: &[&str], path: &Path) {
        let status = Command::new("/bin/chmod").args(args).arg(path).status();
        assert!(status.unwrap().success(), "{args:?}");
    }

    /// The entries `ls -le` shows, without their numbers.
    fn list(path: &Path) -> Vec<String> {
        let out = Command::new("/bin/ls")
            .arg("-led")
            .arg(path)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .skip(1)
            .map(|line| line.split_once(": ").unwrap().1.to_owned())
            .collect()
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().mode() & 0o7777
    }

    fn ino(path: &Path) -> u64 {
        fs::metadata(path).unwrap().ino()
    }

    /// An atomic save that keeps the list, mode and nothing else behind.
    fn saves_keeping(dir: &Dir, path: &Path) {
        let (list_before, mode_before, ino_before) = (list(path), mode(path), ino(path));
        let names = dir.names();
        save(path, "new", TextEncoding::Utf8, SaveMode::Overwrite).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"new");
        assert_eq!(list(path), list_before);
        assert_eq!(mode(path), mode_before);
        assert_ne!(ino(path), ino_before, "replaced");
        assert_eq!(dir.names(), names, "nothing left");
    }

    #[test]
    fn an_allow_entry_survives_a_save() {
        let dir = Dir::new();
        let path = dir.file("f", 0o600, &["everyone allow read"]);
        assert_eq!(list(&path), ["group:everyone allow read"]);
        saves_keeping(&dir, &path);
    }

    #[test]
    fn a_deny_entry_survives_a_save() {
        let dir = Dir::new();
        let path = dir.file("f", 0o644, &["everyone deny write,append"]);
        saves_keeping(&dir, &path);
    }

    /// The list a folder handed on, once and still marked as inherited.
    #[test]
    fn an_inherited_list_survives_a_save() {
        let dir = Dir::new();
        chmod(&["+a", INHERITABLE], dir.path());
        let path = dir.file("f", 0o600, &[]);
        assert!(list(&path)[0].contains("inherited"), "{:?}", list(&path));
        saves_keeping(&dir, &path);
    }

    #[test]
    fn no_list_stays_no_list() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &[]);
        saves_keeping(&dir, &path);
        assert!(list(&path).is_empty());
    }

    /// A file narrower than what its folder hands on does not become as open.
    #[test]
    fn a_file_without_a_list_gets_none_from_its_folder() {
        let dir = Dir::new();
        chmod(&["+a", INHERITABLE], dir.path());
        let path = dir.file("f", 0o600, &[]);
        chmod(&["-N"], &path);
        saves_keeping(&dir, &path);
        assert!(list(&path).is_empty());
    }

    /// Seen from inside the save, before and after the text is written.
    #[test]
    fn the_temporary_file_never_has_the_folders_list() {
        let dir = Dir::new();
        chmod(&["+a", INHERITABLE], dir.path());
        let path = dir.file("f", 0o600, &[]);
        chmod(&["-N"], &path);
        let meta = fs::metadata(&path).unwrap();
        let mut seen = false;
        let keep = |new: &fs::File| {
            let name = dir.names().into_iter().find(|n| n.ends_with(".tmp"));
            let tmp = dir.path().join(name.unwrap());
            assert!(list(&tmp).is_empty(), "{:?}", list(&tmp));
            assert_eq!(new.metadata().unwrap().mode() & 0o7777, 0o600);
            seen = true;
            Kept::of(new, None)
        };
        crate::file::write_over(&path, b"old", b"new", &meta, None, None, keep).unwrap();
        assert!(seen && list(&path).is_empty());
    }

    /// Lists that take from the owner what setting attributes, the mode or
    /// the list itself could need.
    #[test]
    fn a_list_that_denies_writing_attributes_or_security_is_kept() {
        for rights in ["writeattr", "writeextattr", "writesecurity", "chown"] {
            let dir = Dir::new();
            let path = dir.file("f", 0o640, &[&format!("everyone deny {rights}")]);
            saves_keeping(&dir, &path);
        }
    }

    /// Such a list also denies `stat` by path, so the save is refused before
    /// anything is written, as it was before lists were kept.
    #[test]
    fn a_list_that_denies_reading_it_leaves_the_file_as_it_was() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone deny readsecurity"]);
        assert!(save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite).is_err());
        chmod(&["-N"], &path);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(dir.names(), ["f"]);
    }

    /// Such a file cannot be replaced, and neither can a temporary file that
    /// was given its list be removed.
    #[test]
    fn a_list_that_denies_deleting_leaves_no_temporary_file() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone deny delete"]);
        let (before, entries) = (ino(&path), list(&path));
        assert!(save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(dir.names(), ["f"], "nothing left");
        let backups = tempfile::tempdir().unwrap();
        save_replacing(
            &path,
            "new",
            TextEncoding::Utf8,
            SaveMode::Overwrite,
            Some(backups.path()),
        )
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!((ino(&path), list(&path)), (before, entries), "in place");
        assert_eq!(dir.names(), ["f"]);
    }

    #[test]
    fn a_save_in_place_keeps_the_list_when_it_cannot_be_given() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone allow read"]);
        let (before, entries) = (ino(&path), list(&path));
        let meta = fs::metadata(&path).unwrap();
        let keep = |_: &fs::File| Ok(Kept::unkeepable());
        crate::file::write_over(&path, b"old", b"new", &meta, None, None, keep).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!((ino(&path), list(&path)), (before, entries));
        assert_eq!(dir.names(), ["f"]);
    }

    /// Backups and other private files get nothing from their folder either.
    #[test]
    fn a_private_file_gets_no_list_from_its_folder() {
        let dir = Dir::new();
        chmod(&["+a", INHERITABLE], dir.path());
        let private = fs::Permissions::from_mode(0o600);
        let name = dir.path().join("private");
        write_new(dir.path(), b"x", Some(private), [name.clone()]).unwrap();
        assert!(list(&name).is_empty(), "{:?}", list(&name));
        // A new file is an ordinary one.
        let new = dir.path().join("new");
        export(&new, b"x", None).unwrap();
        assert!(!list(&new).is_empty());
    }

    /// An export takes no list; over a listed file only the owner keeps rights.
    #[test]
    fn an_export_over_a_listed_file_leaves_it_to_its_owner() {
        let dir = Dir::new();
        let path = dir.file("f", 0o644, &["everyone deny read"]);
        // The export compares nothing, so the file need not be readable.
        export(&path, b"exported", None).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"exported");
        assert_eq!((mode(&path), list(&path)), (0o600, Vec::new()));
    }

    /// What a team folder hands on to its files.
    const TEAM: &str = "everyone allow read,write,delete,file_inherit";

    fn team() -> Dir {
        let dir = Dir::new();
        chmod(&["+a", TEAM], dir.path());
        dir
    }

    /// As a recipe save and a settings import write.
    fn replace(path: &Path) {
        let mode = fs::metadata(path).unwrap().permissions();
        let mode = crate::replacement_permissions(path, mode);
        crate::write_atomic(path, b"exported", Some(mode)).unwrap();
    }

    fn export_over(path: &Path) {
        export(path, b"exported", None).unwrap();
    }

    /// Colleagues keep their rights when the folder gives the new file just
    /// what the old one had.
    #[test]
    fn an_export_keeps_the_list_the_folder_hands_on() {
        for write in [export_over, replace] {
            let dir = team();
            let path = dir.file("f", 0o660, &[]);
            let entries = list(&path);
            assert_eq!(entries.len(), 1, "{entries:?}");
            write(&path);
            assert_eq!(fs::read(&path).unwrap(), b"exported");
            assert_eq!((mode(&path), list(&path)), (0o660, entries));
            assert_eq!(dir.names(), ["f"], "nothing left");
        }
    }

    #[test]
    fn an_export_over_another_list_leaves_the_file_to_its_owner() {
        let other: [&[&[&str]]; 3] = [
            // Another list altogether.
            &[&["-N"], &["+a", "everyone allow read"]],
            // The same entry, but not an inherited one.
            &[&["-N"], &["+a", "everyone allow read,write,delete"]],
            // One of the owner's on top of the inherited one.
            &[&["+a", "everyone deny execute"]],
        ];
        for changes in other {
            for write in [export_over, replace] {
                let dir = team();
                let path = dir.file("f", 0o660, &[]);
                for change in changes {
                    chmod(change, &path);
                }
                write(&path);
                assert_eq!(fs::read(&path).unwrap(), b"exported");
                assert_eq!((mode(&path), list(&path)), (0o600, Vec::new()));
            }
        }
    }

    /// A list that denies reading it hides the mode too.
    #[test]
    fn a_file_that_cannot_be_asked_about_is_taken_to_be_private() {
        let dir = Dir::new();
        let path = dir.file("f", 0o600, &["everyone deny readsecurity"]);
        assert!(fs::metadata(&path).is_err());
        export_over(&path);
        assert_eq!(fs::read(&path).unwrap(), b"exported");
        assert_eq!(mode(&path), 0o600);
    }

    #[test]
    fn a_list_that_cannot_be_set_leads_to_a_save_in_place() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone allow read"]);
        let (before, entries) = (ino(&path), list(&path));
        FAIL_LIST_SET.set(true);
        let saved = save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite);
        FAIL_LIST_SET.set(false);
        saved.unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!((ino(&path), list(&path)), (before, entries));
        assert_eq!(dir.names(), ["f"]);
    }

    fn without_private_files<T>(run: impl FnOnce() -> T) -> T {
        crate::file::FAIL_PRIVATE_CREATE.set(true);
        let result = run();
        crate::file::FAIL_PRIVATE_CREATE.set(false);
        result
    }

    /// Where no file can be made without the folder's list: an ordinary one
    /// that got nothing will do, one that got the list is not written.
    #[test]
    fn a_folder_whose_list_cannot_be_kept_out_leads_to_a_save_in_place() {
        // A list that passes nothing on to files.
        let dir = Dir::new();
        chmod(&["+a", "everyone deny delete"], dir.path());
        let path = dir.file("f", 0o640, &[]);
        let before = ino(&path);
        without_private_files(|| save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite))
            .unwrap();
        assert_ne!(ino(&path), before, "replaced");
        assert_eq!(dir.names(), ["f"]);

        let dir = team();
        let path = dir.file("f", 0o640, &[]);
        chmod(&["-N"], &path);
        let before = ino(&path);
        // Without backups there is no way in: the system's own error.
        let refused =
            without_private_files(|| save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite));
        let Err(crate::SaveError::Io { source, .. }) = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(source.kind(), io::ErrorKind::Unsupported);
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(dir.names(), ["f"]);
        let backups = tempfile::tempdir().unwrap();
        without_private_files(|| {
            save_replacing(
                &path,
                "new",
                TextEncoding::Utf8,
                SaveMode::Overwrite,
                Some(backups.path()),
            )
        })
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!((ino(&path), list(&path)), (before, Vec::new()), "in place");
        without_private_files(|| export(&path, b"exported", Some(backups.path()))).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"exported");
        assert_eq!((ino(&path), list(&path)), (before, Vec::new()), "in place");
        assert_eq!(dir.names(), ["f"]);
    }

    /// A save and an export over the file `f` of `dir`, with backups
    /// elsewhere, both in place.
    fn written_in_place(dir: &Dir, path: &Path) {
        let (before, entries, mode_before) = (ino(path), list(path), mode(path));
        let backups = tempfile::tempdir().unwrap();
        let backups = Some(backups.path());
        save_replacing(
            path,
            "new",
            TextEncoding::Utf8,
            SaveMode::Overwrite,
            backups,
        )
        .unwrap();
        assert_eq!(fs::read(path).unwrap(), b"new");
        export(path, b"exported", backups).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"exported");
        assert_eq!(
            (ino(path), list(path), mode(path)),
            (before, entries, mode_before)
        );
        assert_eq!(dir.names(), ["f"], "nothing left");
    }

    #[test]
    fn a_folder_that_denies_adding_files_has_them_written_in_place() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone allow read"]);
        chmod(&["+a", "everyone deny add_file"], dir.path());
        written_in_place(&dir, &path);
    }

    #[test]
    fn a_folder_that_denies_deleting_has_files_written_in_place() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone allow read"]);
        chmod(&["+a", "everyone deny delete_child"], dir.path());
        written_in_place(&dir, &path);
        // Also where the list could not be given to a new file.
        FAIL_LIST_SET.set(true);
        written_in_place(&dir, &path);
        FAIL_LIST_SET.set(false);
    }

    /// A group of the test user other than `than`.
    fn another_group(than: u32) -> Option<u32> {
        let out = Command::new("/usr/bin/id").arg("-G").output().unwrap();
        String::from_utf8(out.stdout)
            .unwrap()
            .split_whitespace()
            .filter_map(|g| g.parse().ok())
            .find(|g| *g != than)
    }

    /// A new file gets the folder's group: the folder's list and the old
    /// mode would then open a file of another group to that one.
    #[test]
    fn an_export_over_a_file_of_another_group_leaves_it_to_its_owner() {
        for write in [export_over, replace] {
            let dir = team();
            let path = dir.file("f", 0o640, &[]);
            let folder_group = fs::metadata(dir.path()).unwrap().gid();
            let Some(group) = another_group(folder_group) else {
                use std::io::Write;
                let mut out = std::io::stderr();
                writeln!(out, "SKIPPED: the user has no second group").unwrap();
                return;
            };
            std::os::unix::fs::chown(&path, None, Some(group)).unwrap();
            write(&path);
            assert_eq!(fs::read(&path).unwrap(), b"exported");
            assert_eq!((mode(&path), list(&path)), (0o600, Vec::new()));
        }
    }

    const KEEPS_ALL: &str = "everyone deny delete_child";

    /// #1258: no number of saves leaves anything in a folder that lets
    /// nothing be removed, with a list on the file or without.
    #[test]
    fn repeated_saves_where_nothing_may_be_removed_leave_nothing() {
        for entries in [&["everyone allow read"][..], &[]] {
            let dir = Dir::new();
            let path = dir.file("f", 0o640, entries);
            chmod(&["+a", KEEPS_ALL], dir.path());
            let (before, listed) = (ino(&path), list(&path));
            let backups = tempfile::tempdir().unwrap();
            for text in ["one", "two", "three"] {
                save_replacing(
                    &path,
                    text,
                    TextEncoding::Utf8,
                    SaveMode::Overwrite,
                    Some(backups.path()),
                )
                .unwrap();
                assert_eq!(fs::read(&path).unwrap(), text.as_bytes());
                export(&path, b"exported", Some(backups.path())).unwrap();
                assert_eq!(fs::read(&path).unwrap(), b"exported");
                assert_eq!(dir.names(), ["f"], "{entries:?} {text}");
            }
            assert_eq!((ino(&path), list(&path)), (before, listed), "in place");
        }
    }

    /// Without backups there is no way in, and a recipe save or settings
    /// import has none: they say why, and leave the file and folder alone.
    #[test]
    fn a_write_that_cannot_be_done_where_nothing_may_be_removed_leaves_nothing() {
        for entries in [&["everyone allow read"][..], &[]] {
            let dir = Dir::new();
            let path = dir.file("f", 0o640, entries);
            chmod(&["+a", KEEPS_ALL], dir.path());
            for _ in 0..3 {
                let Err(crate::SaveError::Io { source, .. }) =
                    save(&path, "new", TextEncoding::Utf8, SaveMode::Overwrite)
                else {
                    panic!("saved");
                };
                assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
                let exported = export(&path, b"exported", None).unwrap_err();
                assert_eq!(exported.kind(), io::ErrorKind::PermissionDenied);
                let mode = fs::metadata(&path).unwrap().permissions();
                let mode = crate::replacement_permissions(&path, mode);
                let recipe = crate::write_atomic(&path, b"recipe", Some(mode)).unwrap_err();
                assert_eq!(recipe.kind(), io::ErrorKind::PermissionDenied);
                assert_eq!(fs::read(&path).unwrap(), b"old");
                assert_eq!(dir.names(), ["f"], "{entries:?}");
            }
        }
    }

    /// A file whose own list lets it be deleted can still be replaced by a
    /// save, which gives the new file that list: it is, and stays atomic. An
    /// export or recipe save gives no list, so its file would stay behind.
    #[test]
    fn a_file_that_may_be_deleted_is_still_replaced_by_a_save() {
        let dir = Dir::new();
        let path = dir.file("f", 0o640, &["everyone allow delete"]);
        chmod(&["+a", KEEPS_ALL], dir.path());
        saves_keeping(&dir, &path);
        let before = ino(&path);
        let mode = fs::metadata(&path).unwrap().permissions();
        let mode = crate::replacement_permissions(&path, mode);
        let recipe = crate::write_atomic(&path, b"recipe", Some(mode)).unwrap_err();
        assert_eq!(recipe.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(dir.names(), ["f"], "nothing left");
        let backups = tempfile::tempdir().unwrap();
        export(&path, b"exported", Some(backups.path())).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"exported");
        assert_eq!(ino(&path), before, "in place");
        assert_eq!(dir.names(), ["f"], "nothing left");
    }

    /// Where the folder hands on the same list, exports and recipe saves
    /// replace the file as before, and nothing stays behind.
    #[test]
    fn a_handed_on_right_to_delete_keeps_exports_atomic() {
        for write in [export_over, replace] {
            let dir = team();
            chmod(&["+a", KEEPS_ALL], dir.path());
            let path = dir.file("f", 0o660, &[]);
            let (before, entries) = (ino(&path), list(&path));
            write(&path);
            assert_eq!(fs::read(&path).unwrap(), b"exported");
            assert_ne!(ino(&path), before, "replaced");
            assert_eq!((mode(&path), list(&path)), (0o660, entries));
            assert_eq!(dir.names(), ["f"], "nothing left");
        }
    }

    /// A new file in such a folder still costs one empty file, as only the
    /// temporary file tells what the folder hands on; writing it again
    /// costs none.
    #[test]
    fn a_new_file_where_nothing_may_be_removed_leaves_one_empty_file_at_most() {
        type Write = fn(&Path, &Path);
        let save_new: Write = |path, backups| {
            let mode = SaveMode::CreateNew;
            save_replacing(path, "new", TextEncoding::Utf8, mode, Some(backups)).unwrap();
        };
        let export_new: Write = |path, backups| export(path, b"new", Some(backups)).unwrap();
        for write in [save_new, export_new] {
            let dir = Dir::new();
            chmod(&["+a", KEEPS_ALL], dir.path());
            let backups = tempfile::tempdir().unwrap();
            let path = dir.path().join("f");
            write(&path, backups.path());
            assert_eq!(fs::read(&path).unwrap(), b"new");
            let names = dir.names();
            assert!(names.len() <= 2, "{names:?}");
            for name in names.iter().filter(|n| *n != "f") {
                let left = fs::metadata(dir.path().join(name)).unwrap();
                assert_eq!(left.len(), 0, "{name}");
            }
            export(&path, b"again", Some(backups.path())).unwrap();
            assert_eq!(dir.names(), names, "no more");
        }
    }
}
