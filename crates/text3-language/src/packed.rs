//! The C# grammar with its parse tables packed (#982, ADR 0009 option b).
//!
//! `build.rs` moves the grammar's six big tables (7 MB) out of the
//! generated C into one zero-initialised static struct and stores them
//! deflated (0.37 MB). The first call to [`c_sharp`] inflates them into that
//! struct; nothing happens at start-up or for any other language.
//!
//! Lifetime: tree-sitter parsers and trees keep a raw pointer to the
//! language, and the tables are plain static memory, so they are never
//! released while the process lives (up to about 7 MB resident after the first
//! C# file, since every table is written). Freeing them would need proof that no `Tree`,
//! `Parser` or query still points at them; that is not cheap to guarantee, so
//! it is not done.
use tree_sitter_language::LanguageFn;

include!(concat!(env!("OUT_DIR"), "/tables_len.rs"));
static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tables.z"));

#[allow(unsafe_code)]
unsafe extern "C" {
    fn t3_packed_c_sharp() -> *const ();
    fn t3_tables_ptr() -> *mut u8;
    fn t3_tables_len() -> usize;
}

static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Inflate the tables once (first caller; others wait) and return the
/// language, or `None` if the packed data cannot be unpacked (the language
/// then simply has no syntax colouring; nothing panics or poisons).
pub(crate) fn c_sharp() -> Option<tree_sitter::Language> {
    let ok = *READY.get_or_init(|| {
        // SAFETY: the C side owns a static of `t3_tables_len()` bytes that
        // nothing reads before this runs (tree-sitter only sees the language
        // through the value returned below). `get_or_init` gives exclusive
        // access for the write, and publishes it to every later caller.
        #[allow(unsafe_code)]
        unsafe {
            if t3_tables_len() != RAW_LEN {
                return false;
            }
            let dst = std::slice::from_raw_parts_mut(t3_tables_ptr(), RAW_LEN);
            let mut core = Box::new(miniz_oxide::inflate::core::DecompressorOxide::new());
            let (status, _, n) = miniz_oxide::inflate::core::decompress(
                &mut core,
                PACKED,
                dst,
                0,
                miniz_oxide::inflate::core::inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF,
            );
            status == miniz_oxide::inflate::TINFLStatus::Done && n == RAW_LEN
        }
    });
    if !ok {
        return None;
    }
    // SAFETY: `t3_packed_c_sharp` is the grammar's language function (the
    // generated `tree_sitter_c_sharp`, renamed), whose signature is the one
    // `LanguageFn` expects; it returns a pointer to a static `TSLanguage`.
    #[allow(unsafe_code)]
    let f = unsafe { LanguageFn::from_raw(t3_packed_c_sharp) };
    Some(f.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;
    use tree_sitter_highlight::{HighlightConfiguration, Highlighter};

    const SRC: &str = r#"using System;
namespace Demo {
    /// <summary>Doc</summary>
    public sealed class Account<T> : IDisposable where T : class {
        private readonly Dictionary<string, int> _map = new();
        public int Id { get; init; }
        public async Task<int> RunAsync(string name, CancellationToken ct = default) {
            var s = $"hello {name} \u00e9";
            foreach (var (k, v) in _map) { if (v > 3 && k != null) Console.WriteLine(k + v); }
            return await Task.FromResult(name?.Length ?? 0);
        }
        public void Dispose() { /* nothing */ }
    }
}
"#;

    fn fnv(s: &str) -> u64 {
        s.bytes().fold(0xcbf29ce484222325u64, |d, b| {
            (d ^ b as u64).wrapping_mul(0x100000001b3)
        })
    }

    fn digest(lang: tree_sitter::Language) -> (u64, u64, usize) {
        let src = SRC.repeat(20);
        let mut p = Parser::new();
        p.set_language(&lang).unwrap();
        let tree = p.parse(&src, None).unwrap();
        assert!(!tree.root_node().has_error());
        let sexp = tree.root_node().to_sexp();
        let mut cfg = HighlightConfiguration::new(
            lang,
            "c_sharp",
            tree_sitter_c_sharp::HIGHLIGHTS_QUERY,
            "",
            "",
        )
        .unwrap();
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

    /// The packed grammar must behave exactly like the crate's own.
    #[test]
    fn packed_matches_stock_tree_and_highlights() {
        let stock = digest(tree_sitter_c_sharp::LANGUAGE.into());
        let packed = digest(c_sharp().unwrap());
        assert!(stock.2 > 100);
        assert_eq!(stock, packed);
    }

    #[test]
    fn language_is_stable_across_calls() {
        assert_eq!(
            c_sharp().unwrap().abi_version(),
            c_sharp().unwrap().abi_version()
        );
        assert_eq!(
            c_sharp().unwrap().node_kind_count(),
            c_sharp().unwrap().node_kind_count()
        );
    }

    /// Cost of the first use (inflate) against the stock grammar's first
    /// parse: `cargo test -p text3-language --release --locked -- --ignored
    /// --nocapture first_use`.
    #[test]
    #[ignore = "timing, run by hand"]
    fn first_use_timing() {
        let t = std::time::Instant::now();
        let lang = c_sharp().unwrap();
        let inflate = t.elapsed();
        let t = std::time::Instant::now();
        let mut p = Parser::new();
        p.set_language(&lang).unwrap();
        p.parse(SRC, None).unwrap();
        let parse = t.elapsed();
        eprintln!("packed: first language() {inflate:?}, first parse {parse:?}");
    }
}
