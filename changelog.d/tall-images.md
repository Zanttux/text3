### Markdown
- Preview: images taller or wider than 4096 pixels show at their full size
  again; a tall narrow image no longer appears at half width.

## Status
- #331 tall preview images (2026-12-01): `images::Rgba` carries the file's
  natural size through `fit`, `ImageView::Ready` passes it on and
  `preview::image_size` lays the image out from it instead of the
  (possibly downscaled) texture size. No new texture memory: the texture
  stays capped at 4096 px; an oversized image is shown slightly softer at
  its real size. Layout-only fix, no new UI, so no G1 review.
