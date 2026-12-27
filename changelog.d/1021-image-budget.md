### Security
- Markdown preview: three images are decoded at a time, and decoded images
  are kept within a memory limit. Images out of view are dropped first and
  decoded again when you scroll back.
## Status
- #1021: the preview decodes three images at a time, 768 MB kept at most.
