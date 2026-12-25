// Build glue written for the #976 spike. Steps:
//  1. find the grammar's generated parser.c (registry source, no vendoring);
//  2. compile a host harness that #includes it unmodified and dumps the big
//     pointer-free tables into one struct image;
//  3. deflate that image into OUT_DIR/tables.z;
//  4. write OUT_DIR/parser_packed.c: parser.c with those initializers
//     removed and the arrays moved into one zero-initialised struct (.bss),
//     plus two accessors; compile it under a different language symbol.
use std::{env, fs, path::{Path, PathBuf}, process::Command};

// (name, element type, dimensions or "" for an unsized array)
const TABLES: &[(&str, &str, &str)] = &[
    ("ts_lex_modes", "TSLexerMode", "[STATE_COUNT]"),
    ("ts_parse_table", "uint16_t", "[LARGE_STATE_COUNT][SYMBOL_COUNT]"),
    ("ts_small_parse_table", "uint16_t", ""),
    ("ts_small_parse_table_map", "uint32_t", ""),
    ("ts_parse_actions", "TSParseActionEntry", ""),
    ("ts_primary_state_ids", "TSStateId", "[STATE_COUNT]"),
];

fn find_src() -> PathBuf {
    if let Ok(p) = env::var("T3_GRAMMAR_SRC") {
        return PathBuf::from(p);
    }
    let home = env::var("CARGO_HOME").unwrap_or_else(|_| format!("{}/.cargo", env::var("HOME").unwrap()));
    for reg in fs::read_dir(Path::new(&home).join("registry/src")).unwrap() {
        let p = reg.unwrap().path().join("tree-sitter-c-sharp-0.24.0");
        if p.join("src/parser.c").exists() {
            return p;
        }
    }
    panic!("grammar source not found; set T3_GRAMMAR_SRC");
}

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let src = find_src();
    let src_dir = src.join("src");
    let parser = fs::read_to_string(src_dir.join("parser.c")).unwrap();
    let mut lines: Vec<&str> = parser.lines().collect();

    // Remove each table's initializer ("static const T name... = {" up to "};").
    let mut first_at = usize::MAX;
    for (name, _, _) in TABLES {
        let key = format!(" {}[", name);
        let i = lines.iter().position(|l| l.starts_with("static const ") && l.contains(&key) && l.ends_with("= {")).unwrap_or_else(|| panic!("{name} not found"));
        let j = i + lines[i..].iter().position(|l| *l == "};").unwrap();
        first_at = first_at.min(i);
        for k in i..=j {
            lines[k] = "";
        }
    }
    // Harness: unmodified parser.c + a dump of the struct image.
    let mut h = String::from("#include <stdio.h>\n#include <stddef.h>\n#include <string.h>\n#include <stdlib.h>\n#include \"parser.c\"\n");
    h.push_str("struct img {\n");
    for (n, _, _) in TABLES {
        h.push_str(&format!("  _Alignas(8) unsigned char {n}[sizeof({n})];\n"));
    }
    h.push_str("};\nint main(int c, char **v) {\n  struct img *m = calloc(1, sizeof *m);\n");
    for (n, _, _) in TABLES {
        h.push_str(&format!("  memcpy(m->{n}, (const void *){n}, sizeof({n}));\n"));
    }
    h.push_str("  FILE *f = fopen(v[1], \"wb\"); fwrite(m, 1, sizeof *m, f); fclose(f);\n  f = fopen(v[2], \"w\");\n");
    for (n, t, _) in TABLES {
        h.push_str(&format!("  fprintf(f, \"#define T3_N_{n} %zu\\n\", sizeof({n}) / sizeof({t}));\n"));
    }
    h.push_str("  fclose(f);\n  return 0;\n}\n");
    fs::write(out.join("harness.c"), h).unwrap();
    let tool = cc::Build::new().get_compiler();
    let exe = out.join("harness");
    let st = Command::new(tool.path())
        .arg("-O0").arg("-w").arg(format!("-I{}", src_dir.display())).arg("-o").arg(&exe).arg(out.join("harness.c")).arg(src_dir.join("scanner.c"))
        .status().unwrap();
    assert!(st.success(), "harness compile failed");
    let img = out.join("tables.bin");
    let sizes_h = out.join("t3_sizes.h");
    assert!(Command::new(&exe).arg(&img).arg(&sizes_h).status().unwrap().success());
    let raw = fs::read(&img).unwrap();
    let z = miniz_oxide::deflate::compress_to_vec(&raw, 9);
    fs::write(out.join("tables.z"), &z).unwrap();
    println!("cargo:warning=tables raw {} deflated {}", raw.len(), z.len());
    fs::write(out.join("tables_len.rs"), format!("pub const RAW_LEN: usize = {};\n", raw.len())).unwrap();

    // Packed parser.c.
    let mut decl = String::from("#include \"t3_sizes.h\"\nstruct t3_img {\n");
    for (n, t, d) in TABLES {
        let dim = if d.is_empty() { format!("[T3_N_{n}]") } else { d.to_string() };
        decl.push_str(&format!("  _Alignas(8) {t} {n}{dim};\n"));
    }
    decl.push_str("};\nstatic struct t3_img t3_t;\n");
    for (n, _, _) in TABLES {
        decl.push_str(&format!("#define {n} t3_t.{n}\n"));
    }
    lines[first_at] = Box::leak(decl.into_boxed_str());
    let mut packed = lines.join("\n");
    packed = packed.replace("tree_sitter_c_sharp(void)", "t3_packed_c_sharp(void)");
    packed.push_str("\nunsigned char *t3_tables_ptr(void) { return (unsigned char *)&t3_t; }\nunsigned long t3_tables_len(void) { return sizeof t3_t; }\n");
    fs::write(out.join("parser_packed.c"), packed).unwrap();

    cc::Build::new()
        .std("c11")
        .include(&src_dir)
        .include(&out)
        .file(out.join("parser_packed.c"))
        .file(src_dir.join("scanner.c"))
        .warnings(false)
        .compile("t3packedcs");
    println!("cargo:rerun-if-changed=build.rs");
}
