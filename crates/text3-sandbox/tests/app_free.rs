//! The app links the sandbox only on purpose (#1211): as an optional
//! dependency of `text3-app`, behind `extension-code`, which is not a
//! default feature. No other package names it. Read from the manifests, as
//! the lock file does not say which dependencies are optional.
#![allow(clippy::unwrap_used)]

use std::path::Path;

#[test]
fn the_sandbox_is_only_an_optional_dependency_of_the_app() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut naming = Vec::new();
    for dir in std::fs::read_dir(&crates).unwrap() {
        let dir = dir.unwrap().path();
        let Ok(manifest) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        if manifest.contains("text3-sandbox") && !dir.ends_with("text3-sandbox") {
            naming.push((dir, manifest.replace('\r', "")));
        }
    }
    let [(dir, manifest)] = naming.as_slice() else {
        panic!("{naming:?}");
    };
    assert!(dir.ends_with("text3-app"), "{}", dir.display());
    let lines: Vec<&str> = manifest
        .lines()
        .filter(|l| l.contains("text3-sandbox"))
        .collect();
    assert_eq!(
        lines,
        [
            r#"extension-code = ["dep:text3-sandbox"]"#,
            r#"text3-sandbox = { path = "../text3-sandbox", optional = true }"#,
        ]
    );
    // Neither a default feature, nor turned on by another.
    assert!(!manifest.contains("\ndefault ="));
    let naming_it = manifest
        .lines()
        .filter(|l| l.contains("\"extension-code\""));
    assert_eq!(naming_it.count(), 0);
}
