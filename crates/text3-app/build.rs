//! Windows: embed the application icon (packaging/windows/text3.rc).
//! macOS: embed an Info.plist in the executable (`__TEXT,__info_plist`), so
//! a binary run outside the app bundle (e.g. `cargo run`) still has the
//! bundle name "Text³" in the menu bar instead of the file name. Inside
//! Text³.app the bundle's own Info.plist applies.
//! All platforms: record which published build this is (#295, D38).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    build_info();
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Icon shown by Explorer, the taskbar pin and the installer.
        println!("cargo:rerun-if-changed=../../packaging/windows/text3.rc");
        println!("cargo:rerun-if-changed=../../packaging/icons/text3.ico");
        embed_resource::compile("../../packaging/windows/text3.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("embed the Windows icon");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Text³</string>
  <key>CFBundleDisplayName</key><string>Text³</string>
  <key>CFBundleIdentifier</key><string>io.github.zanttux.sanain</string>
  <!-- Bundle id kept from earlier versions on purpose (docs/COMPATIBILITY.md). -->
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
"#
    );
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let path = out.join("Info.plist");
    std::fs::write(&path, plist).expect("write Info.plist");
    println!(
        "cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{}",
        path.display()
    );
}

/// Builds that GitHub Actions makes from a push to Zanttux/text3 (the ones
/// the Package workflow publishes) carry their commit and build time;
/// pushes to main, which replace the `nightly` pre-release, are marked
/// nightly. The update check compares them with the `nightly` release.
/// Local and pull-request builds carry nothing.
fn build_info() {
    for k in [
        "GITHUB_ACTIONS",
        "GITHUB_EVENT_NAME",
        "GITHUB_REPOSITORY",
        "GITHUB_REF",
        "GITHUB_SHA",
        "SOURCE_DATE_EPOCH",
    ] {
        println!("cargo:rerun-if-env-changed={k}");
    }
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let sha = var("GITHUB_SHA");
    if var("GITHUB_ACTIONS") != "true"
        || var("GITHUB_EVENT_NAME") != "push"
        || var("GITHUB_REPOSITORY") != "Zanttux/text3"
        || sha.len() != 40
        || !sha.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return;
    }
    let time = var("SOURCE_DATE_EPOCH").parse::<u64>().unwrap_or_else(|_| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    });
    println!("cargo:rustc-env=TEXT3_BUILD_COMMIT={sha}");
    println!("cargo:rustc-env=TEXT3_BUILD_TIME={time}");
    if var("GITHUB_REF") == "refs/heads/main" {
        println!("cargo:rustc-env=TEXT3_BUILD_NIGHTLY=1");
    }
}
