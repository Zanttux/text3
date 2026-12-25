//! Build glue for the packed C# grammar (#982, ADR 0009 option b).
//!
//! The C# grammar's generated `parser.c` is mostly big pointer-free tables
//! (7 MB). This script
//!  1. finds the grammar crate's source through `cargo metadata` (no
//!     registry globbing; `T3_GRAMMAR_SRC` overrides it);
//!  2. compiles a small harness for the HOST that `#include`s the
//!     unmodified `parser.c` and dumps the six tables into one image;
//!  3. deflates the image into `OUT_DIR/tables.z`;
//!  4. writes `OUT_DIR/parser_packed.c`, `parser.c` with those initialisers
//!     removed and the arrays moved into one zero-initialised static struct,
//!     the language function renamed, plus two accessors, and compiles it
//!     for the target together with the grammar's own `scanner.c`.
//!
//! Own code (G10): written from the layout visible in the generated C; the
//! transformed copy lives only in `OUT_DIR`.
// A build script fails the build by panicking.
#![allow(clippy::unwrap_used)]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

// (name, element type, dimensions or "" for an unsized array)
const TABLES: &[(&str, &str, &str)] = &[
    ("ts_lex_modes", "TSLexerMode", "[STATE_COUNT]"),
    (
        "ts_parse_table",
        "uint16_t",
        "[LARGE_STATE_COUNT][SYMBOL_COUNT]",
    ),
    ("ts_small_parse_table", "uint16_t", ""),
    ("ts_small_parse_table_map", "uint32_t", ""),
    ("ts_parse_actions", "TSParseActionEntry", ""),
    ("ts_primary_state_ids", "TSStateId", "[STATE_COUNT]"),
];
const SCANNER_FNS: &[&str] = &["create", "destroy", "scan", "serialize", "deserialize"];

fn find_src() -> PathBuf {
    println!("cargo:rerun-if-env-changed=T3_GRAMMAR_SRC");
    if let Ok(p) = env::var("T3_GRAMMAR_SRC") {
        return PathBuf::from(p);
    }
    // `cargo metadata` of the whole workspace wants every package of every
    // platform downloaded, which an offline or per-target build does not
    // have. A one-package project that depends on exactly the locked version
    // of the grammar resolves from what is already in Cargo's cache and gives
    // the same source directory (also for vendored or replaced sources).
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let lock = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("../../Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let version = {
        let text = fs::read_to_string(&lock).expect("cannot read Cargo.lock");
        let mut lines = text.lines();
        let mut found = None;
        while let Some(l) = lines.next() {
            if l.trim() == "name = \"tree-sitter-c-sharp\"" {
                found = lines
                    .next()
                    .and_then(|v| v.trim().strip_prefix("version = \""))
                    .and_then(|v| v.strip_suffix('"'))
                    .map(String::from);
                break;
            }
        }
        found.expect("tree-sitter-c-sharp version not found in Cargo.lock")
    };
    let probe = out_dir.join("probe");
    fs::create_dir_all(probe.join("src")).expect("probe dir");
    fs::write(probe.join("src/lib.rs"), "").expect("probe lib");
    fs::write(
        probe.join("Cargo.toml"),
        format!(
            "[package]\nname = \"t3-probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\ntree-sitter-c-sharp = \"={version}\"\n"
        ),
    )
    .expect("probe manifest");
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--offline"])
        .arg("--manifest-path")
        .arg(probe.join("Cargo.toml"))
        // Not the build's own target directory: no lock on it is taken.
        .env("CARGO_TARGET_DIR", out_dir.join("probe-target"))
        .output()
        .expect("cannot run cargo metadata");
    assert!(
        out.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    // Each package carries its own "manifest_path"; the grammar's directory
    // is named after the crate (with a version in the registry source, plain
    // in a vendored copy). No JSON dependency: only paths are read.
    let mp = "\"manifest_path\":\"";
    let mut from = 0;
    while let Some(i) = text[from..].find(mp) {
        let s = from + i + mp.len();
        let e = text[s..].find('"').unwrap();
        // JSON escapes: only backslashes matter in paths (Windows).
        let path = PathBuf::from(text[s..s + e].replace("\\\\", "\\"));
        from = s + e;
        if let Some(dir) = path.parent() {
            let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "tree-sitter-c-sharp" || name.starts_with("tree-sitter-c-sharp-") {
                return dir.to_path_buf();
            }
        }
    }
    panic!("tree-sitter-c-sharp not found in cargo metadata; set T3_GRAMMAR_SRC");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let src = find_src();
    let src_dir = src.join("src");
    println!(
        "cargo:rerun-if-changed={}",
        src_dir.join("parser.c").display()
    );
    let parser = fs::read_to_string(src_dir.join("parser.c")).expect("parser.c");
    let mut lines: Vec<&str> = parser.lines().collect();

    let mut first_at = usize::MAX;
    for (name, _, _) in TABLES {
        let key = format!(" {name}[");
        let i = lines
            .iter()
            .position(|l| l.starts_with("static const ") && l.contains(&key) && l.ends_with("= {"))
            .unwrap_or_else(|| panic!("{name} not found in parser.c"));
        let j = i + lines[i..].iter().position(|l| *l == "};").unwrap();
        first_at = first_at.min(i);
        for l in &mut lines[i..=j] {
            *l = "";
        }
    }

    // The struct, declared once with the counts spelled by `count`.
    let decl = |count: &dyn Fn(&str) -> String| {
        let mut d = String::from("struct t3_img {\n");
        for (n, t, dims) in TABLES {
            let dim = if dims.is_empty() {
                format!("[{}]", count(n))
            } else {
                dims.to_string()
            };
            d.push_str(&format!("  {t} {n}{dim};\n"));
        }
        d.push_str("};\n");
        d
    };

    // Harness: the unmodified parser.c plus a dump of the image, for the host.
    let mut h = String::from(
        "#include <stdio.h>\n#include <string.h>\n#include <stdlib.h>\n#include \"parser.c\"\n",
    );
    let harness_decl = decl(&|n| format!("sizeof({n}) / sizeof({n}[0])"));
    h.push_str(&harness_decl);
    h.push_str("int main(int c, char **v) {\n  struct t3_img *m = calloc(1, sizeof *m);\n");
    for (n, _, _) in TABLES {
        h.push_str(&format!("  memcpy(m->{n}, {n}, sizeof(m->{n}));\n"));
    }
    h.push_str(
        "  FILE *f = fopen(v[1], \"wb\"); if (!f) return 1; fwrite(m, 1, sizeof *m, f); fclose(f);\n  f = fopen(v[2], \"w\"); if (!f) return 1;\n",
    );
    for (n, _, _) in TABLES {
        h.push_str(&format!(
            "  fprintf(f, \"%zu\\n\", sizeof({n}) / sizeof({n}[0]));\n"
        ));
    }
    h.push_str("  fclose(f);\n  return 0;\n}\n");
    fs::write(out.join("harness.c"), h).unwrap();

    // The harness runs here, so it is compiled for the host, not the target.
    let host = env::var("HOST").unwrap();
    for v in [
        "CC",
        "CFLAGS",
        "HOST_CC",
        "HOST_CFLAGS",
        "CC_ENABLE_DEBUG_OUTPUT",
    ] {
        println!("cargo:rerun-if-env-changed={v}");
    }
    // The table image is dumped by the host and read by the target as raw
    // bytes, so both must lay out the C types the same way: same byte order
    // and the same ABI family (MSVC and GNU differ in struct and bit-field
    // layout rules). A cross build that breaks this must fail here, not
    // produce a wrong parser.
    let target = env::var("TARGET").unwrap();
    let host_little = cfg!(target_endian = "little");
    let target_little = env::var("CARGO_CFG_TARGET_ENDIAN").unwrap() == "little";
    assert!(
        host_little == target_little,
        "packed grammar tables: host and target byte order differ"
    );
    assert!(
        host.ends_with("-msvc") == target.ends_with("-msvc"),
        "packed grammar tables: host and target C ABI families (MSVC or GNU) differ"
    );
    let tool = cc::Build::new()
        .host(&host)
        .target(&host)
        .opt_level(0)
        .cargo_metadata(false)
        .cargo_warnings(false)
        .get_compiler();
    let exe = out.join(if cfg!(windows) {
        "harness.exe"
    } else {
        "harness"
    });
    let mut cmd = tool.to_command();
    if tool.is_like_msvc() {
        cmd.arg("/nologo")
            .arg("/utf-8")
            .arg("/w")
            .arg(format!("/I{}", src_dir.display()))
            .arg(format!("/Fe{}", exe.display()))
            .arg(format!("/Fo{}\\", out.display()))
            .arg(out.join("harness.c"))
            .arg(src_dir.join("scanner.c"));
    } else {
        cmd.arg("-w")
            .arg(format!("-I{}", src_dir.display()))
            .arg("-o")
            .arg(&exe)
            .arg(out.join("harness.c"))
            .arg(src_dir.join("scanner.c"));
    }
    let st = cmd.status().expect("cannot run the host C compiler");
    assert!(st.success(), "harness compile failed");
    let img = out.join("tables.bin");
    let counts = out.join("counts.txt");
    assert!(
        Command::new(&exe)
            .arg(&img)
            .arg(&counts)
            .status()
            .unwrap()
            .success(),
        "harness run failed"
    );
    let raw = fs::read(&img).unwrap();
    let z = miniz_oxide::deflate::compress_to_vec(&raw, 9);
    fs::write(out.join("tables.z"), &z).unwrap();
    fs::write(
        out.join("tables_len.rs"),
        format!("const RAW_LEN: usize = {};\n", raw.len()),
    )
    .unwrap();

    // Packed parser.c: arrays live in one zero-initialised static struct.
    let counts: Vec<String> = fs::read_to_string(&counts)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let idx = |n: &str| TABLES.iter().position(|t| t.0 == n).unwrap();
    let mut d = decl(&|n| counts[idx(n)].clone());
    d.push_str("static struct t3_img t3_t;\n");
    for (n, _, _) in TABLES {
        d.push_str(&format!("#define {n} t3_t.{n}\n"));
    }
    lines[first_at] = Box::leak(d.into_boxed_str());
    let mut packed = lines.join("\n");
    packed = packed.replace("tree_sitter_c_sharp(void)", "t3_packed_c_sharp(void)");
    packed = packed.replace(
        "tree_sitter_c_sharp_external_scanner_",
        "t3_packed_c_sharp_scanner_",
    );
    packed.push_str(
        "\nunsigned char *t3_tables_ptr(void) { return (unsigned char *)&t3_t; }\nunsigned long t3_tables_len(void) { return sizeof t3_t; }\n",
    );
    fs::write(out.join("parser_packed.c"), packed).unwrap();

    let mut b = cc::Build::new();
    b.include(&src_dir)
        .file(out.join("parser_packed.c"))
        .file(src_dir.join("scanner.c"))
        .warnings(false);
    if b.get_compiler().is_like_msvc() {
        b.flag("/utf-8");
    } else {
        b.std("c11");
    }
    for f in SCANNER_FNS {
        b.define(
            &format!("tree_sitter_c_sharp_external_scanner_{f}"),
            format!("t3_packed_c_sharp_scanner_{f}").as_str(),
        );
    }
    b.compile("t3packedcsharp");
}
