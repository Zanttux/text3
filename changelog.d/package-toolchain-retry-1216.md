## Status
- #1216: A Package runner's temporary DNS failure while downloading Rust now gets two bounded retries. A persistent install failure still fails the job. The original macOS failure was in toolchain setup, before compilation; no product strings, locales, assets or dependencies changed.
