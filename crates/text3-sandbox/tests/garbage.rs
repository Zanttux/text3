//! Bytes that are not a good module never panic (#1207).
#![allow(clippy::unwrap_used)]

use std::time::Duration;

use proptest::prelude::*;
use text3_sandbox::{Cancel, Context, Limits, LineEnding, Sandbox};

fn try_it(bytes: &[u8]) {
    let limits = Limits {
        memory_bytes: 1 << 20,
        input_bytes: 64,
        fuel: 10_000,
        time: Duration::from_secs(10),
        ..Limits::default()
    };
    if let Ok(sandbox) = Sandbox::load(bytes, limits) {
        let context = Context {
            language: "text",
            line_ending: LineEnding::Cr,
            tab_width: 8,
        };
        let _ = sandbox.run(0, "abc", &context, &Cancel::new());
    }
}

fn good() -> Vec<u8> {
    wat::parse_str(include_str!("probes/up.wat")).unwrap()
}

#[test]
fn every_truncation_of_a_good_module_is_handled() {
    let good = good();
    for len in 0..=good.len() {
        try_it(&good[..len]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn random_bytes_are_handled(tail in proptest::collection::vec(any::<u8>(), 0..200)) {
        let mut bytes = b"\0asm\x01\0\0\0".to_vec();
        bytes.extend(&tail);
        try_it(&bytes);
        try_it(&tail);
    }

    #[test]
    fn a_good_module_with_changed_bytes_is_handled(
        changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6)
    ) {
        let mut bytes = good();
        for (at, byte) in changes {
            let at = at.index(bytes.len());
            bytes[at] = byte;
        }
        try_it(&bytes);
    }
}
