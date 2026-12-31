//! The app must not link the sandbox before the Extensions work does it on
//! purpose (#944): no other crate names it in its manifest.
#![allow(clippy::unwrap_used)]

#[test]
fn no_other_crate_depends_on_the_sandbox() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    for entry in std::fs::read_dir(crates).unwrap() {
        let dir = entry.unwrap().path();
        if dir.file_name().unwrap() == "text3-sandbox" {
            continue;
        }
        let manifest = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
        assert!(!manifest.contains("text3-sandbox"), "{}", dir.display());
    }
}
