### Changed
- The editor comparison tool stops with an error when Text³ is missing, instead of skipping it. On macOS it takes the `Text³.app` bundle (or the `text3` binary inside it) and says which path it expects.

## Status
- Editor comparison tool (#807, tool part): a missing Text³ is a hard error ("not measuring without it"); other editors may still be skipped. On macOS `--text3` accepts `Text³.app` or `Text³.app/Contents/MacOS/text3`; the bare `target/release/text3` gives a message naming `scripts/macos-bundle.sh release`. BENCHMARKS.md says how to build the bundle for a run. The macOS re-run of #807 is not done.
