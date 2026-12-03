#!/usr/bin/env python3
"""Check the Mac App Store listing texts in store/mas/ (#225).

Every interface language in locales/ has an App Store localization folder
(LOCALES below maps them), every folder has every file, and each text is
within App Store Connect's limits. Lengths are counted in Unicode code
points, as App Store Connect does. Screenshots (`<code>/screenshots/`,
optional per localization) are still 8-bit PNG files (not animated) of a
Mac App Store size, without an alpha channel, at most ten per
localization (#430). Standard library
only; runs in CI.

    python3 scripts/store/check_metadata.py
"""

import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
STORE = ROOT / "store/mas"

# Interface locale (locales/) -> App Store Connect localization code
# (developer.apple.com, "Managing metadata in your app by using locale
# shortcodes", checked 2026-11-28).
LOCALES = {
    "cs-CZ": "cs", "da-DK": "da", "de-DE": "de-DE", "el-GR": "el",
    "en-US": "en-US", "es-ES": "es-ES", "fi-FI": "fi", "fr-FR": "fr-FR",
    "hu-HU": "hu", "id-ID": "id", "it-IT": "it", "ja-JP": "ja",
    "ko-KR": "ko", "nb-NO": "no", "nl-NL": "nl-NL", "pl-PL": "pl",
    "pt-BR": "pt-BR", "pt-PT": "pt-PT", "ro-RO": "ro", "ru-RU": "ru",
    "sv-SE": "sv", "tr-TR": "tr", "uk-UA": "uk", "vi-VN": "vi",
    "zh-CN": "zh-Hans", "zh-TW": "zh-Hant",
}

# File -> maximum length
FILES = {
    "name.txt": 30,
    "subtitle.txt": 30,
    "description.txt": 4000,
    "keywords.txt": 100,
    "promotional_text.txt": 170,
    "release_notes.txt": 4000,
}

# Mac App Store screenshot sizes in pixels (16:10; App Store Connect Help,
# "Screenshot specifications", checked 2026-12-03) and the most per
# localization.
SHOT_SIZES = {(1280, 800), (1440, 900), (2560, 1600), (2880, 1800)}
SHOTS_MAX = 10


def png_info(data: bytes):
    """(width, height, bit depth, has alpha, animated) of a PNG, or None
    when it is not one. Alpha: a colour type with an alpha sample (4, 6)
    or a tRNS chunk; animated: an acTL chunk (APNG), which comes before
    the first IDAT."""
    if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR" or len(data) < 33:
        return None
    width, height, depth, colour = struct.unpack(">IIBB", data[16:26])
    alpha = colour in (4, 6)
    animated = False
    pos = 8
    while pos + 8 <= len(data):
        length, kind = struct.unpack(">I4s", data[pos:pos + 8])
        if kind == b"tRNS":
            alpha = True
        if kind == b"acTL":
            animated = True
        if kind in (b"IDAT", b"IEND"):
            break
        pos += 12 + length
    return width, height, depth, alpha, animated


def check_shots(d: Path) -> list:
    errors = []
    shots = d / "screenshots"
    if not shots.is_dir():
        return errors
    files = sorted(p for p in shots.iterdir() if not p.name.startswith("."))
    if len(files) > SHOTS_MAX:
        errors.append(f"{shots.relative_to(ROOT)}: {len(files)} screenshots, at most {SHOTS_MAX}")
    for f in files:
        rel = f.relative_to(ROOT)
        info = png_info(f.read_bytes()) if f.is_file() and f.suffix == ".png" else None
        if info is None:
            errors.append(f"{rel}: not a PNG file")
            continue
        width, height, depth, alpha, animated = info
        if (width, height) not in SHOT_SIZES:
            sizes = ", ".join(f"{w}×{h}" for w, h in sorted(SHOT_SIZES))
            errors.append(f"{rel}: {width}×{height} pixels, not a Mac App Store size ({sizes})")
        if depth != 8:
            errors.append(f"{rel}: {depth} bits per sample, want 8")
        if alpha:
            errors.append(f"{rel}: has an alpha channel (flatten it: scripts/screenshots/shoot.py --mas)")
        if animated:
            errors.append(f"{rel}: animated PNG, want a still image")
    return errors


def check() -> list:
    errors = []
    ui = sorted(p.name for p in (ROOT / "locales").iterdir() if p.is_dir())
    for loc in ui:
        if loc not in LOCALES:
            errors.append(f"locales/{loc}: no App Store localization mapped in {Path(__file__).name}")
    wanted = set(LOCALES.values())
    if STORE.is_dir():
        for d in sorted(p for p in STORE.iterdir() if p.is_dir()):
            if d.name not in wanted:
                errors.append(f"store/mas/{d.name}: not an expected App Store localization")
    for code in sorted(wanted):
        d = STORE / code
        errors += check_shots(d)
        for name, limit in FILES.items():
            f = d / name
            rel = f.relative_to(ROOT)
            if not f.is_file():
                errors.append(f"{rel}: missing")
                continue
            try:
                text = f.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                errors.append(f"{rel}: not UTF-8")
                continue
            text = text.rstrip("\n")
            if not text.strip():
                errors.append(f"{rel}: empty")
            if len(text) > limit:
                errors.append(f"{rel}: {len(text)} characters, limit {limit}")
            if name in ("name.txt", "subtitle.txt", "keywords.txt", "promotional_text.txt") and "\n" in text:
                errors.append(f"{rel}: must be one line")
            if name == "name.txt" and "Text³" not in text:
                errors.append(f"{rel}: the name must contain Text³")
            if name == "keywords.txt":
                words = text.split(",")
                if any(w != w.strip() for w in words):
                    errors.append(f"{rel}: no spaces around commas")
                if any(not w.strip() for w in words):
                    errors.append(f"{rel}: empty keyword")
                if len(set(w.lower() for w in words)) != len(words):
                    errors.append(f"{rel}: duplicate keyword")
    return errors


def main() -> int:
    errors = check()
    for e in errors:
        print(e, file=sys.stderr)
    if errors:
        return 1
    print(f"store metadata: {len(set(LOCALES.values()))} localizations OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
