### Security
- serde_json 1.0.154 → 1.0.157: fixes RUSTSEC-2026-0649 (RawValue from a map skipped JSON validation) and RUSTSEC-2026-0650 (deeply nested input could overflow the stack).

## Status
- Dependencies: serde_json 1.0.157 for RUSTSEC-2026-0649 and -0650 (Cargo.lock only, no advisory ignores).
