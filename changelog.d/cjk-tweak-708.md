### Fixed
- Korean beside Japanese text (and Chinese or Japanese in a Korean interface) is drawn the same size and on the same line as the interface's own CJK text, in the preview and on paper.

## Status
- Fallback CJK faces are sized and lowered to the first CJK face's ideographs (#708): `fonts::cjk_fallback_tweak` reads both faces' metrics and an ideograph's ink (skrifa, already built for egui) and gives egui's `FontTweak` scale and offset (Korean after Japanese: ×1.084, offset 0.009; Japanese or Chinese after Korean: ×0.923, offset 0.407); print draws those runs at that size and offset.
- #709 review: the first CJK face is measured once per font install (`fonts::cjk_metrics`), not once per fallback face.
