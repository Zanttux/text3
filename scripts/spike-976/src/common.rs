use std::time::Instant;
use tree_sitter::{Language, Parser};
use tree_sitter_highlight::{HighlightConfiguration, Highlighter};

pub const SAMPLE: &str = r#"using System;
using System.Collections.Generic;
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

thread_local! { static REP: usize = std::env::var("REP").ok().and_then(|s| s.parse().ok()).unwrap_or(300); }
pub fn rss_kb() -> u64 {
    let o = std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().parse().unwrap_or(0)
}

pub fn run(label: &str, get: impl FnOnce() -> Language) {
    let r0 = rss_kb();
    let t = Instant::now();
    let lang = get();
    let t_lang = t.elapsed();
    let r1 = rss_kb();
    let src = SAMPLE.repeat(REP.with(|r| *r));
    let t = Instant::now();
    let mut p = Parser::new();
    p.set_language(&lang).unwrap();
    let tree = p.parse(&src, None).unwrap();
    let t_parse = t.elapsed();
    let r2 = rss_kb();
    // Highlight events as a stable digest.
    let mut cfg = HighlightConfiguration::new(lang, "c_sharp", tree_sitter_c_sharp::HIGHLIGHTS_QUERY, "", "").unwrap();
    let names: Vec<String> = cfg.names().iter().map(|s| s.to_string()).collect();
    cfg.configure(&names);
    let mut h = Highlighter::new();
    let mut digest: u64 = 0xcbf29ce484222325;
    let mut n = 0u64;
    for ev in h.highlight(&cfg, SAMPLE.repeat(REP.with(|r| *r)).as_bytes(), None, None, |_| None).unwrap() {
        let s = format!("{:?}", ev.unwrap());
        for b in s.bytes() { digest = (digest ^ b as u64).wrapping_mul(0x100000001b3); }
        n += 1;
    }
    let sexp = tree.root_node().to_sexp();
    let mut sd: u64 = 0xcbf29ce484222325;
    for b in sexp.bytes() { sd = (sd ^ b as u64).wrapping_mul(0x100000001b3); }
    println!("{label}: language {:?} first parse {:?} | rss {} -> {} -> {} KB | errors={} sexp_len={} sexp_fnv={sd:x} hl_events={n} hl_fnv={digest:x}", t_lang, t_parse, r0, r1, r2, tree.root_node().has_error(), sexp.len());
}
