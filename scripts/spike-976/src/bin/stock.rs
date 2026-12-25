#[path = "../common.rs"]
mod common;
fn main() { common::run("stock", || tree_sitter_c_sharp::LANGUAGE.into()); }
