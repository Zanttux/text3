//! Raw strings, nested block comments and floats use the external scanner.
use std::{collections::HashMap, fmt};

/* outer /* nested */ still outer */
#[derive(Debug, Clone, PartialEq)]
pub struct Invoice<'a, T: Copy> {
    /// The lines of it.
    lines: Vec<(&'a str, T)>,
}

impl<'a, T: Copy + Into<f64>> Invoice<'a, T> {
    pub const RATE: f64 = 1.24e0;

    pub fn total(&self) -> f64 {
        self.lines.iter().map(|&(_, p)| p.into() * Self::RATE).sum()
    }
}

macro_rules! raw {
    ($($x:expr),* $(,)?) => { vec![$($x.to_string()),*] };
}

fn show(map: &HashMap<String, u8>) -> Result<String, fmt::Error> {
    let raw = r#"a "quoted" \n text"#;
    let bytes = br##"more "# here"##;
    let c = 'x';
    match map.get(raw) {
        Some(n @ 1..=9) if *n != 3 => Ok(format!("{n:>3}{c}")),
        Some(_) | None => Ok(String::from_utf8_lossy(bytes).into_owned()),
    }
}
