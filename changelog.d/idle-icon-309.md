### Performance
- Linux: Text³ keeps its window icon at 128 px instead of 256 px, which
  uses 192 KiB less memory and decodes faster at start-up. It looks the
  same.

## Status
- #309 (slice): the Linux window icon is decoded from
  packaging/icons/text3-128.png instead of the 256 px file; Windows'
  fallback and the bare macOS binary keep 256 px (G1 designer review:
  high-DPI Alt+Tab and the magnified Dock want 256). Each platform embeds
  only the PNG it decodes. Measured headlessly (G2, Apple M5, image
  0.25.10, counting allocator, 21 decodes): pixels kept 262,144 → 65,536 B,
  decode peak 660 → 277 KiB, decode 344 → 97 µs median, before the first
  frame. No GUI or VM runs. New test: the window icon decodes at its
  platform's size. No UI strings, no new crates. #309 stays open: the
  Windows target (≤ 58 MiB) waits on #327 (owner's PC) and #292.
