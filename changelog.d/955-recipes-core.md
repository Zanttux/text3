### Added
- Recipes groundwork: a recipe file format (named, versioned chain of Smart Actions) with a strict validator and a runner that leaves your text untouched when a step fails. No menu yet; it arrives in the next slice.
## Status
- #955: crates/text3-tools/src/recipe.rs (parse, run, STEP_IDS registry, limits 32 steps / 64 KiB / 64 MiB), documented in docs/SMART_TOOLS.md. No UI, no new crate; JSON read with the existing json::tree. Fluent strings come with #956.
