//! Build glue for the packed grammars (#982, #984, ADR 0009 option b).
//!
//! A generated `parser.c` is mostly big pointer-free tables (C# 7 MB, C++
//! 3.4 MB, TypeScript, TSX, Ruby and PHP 2 to 3 MB each, Shell, Rust,
//! Markdown and C 0.2 to 1.2 MB, #976). For every grammar
//! in [`GRAMMARS`] this script
//!  1. finds the grammar crate's source through `cargo metadata` (no
//!     registry globbing; `T3_GRAMMAR_SRC` overrides it);
//!  2. compiles a small harness for the HOST that `#include`s the
//!     unmodified `parser.c` and dumps the six tables into one image;
//!  3. deflates the image into `OUT_DIR/<id>/tables.z`;
//!  4. writes `OUT_DIR/<id>/parser_packed.c`, `parser.c` with those
//!     initialisers removed and the arrays moved into one zero-initialised
//!     static struct, the language function renamed, plus two accessors, and
//!     compiles it for the target together with the grammar's `scanner.c`,
//!     if it has one;
//!  5. lists the grammars in `OUT_DIR/packed_list.rs` for `src/packed.rs`.
//!
//! The grammars are independent and processed on one thread each.
//!
//! Own code (G10): written from the layout visible in the generated C; the
//! transformed copies live only in `OUT_DIR`.
// A build script fails the build by panicking.
#![allow(clippy::unwrap_used)]
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// One packed grammar. `id` names the Rust function in `packed.rs` and the
/// C symbols; `symbol` is the grammar's own C name, from which the language
/// function and the five `<symbol>_external_scanner_*` functions are derived.
struct Grammar {
    id: &'static str,
    krate: &'static str,
    /// Directory of the grammar inside the crate ("" when it is the crate
    /// root); its sources are in `<subdir>/src`.
    subdir: &'static str,
    symbol: &'static str,
    /// Other non-static symbols of the grammar's C, renamed so that the
    /// packed copy and the stock crate can be linked into one test binary
    /// without a duplicate-symbol clash.
    globals: &'static [&'static str],
}

const GRAMMARS: &[Grammar] = &[
    Grammar {
        id: "c_sharp",
        krate: "tree-sitter-c-sharp",
        subdir: "",
        symbol: "tree_sitter_c_sharp",
        globals: &[],
    },
    Grammar {
        id: "cpp",
        krate: "tree-sitter-cpp",
        subdir: "",
        symbol: "tree_sitter_cpp",
        globals: &[],
    },
    Grammar {
        id: "typescript",
        krate: "tree-sitter-typescript",
        subdir: "typescript",
        symbol: "tree_sitter_typescript",
        globals: &[],
    },
    Grammar {
        id: "tsx",
        krate: "tree-sitter-typescript",
        subdir: "tsx",
        symbol: "tree_sitter_tsx",
        globals: &[],
    },
    Grammar {
        id: "ruby",
        krate: "tree-sitter-ruby",
        subdir: "",
        symbol: "tree_sitter_ruby",
        globals: &["NON_IDENTIFIER_CHARS"],
    },
    Grammar {
        id: "php",
        krate: "tree-sitter-php",
        subdir: "php",
        symbol: "tree_sitter_php",
        globals: &[],
    },
    Grammar {
        id: "bash",
        krate: "tree-sitter-bash",
        subdir: "",
        symbol: "tree_sitter_bash",
        globals: &[],
    },
    Grammar {
        id: "rust",
        krate: "tree-sitter-rust",
        subdir: "",
        symbol: "tree_sitter_rust",
        globals: &[],
    },
    Grammar {
        id: "markdown",
        krate: "tree-sitter-md",
        subdir: "tree-sitter-markdown",
        symbol: "tree_sitter_markdown",
        globals: &[],
    },
    Grammar {
        id: "markdown_inline",
        krate: "tree-sitter-md",
        subdir: "tree-sitter-markdown-inline",
        symbol: "tree_sitter_markdown_inline",
        globals: &[],
    },
    Grammar {
        id: "c",
        krate: "tree-sitter-c",
        subdir: "",
        symbol: "tree_sitter_c",
        globals: &[],
    },
];

/// The big tables, by name. Their element type is read from the declaration
/// (grammar generators differ: `TSLexMode` or `TSLexerMode`), the dimensions
/// are fixed by the generator ("" for an unsized array).
const TABLES: &[(&str, &str)] = &[
    ("ts_lex_modes", "[STATE_COUNT]"),
    ("ts_parse_table", "[LARGE_STATE_COUNT][SYMBOL_COUNT]"),
    ("ts_small_parse_table", ""),
    ("ts_small_parse_table_map", ""),
    ("ts_parse_actions", ""),
    ("ts_primary_state_ids", "[STATE_COUNT]"),
];
const SCANNER_FNS: &[&str] = &["create", "destroy", "scan", "serialize", "deserialize"];

/// The version of `krate` that Cargo.lock pins. Fails when it is missing or
/// ambiguous: guessing would probe the wrong source after a grammar bump.
fn locked_version(lock_text: &str, krate: &str) -> String {
    let want = format!("name = \"{krate}\"");
    let mut lines = lock_text.lines(); // splits on LF and CRLF alike
    let mut found: Option<String> = None;
    while let Some(l) = lines.next() {
        if l.trim() == want {
            let v = lines
                .next()
                .and_then(|v| v.trim().strip_prefix("version = \""))
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or_else(|| panic!("{krate}: no version line after its name in Cargo.lock"));
            assert!(
                found.replace(v.to_string()).is_none(),
                "{krate} is locked at more than one version"
            );
        }
    }
    found.unwrap_or_else(|| panic!("{krate} not found in Cargo.lock"))
}

/// The source directory of every grammar crate, by crate name.
fn find_crates() -> Vec<(&'static str, PathBuf)> {
    let mut krates: Vec<&'static str> = GRAMMARS.iter().map(|g| g.krate).collect();
    krates.dedup();
    println!("cargo:rerun-if-env-changed=T3_GRAMMAR_SRC");
    if let Ok(p) = env::var("T3_GRAMMAR_SRC") {
        // A directory holding one directory per grammar crate, named after it.
        return krates
            .into_iter()
            .map(|k| (k, Path::new(&p).join(k)))
            .collect();
    }
    // `cargo metadata` of the whole workspace wants every package of every
    // platform downloaded, which an offline or per-target build does not
    // have. A one-package project that depends on exactly the locked versions
    // of the grammars resolves from what is already in Cargo's cache and
    // gives the same source directories (also for vendored or replaced
    // sources).
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let lock = Path::new(&env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("../../Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let lock_text = fs::read_to_string(&lock).expect("cannot read Cargo.lock");
    let mut deps = String::new();
    for k in &krates {
        deps.push_str(&format!("{k} = \"={}\"\n", locked_version(&lock_text, k)));
    }
    let probe = out_dir.join("probe");
    fs::create_dir_all(probe.join("src")).expect("probe dir");
    fs::write(probe.join("src/lib.rs"), "").expect("probe lib");
    fs::write(
        probe.join("Cargo.toml"),
        format!(
            "[package]\nname = \"t3-probe\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[workspace]\n\n[dependencies]\n{deps}"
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
    // Each package carries its own "manifest_path"; a grammar's directory is
    // named after the crate (with a version in the registry source, plain in
    // a vendored copy). No JSON dependency: only paths are read.
    let mp = "\"manifest_path\":\"";
    let mut dirs = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find(mp) {
        let s = from + i + mp.len();
        let e = text[s..].find('"').unwrap();
        // JSON escapes: only backslashes matter in paths (Windows).
        let path = PathBuf::from(text[s..s + e].replace("\\\\", "\\"));
        from = s + e;
        if let Some(dir) = path.parent() {
            let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
            for k in &krates {
                let rest = name.strip_prefix(k);
                // "tree-sitter-cpp" or "tree-sitter-cpp-0.23.4", not "...-cpp-extra".
                if rest.is_some_and(|r| {
                    r.is_empty()
                        || r.strip_prefix('-')
                            .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))
                }) {
                    dirs.push((*k, dir.to_path_buf()));
                }
            }
        }
    }
    for k in &krates {
        assert!(
            dirs.iter().any(|d| d.0 == *k),
            "{k} not found in cargo metadata; set T3_GRAMMAR_SRC"
        );
    }
    dirs
}

/// Host and target must lay out C types alike, because the image is dumped
/// by the host and read by the target as raw bytes: same byte order and the
/// same ABI family (MSVC and GNU differ in struct and bit-field layout
/// rules). A cross build that breaks this must fail here, not produce a
/// wrong parser.
fn check_host_target(host: &str) {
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
}

/// Pack one grammar; returns the raw image length.
fn pack(g: &Grammar, crate_dir: &Path, host: &str, out_root: &Path) -> usize {
    let out = out_root.join(g.id);
    fs::create_dir_all(&out).unwrap();
    let src_dir = crate_dir.join(g.subdir).join("src");
    // The grammar's own sources (and, for some, a shared header next to them).
    println!("cargo:rerun-if-changed={}", src_dir.display());
    // Only some grammars have a scanner of their own (C has none).
    let scanner = Some(src_dir.join("scanner.c")).filter(|p| p.is_file());
    let parser = fs::read_to_string(src_dir.join("parser.c"))
        .unwrap_or_else(|e| panic!("{}: parser.c: {e}", g.id));
    let mut lines: Vec<&str> = parser.lines().collect();

    // Find each table; remember its element type; blank its initialiser.
    let mut first_at = usize::MAX;
    let mut types: Vec<String> = Vec::new();
    for (name, _) in TABLES {
        let key = format!(" {name}[");
        let i = lines
            .iter()
            .position(|l| l.starts_with("static const ") && l.contains(&key) && l.ends_with("= {"))
            .unwrap_or_else(|| panic!("{}: {name} not found in parser.c", g.id));
        let ty = lines[i]["static const ".len()..]
            .split(&key)
            .next()
            .unwrap()
            .trim()
            .to_string();
        let j = i + lines[i..].iter().position(|l| *l == "};").unwrap();
        first_at = first_at.min(i);
        types.push(ty);
        for l in &mut lines[i..=j] {
            *l = "";
        }
    }

    // The struct, declared once with the counts spelled by `count`.
    let decl = |count: &dyn Fn(&str) -> String| {
        let mut d = String::from("struct t3_img {\n");
        for ((n, dims), t) in TABLES.iter().zip(&types) {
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
    h.push_str(&decl(&|n| format!("sizeof({n}) / sizeof({n}[0])")));
    h.push_str("int main(int c, char **v) {\n  struct t3_img *m = calloc(1, sizeof *m);\n");
    for (n, _) in TABLES {
        h.push_str(&format!("  memcpy(m->{n}, {n}, sizeof(m->{n}));\n"));
    }
    h.push_str(
        "  FILE *f = fopen(v[1], \"wb\"); if (!f) return 1; fwrite(m, 1, sizeof *m, f); fclose(f);\n  f = fopen(v[2], \"w\"); if (!f) return 1;\n",
    );
    for (n, _) in TABLES {
        h.push_str(&format!(
            "  fprintf(f, \"%zu\\n\", sizeof({n}) / sizeof({n}[0]));\n"
        ));
    }
    h.push_str("  fclose(f);\n  return 0;\n}\n");
    fs::write(out.join("harness.c"), h).unwrap();

    // The harness runs here, so it is compiled for the host, not the target.
    let tool = cc::Build::new()
        .host(host)
        .target(host)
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
            .args(&scanner);
    } else {
        cmd.arg("-w")
            .arg(format!("-I{}", src_dir.display()))
            .arg("-o")
            .arg(&exe)
            .arg(out.join("harness.c"))
            .args(&scanner);
    }
    let st = cmd.status().expect("cannot run the host C compiler");
    assert!(st.success(), "{}: harness compile failed", g.id);
    let img = out.join("tables.bin");
    let counts = out.join("counts.txt");
    assert!(
        Command::new(&exe)
            .arg(&img)
            .arg(&counts)
            .status()
            .unwrap()
            .success(),
        "{}: harness run failed",
        g.id
    );
    let raw = fs::read(&img).unwrap();
    let z = miniz_oxide::deflate::compress_to_vec(&raw, 9);
    fs::write(out.join("tables.z"), &z).unwrap();

    // Packed parser.c: arrays live in one zero-initialised static struct.
    let counts: Vec<String> = fs::read_to_string(&counts)
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    let idx = |n: &str| TABLES.iter().position(|t| t.0 == n).unwrap();
    let mut d = decl(&|n| counts[idx(n)].clone());
    d.push_str("static struct t3_img t3_t;\n");
    for (n, _) in TABLES {
        d.push_str(&format!("#define {n} t3_t.{n}\n"));
    }
    lines[first_at] = Box::leak(d.into_boxed_str());
    let mut packed = lines.join("\n");
    let id = g.id;
    let sym = g.symbol;
    let renamed = packed.replace(&format!("{sym}(void)"), &format!("t3_packed_{id}(void)"));
    assert!(renamed != packed, "{id}: language function {sym} not found");
    packed = renamed.replace(
        &format!("{sym}_external_scanner_"),
        &format!("t3_packed_{id}_scanner_"),
    );
    packed.push_str(&format!(
        "\nunsigned char *t3_tables_ptr_{id}(void) {{ return (unsigned char *)&t3_t; }}\nunsigned long t3_tables_len_{id}(void) {{ return sizeof t3_t; }}\n"
    ));
    fs::write(out.join("parser_packed.c"), packed).unwrap();

    let mut b = cc::Build::new();
    b.include(&src_dir)
        .file(out.join("parser_packed.c"))
        .files(&scanner)
        .warnings(false);
    if b.get_compiler().is_like_msvc() {
        b.flag("/utf-8");
    } else {
        b.std("c11");
    }
    for f in SCANNER_FNS {
        b.define(
            &format!("{sym}_external_scanner_{f}"),
            format!("t3_packed_{id}_scanner_{f}").as_str(),
        );
    }
    for n in g.globals {
        b.define(n, format!("t3_packed_{id}_{n}").as_str());
    }
    b.compile(&format!("t3packed_{id}"));
    raw.len()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let crates = find_crates();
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
    check_host_target(&host);
    let lens: Vec<usize> = std::thread::scope(|s| {
        let jobs: Vec<_> = GRAMMARS
            .iter()
            .map(|g| {
                let dir = &crates.iter().find(|c| c.0 == g.krate).unwrap().1;
                let (host, out) = (&host, &out);
                s.spawn(move || pack(g, dir, host, out))
            })
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    // One macro call per grammar, expanded by src/packed.rs.
    let mut list = String::new();
    for (g, len) in GRAMMARS.iter().zip(lens) {
        let id = g.id;
        list.push_str(&format!(
            "packed_grammar!({id}, t3_packed_{id}, t3_tables_ptr_{id}, t3_tables_len_{id}, {len}, include_bytes!(concat!(env!(\"OUT_DIR\"), \"/{id}/tables.z\")));\n"
        ));
    }
    fs::write(out.join("packed_list.rs"), list).unwrap();
}
