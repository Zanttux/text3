#!/usr/bin/env python3
"""Render Text³'s 1280 × 640 social card without rebuilding other brand assets.

Original Text³ composition, written by Codex for the owner's 2026-12-09
visibility request; MPL-2.0. Uses our committed lockup and existing resvg
renderer. The caption uses an installed system font; no font is bundled.
Run: python3 scripts/make-social-preview.py
"""

import importlib.util
from pathlib import Path
import tempfile


def main():
    script = Path(__file__).resolve().with_name("make-icons.py")
    spec = importlib.util.spec_from_file_location("text3_icons", script)
    icons = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(icons)
    brand = Path(icons.BRAND)
    lockup = (brand / "text3-lockup.svg").read_text(encoding="utf-8")
    output = brand / "social-preview.png"
    with tempfile.TemporaryDirectory(prefix="text3-social-") as temporary:
        icons.Renderer(temporary)(icons.social_preview(lockup), str(output), 1280)
    if output.stat().st_size >= 1_000_000:
        raise SystemExit("Social preview exceeds the 1 MB budget")
    print(f"Rendered {output}: {output.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
