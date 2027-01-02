//! Compress every locale's FTL file into OUT_DIR (#310).
//!
//! The 26 Fluent files are about 1 MB of text and only one or two of them
//! are read at a time. Stored deflated they take about a quarter of that
//! in the binary; the chosen locale and en-US are inflated when the
//! localizer is built (well under a millisecond). Comments are left out,
//! and message ids are stored once, in en-US (#1326).

use std::path::Path;

#[path = "src/ids.rs"]
mod ids;

fn main() {
    // Read at run time: `env!` would bake in the path of the checkout the
    // build script was compiled in, and a target directory shared with a
    // removed worktree then looks for locales/ there.
    let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let locales = Path::new(&manifest).join("../../locales");
    let out = std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR");
    println!("cargo:rerun-if-changed={}", locales.display());
    println!("cargo:rerun-if-changed=src/ids.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let read = |path: &Path| {
        let text = std::fs::read_to_string(path).expect("main.ftl is readable UTF-8");
        ids::without_comments(&text)
    };
    let en = read(&locales.join("en-US/main.ftl"));
    for entry in std::fs::read_dir(&locales).expect("locales/ is readable") {
        let dir = entry.expect("locales/ entry").path();
        let ftl = dir.join("main.ftl");
        if !ftl.is_file() {
            continue;
        }
        println!("cargo:rerun-if-changed={}", ftl.display());
        let tag = dir
            .file_name()
            .and_then(|n| n.to_str())
            .expect("locale folder names are ASCII tags");
        let mut text = read(&ftl);
        if tag != "en-US" {
            text = ids::pack(&text, &en);
        }
        let packed = miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 10);
        std::fs::write(Path::new(&out).join(format!("{tag}.ftl.deflate")), packed)
            .expect("OUT_DIR is writable");
    }
}
