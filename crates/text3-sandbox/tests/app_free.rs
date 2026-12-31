//! The app must not link the sandbox before the Extensions work does it on
//! purpose (#944): no package of the lock file names it. The lock file has
//! real names, so a renamed dependency is seen too.
#![allow(clippy::unwrap_used)]

#[test]
fn no_other_crate_depends_on_the_sandbox() {
    let lock = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock");
    let lock = std::fs::read_to_string(lock).unwrap().replace('\r', "");
    assert!(lock.contains("name = \"text3-sandbox\"\n"));
    // As a dependency it is a line of its own: `"text3-sandbox",`.
    assert!(!lock.contains("\n \"text3-sandbox\""));
}
