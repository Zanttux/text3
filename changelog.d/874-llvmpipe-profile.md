### Changed

- A test now guards that, without a GPU, a typed key redraws only a small part of the window; what a key and a Page Down still cost is recorded in docs/BENCHMARKS.md (#874).

## Status

- #874 stays open: typing and Page Down ranks in the Linux VM are unchanged. Next step needs the Linux VM: skip presenting unchanged frames (needs the Expose event) and measure it.
