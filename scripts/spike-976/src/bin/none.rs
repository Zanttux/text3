// Baseline with the same dependencies but no C# parser at all.
fn main() { println!("rss {}", std::process::id()); let _ = tree_sitter_c_sharp::HIGHLIGHTS_QUERY.len(); let _ = tree_sitter::Parser::new(); }
