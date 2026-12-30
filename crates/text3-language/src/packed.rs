//! Grammars with their parse tables packed (#982, #984, ADR 0009 option b).
//!
//! `build.rs` moves each grammar's six big tables (C# 7 MB, C++ 3.4 MB,
//! TypeScript, TSX, Ruby and PHP 2 to 3 MB; Shell, Rust, Markdown and C
//! 0.4 to 1.4 MB, #976) out of the generated C into one
//! zero-initialised static struct per grammar and stores them deflated. The
//! first call to a grammar's function ([`c_sharp`], [`cpp`], [`typescript`],
//! [`tsx`], [`ruby`], [`php`], [`bash`], [`rust`], [`markdown`],
//! [`markdown_inline`], [`c`]) inflates only that grammar's tables; nothing
//! happens at start-up or for any other language.
//!
//! Lifetime: tree-sitter parsers and trees keep a raw pointer to the
//! language, and the tables are plain static memory, so they are never
//! released while the process lives (up to about 7 MB resident for C# after
//! the first C# file, 0.4 to 3.5 MB for the others, since every table is
//! written). Freeing them would need proof that no `Tree`, `Parser` or query
//! still points at them; that is not cheap to guarantee, so it is not done.
use tree_sitter_language::LanguageFn;

/// Inflate `z` into the table image `dst`; true when it filled it exactly.
fn inflate(z: &[u8], dst: &mut [u8]) -> bool {
    let mut core = Box::new(miniz_oxide::inflate::core::DecompressorOxide::new());
    let (status, _, n) = miniz_oxide::inflate::core::decompress(
        &mut core,
        z,
        dst,
        0,
        miniz_oxide::inflate::core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
    );
    status == miniz_oxide::inflate::TINFLStatus::Done && n == dst.len()
}

/// One packed grammar: a function returning its language, or `None` if the
/// packed data cannot be unpacked (the language then simply has no syntax
/// colouring; nothing panics or poisons). The first caller inflates, others
/// wait. The macro is called by the list `build.rs` writes, one entry per
/// grammar, with the C symbol names it generated.
macro_rules! packed_grammar {
    ($name:ident, $lang:ident, $ptr:ident, $len:ident, $raw_len:expr, $z:expr) => {
        pub(crate) fn $name() -> Option<tree_sitter::Language> {
            static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            static PACKED: &[u8] = $z;
            #[allow(unsafe_code)]
            unsafe extern "C" {
                fn $lang() -> *const ();
                fn $ptr() -> *mut u8;
                fn $len() -> usize;
            }
            let ok = *READY.get_or_init(|| {
                // SAFETY: the C side owns a static of `$len()` bytes that
                // nothing reads before this runs (tree-sitter only sees the
                // language through the value returned below).
                // `get_or_init` gives exclusive access for the write, and
                // publishes it to every later caller.
                #[allow(unsafe_code)]
                unsafe {
                    if $len() != $raw_len {
                        return false;
                    }
                    inflate(PACKED, std::slice::from_raw_parts_mut($ptr(), $raw_len))
                }
            });
            if !ok {
                return None;
            }
            // SAFETY: `$lang` is the grammar's language function (the
            // generated `tree_sitter_<name>`, renamed), whose signature is
            // the one `LanguageFn` expects; it returns a pointer to a static
            // `TSLanguage`.
            #[allow(unsafe_code)]
            let f = unsafe { LanguageFn::from_raw($lang) };
            Some(f.into())
        }
    };
}

include!(concat!(env!("OUT_DIR"), "/packed_list.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;
    use tree_sitter_highlight::{HighlightConfiguration, Highlighter};

    fn fnv(s: &str) -> u64 {
        s.bytes().fold(0xcbf29ce484222325u64, |d, b| {
            (d ^ b as u64).wrapping_mul(0x100000001b3)
        })
    }

    /// Digests of the syntax tree and of the full highlight event stream
    /// (and the number of events) of `src` in `lang`.
    fn digest(lang: tree_sitter::Language, highlights: &str, src: &str) -> (u64, u64, usize) {
        let src = src.repeat(20);
        let mut p = Parser::new();
        p.set_language(&lang).unwrap();
        let tree = p.parse(&src, None).unwrap();
        assert!(!tree.root_node().has_error(), "fixture has a syntax error");
        let sexp = tree.root_node().to_sexp();
        let mut cfg = HighlightConfiguration::new(lang, "t", highlights, "", "").unwrap();
        let names: Vec<String> = cfg.names().iter().map(|s| s.to_string()).collect();
        cfg.configure(&names);
        let mut h = Highlighter::new();
        let mut events = String::new();
        let mut n = 0;
        for ev in h
            .highlight(&cfg, src.as_bytes(), None, None, |_| None)
            .unwrap()
        {
            events.push_str(&format!("{:?}", ev.unwrap()));
            n += 1;
        }
        (fnv(&sexp), fnv(&events), n)
    }

    /// Stock and packed grammar behave exactly alike on a fixture that uses
    /// the grammar's external scanner.
    macro_rules! same_as_stock {
        ($test:ident, $packed:expr, $stock:expr, $query:expr, $fixture:literal) => {
            #[test]
            fn $test() {
                let src = include_str!(concat!("../tests/fixtures/packed/", $fixture));
                let stock = digest($stock, &$query, src);
                let packed = digest($packed.unwrap(), &$query, src);
                assert!(stock.2 > 100);
                assert_eq!(stock, packed);
            }
        };
    }

    same_as_stock!(
        c_sharp_matches_stock,
        c_sharp(),
        tree_sitter_c_sharp::LANGUAGE.into(),
        tree_sitter_c_sharp::HIGHLIGHTS_QUERY,
        "sample.cs"
    );
    // Raw strings: R"json( ... )json".
    same_as_stock!(
        cpp_matches_stock,
        cpp(),
        tree_sitter_cpp::LANGUAGE.into(),
        format!(
            "{}\n{}",
            tree_sitter_cpp::HIGHLIGHT_QUERY,
            tree_sitter_c::HIGHLIGHT_QUERY
        ),
        "sample.cpp"
    );
    // Template strings with nested substitutions.
    same_as_stock!(
        typescript_matches_stock,
        typescript(),
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        format!(
            "{}\n{}",
            tree_sitter_typescript::HIGHLIGHTS_QUERY,
            tree_sitter_javascript::HIGHLIGHT_QUERY
        ),
        "sample.ts"
    );
    // Template strings and JSX text.
    same_as_stock!(
        tsx_matches_stock,
        tsx(),
        tree_sitter_typescript::LANGUAGE_TSX.into(),
        format!(
            "{}\n{}",
            tree_sitter_typescript::HIGHLIGHTS_QUERY,
            tree_sitter_javascript::HIGHLIGHT_QUERY
        ),
        "sample.tsx"
    );
    // Heredocs (squiggly, dash, quoted) and percent literals.
    same_as_stock!(
        ruby_matches_stock,
        ruby(),
        tree_sitter_ruby::LANGUAGE.into(),
        tree_sitter_ruby::HIGHLIGHTS_QUERY,
        "sample.rb"
    );
    // Heredoc, nowdoc and the HTML text around `<?php ... ?>` (the `text`
    // nodes the HTML injection is attached to).
    same_as_stock!(
        php_matches_stock,
        php(),
        tree_sitter_php::LANGUAGE_PHP.into(),
        tree_sitter_php::HIGHLIGHTS_QUERY,
        "sample.php"
    );

    // Heredocs (also quoted and with tabs), regexes and expansions.
    same_as_stock!(
        bash_matches_stock,
        bash(),
        tree_sitter_bash::LANGUAGE.into(),
        tree_sitter_bash::HIGHLIGHT_QUERY,
        "sample.sh"
    );
    // Raw strings and nested block comments.
    same_as_stock!(
        rust_matches_stock,
        rust(),
        tree_sitter_rust::LANGUAGE.into(),
        tree_sitter_rust::HIGHLIGHTS_QUERY,
        "sample.rs"
    );
    same_as_stock!(
        markdown_matches_stock,
        markdown(),
        tree_sitter_md::LANGUAGE.into(),
        tree_sitter_md::HIGHLIGHT_QUERY_BLOCK,
        "sample.md"
    );
    same_as_stock!(
        markdown_inline_matches_stock,
        markdown_inline(),
        tree_sitter_md::INLINE_LANGUAGE.into(),
        tree_sitter_md::HIGHLIGHT_QUERY_INLINE,
        "inline.md"
    );
    // No external scanner.
    same_as_stock!(
        c_matches_stock,
        c(),
        tree_sitter_c::LANGUAGE.into(),
        tree_sitter_c::HIGHLIGHT_QUERY,
        "sample.c"
    );

    #[test]
    fn php_fixture_has_html_text_nodes() {
        let mut p = Parser::new();
        p.set_language(&php().unwrap()).unwrap();
        let tree = p
            .parse(include_str!("../tests/fixtures/packed/sample.php"), None)
            .unwrap();
        assert!(tree.root_node().to_sexp().contains("(text)"));
    }

    #[test]
    fn languages_are_stable_across_calls() {
        for f in [
            c_sharp,
            cpp,
            typescript,
            tsx,
            ruby,
            php,
            bash,
            rust,
            markdown,
            markdown_inline,
            c,
        ] {
            assert_eq!(f().unwrap().abi_version(), f().unwrap().abi_version());
            assert_eq!(
                f().unwrap().node_kind_count(),
                f().unwrap().node_kind_count()
            );
        }
    }

    /// Cost of the first use (inflate) of each grammar and of its first
    /// parse: `cargo test -p text3-language --release --locked -- --ignored
    /// --nocapture first_use`. Run it once per grammar in a fresh process
    /// (`-- --exact` with the test below) for cold numbers.
    #[test]
    #[ignore = "timing, run by hand"]
    fn first_use_timing() {
        type Case = (
            &'static str,
            fn() -> Option<tree_sitter::Language>,
            &'static str,
        );
        let cases: [Case; 11] = [
            (
                "c_sharp",
                c_sharp,
                include_str!("../tests/fixtures/packed/sample.cs"),
            ),
            (
                "cpp",
                cpp,
                include_str!("../tests/fixtures/packed/sample.cpp"),
            ),
            (
                "typescript",
                typescript,
                include_str!("../tests/fixtures/packed/sample.ts"),
            ),
            (
                "tsx",
                tsx,
                include_str!("../tests/fixtures/packed/sample.tsx"),
            ),
            (
                "ruby",
                ruby,
                include_str!("../tests/fixtures/packed/sample.rb"),
            ),
            (
                "php",
                php,
                include_str!("../tests/fixtures/packed/sample.php"),
            ),
            (
                "bash",
                bash,
                include_str!("../tests/fixtures/packed/sample.sh"),
            ),
            (
                "rust",
                rust,
                include_str!("../tests/fixtures/packed/sample.rs"),
            ),
            (
                "markdown",
                markdown,
                include_str!("../tests/fixtures/packed/sample.md"),
            ),
            (
                "markdown_inline",
                markdown_inline,
                include_str!("../tests/fixtures/packed/inline.md"),
            ),
            ("c", c, include_str!("../tests/fixtures/packed/sample.c")),
        ];
        for (name, f, src) in cases {
            let t = std::time::Instant::now();
            let lang = f().unwrap();
            let inflate = t.elapsed();
            let t = std::time::Instant::now();
            let mut p = Parser::new();
            p.set_language(&lang).unwrap();
            p.parse(src, None).unwrap();
            let parse = t.elapsed();
            eprintln!("{name}: first language() {inflate:?}, first parse {parse:?}");
        }
    }
}
