#!/usr/bin/env python3
"""Check the Mac App Store listing texts in store/mas/ (#225) and the
Microsoft Store listing texts in store/msstore/ (#410).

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
MS_STORE = ROOT / "store/msstore"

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


# Microsoft Store listing (store/msstore/<language>/). Partner Center limits,
# counted in Unicode code points. Source: Microsoft Learn, "Add and edit Store
# listing info" (windows/apps/publish/publish-your-app/pwa/add-and-edit-store-listing-info,
# fetched 2026-12-25): Description 10,000 characters; What's new 1,500;
# Product features up to 20 of at most 200 characters each; Short description
# 1,000 (only the first 270 show in some views). Search terms: 7 terms and
# 21 words in all (the MSI/EXE page says 40 characters a term; the repository's
# 7 x 30 draft from #406 is kept, as it is the stricter). Copyright and
# product name limits are not in the fetched page: 200 characters is used for
# both (conservative; not verified in Partner Center).
MS_LIMITS = {
    "name.txt": 200,
    "short_description.txt": 1000,
    "description.txt": 10000,
    "whats_new.txt": 1500,
    "copyright.txt": 200,
}
MS_FEATURES_MAX, MS_FEATURE_LEN = 20, 200
MS_TERMS_MAX, MS_TERM_LEN, MS_TERM_WORDS = 7, 30, 21
MS_SHORT_SHOWN = 270
# Screenshots: PNG, 1366x768 to 3840x2160, at most 10 per language (#406).
MS_SHOT_MIN, MS_SHOT_MAX, MS_SHOTS_MAX = (1366, 768), (3840, 2160), 10
# Captions, one per screenshot in file name order, and the lines shown in the
# trailer (#1076). Microsoft Learn, "App screenshots, images, and trailers",
# fetched 2026-12-28: a caption has at most 200 characters. The trailer
# line limit is ours: longer lines do not fit the caption band.
MS_CAPTION_LEN, MS_TRAILER_LINES, MS_TRAILER_LEN = 200, 9, 60
MS_FILES = list(MS_LIMITS) + ["features.txt", "search_terms.txt", "captions.txt", "trailer.txt"]
# Listing art shared by all languages (scripts/make-icons.py --store).
MS_ART = {"hero.png": (3840, 2160), "tile.png": (300, 300)}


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


def read_text(f: Path, errors: list):
    rel = f.relative_to(ROOT) if f.is_relative_to(ROOT) else f
    if not f.is_file():
        errors.append(f"{rel}: missing")
        return None
    try:
        return f.read_text(encoding="utf-8").rstrip("\n")
    except UnicodeDecodeError:
        errors.append(f"{rel}: not UTF-8")
        return None


def check_msstore(store: Path = None) -> list:
    """Errors for the Microsoft Store listing texts. Languages present
    (store/msstore/<language>/) each need every file; en-US is required."""
    store = MS_STORE if store is None else store
    errors = []
    langs = sorted(p for p in store.iterdir() if p.is_dir() and p.name != "art") if store.is_dir() else []
    if "en-US" not in [p.name for p in langs]:
        errors.append(f"{store}: the en-US listing is required")
    for f in sorted((store / "art").iterdir()) if (store / "art").is_dir() else []:
        info = png_info(f.read_bytes()) if f.is_file() else None
        if f.name in MS_ART and (info is None or info[:2] != MS_ART[f.name] or info[4]):
            errors.append(f"{f}: want a still PNG of {MS_ART[f.name][0]}×{MS_ART[f.name][1]} pixels")
    for d in langs:
        for name in MS_FILES:
            text = read_text(d / name, errors)
            if text is None:
                continue
            rel = (d / name).relative_to(ROOT) if (d / name).is_relative_to(ROOT) else d / name
            if not text.strip():
                errors.append(f"{rel}: empty")
                continue
            if name in MS_LIMITS and len(text) > MS_LIMITS[name]:
                errors.append(f"{rel}: {len(text)} characters, limit {MS_LIMITS[name]}")
            if name in ("name.txt", "copyright.txt", "short_description.txt") and "\n" in text:
                errors.append(f"{rel}: must be one line")
            if name == "name.txt" and "Text³" not in text:
                errors.append(f"{rel}: the name must contain Text³")
            if name == "short_description.txt" and len(text) > MS_SHORT_SHOWN:
                errors.append(f"{rel}: {len(text)} characters; only the first {MS_SHORT_SHOWN} show in some views")
            if name in ("features.txt", "search_terms.txt"):
                lines = text.split("\n")
                if any(not l.strip() for l in lines):
                    errors.append(f"{rel}: empty line")
                if any(l != l.strip() for l in lines):
                    errors.append(f"{rel}: no spaces around entries")
                if any(l.lstrip().startswith(("-", "*", "•")) for l in lines):
                    errors.append(f"{rel}: no bullets (the Store adds them)")
                if len({l.lower() for l in lines}) != len(lines):
                    errors.append(f"{rel}: duplicate entry")
            if name == "features.txt":
                if len(lines) > MS_FEATURES_MAX:
                    errors.append(f"{rel}: {len(lines)} features, at most {MS_FEATURES_MAX}")
                for l in lines:
                    if len(l) > MS_FEATURE_LEN:
                        errors.append(f"{rel}: a feature has {len(l)} characters, limit {MS_FEATURE_LEN}: {l[:30]}…")
            if name in ("captions.txt", "trailer.txt"):
                lines = text.split("\n")
                if any(not l.strip() or l != l.strip() for l in lines):
                    errors.append(f"{rel}: empty line or spaces around a line")
                limit = MS_CAPTION_LEN if name == "captions.txt" else MS_TRAILER_LEN
                for l in lines:
                    if len(l) > limit:
                        errors.append(f"{rel}: a line has {len(l)} characters, limit {limit}: {l[:30]}…")
                if name == "captions.txt" and len(lines) > MS_SHOTS_MAX:
                    errors.append(f"{rel}: {len(lines)} captions, at most {MS_SHOTS_MAX}")
                if name == "trailer.txt" and len(lines) != MS_TRAILER_LINES:
                    errors.append(f"{rel}: {len(lines)} lines, want {MS_TRAILER_LINES}")
            if name == "search_terms.txt":
                if len(lines) > MS_TERMS_MAX:
                    errors.append(f"{rel}: {len(lines)} search terms, at most {MS_TERMS_MAX}")
                for l in lines:
                    if len(l) > MS_TERM_LEN:
                        errors.append(f"{rel}: search term over {MS_TERM_LEN} characters: {l}")
                if sum(len(l.split()) for l in lines) > MS_TERM_WORDS:
                    errors.append(f"{rel}: more than {MS_TERM_WORDS} words in all search terms")
        shots = d / "screenshots"
        if shots.is_dir():
            files = sorted(p for p in shots.iterdir() if not p.name.startswith("."))
            if len(files) > MS_SHOTS_MAX:
                errors.append(f"{shots}: {len(files)} screenshots, at most {MS_SHOTS_MAX}")
            for f in files:
                info = png_info(f.read_bytes()) if f.is_file() and f.suffix == ".png" else None
                if info is None:
                    errors.append(f"{f}: not a PNG file")
                    continue
                w, h = info[0], info[1]
                if not (MS_SHOT_MIN[0] <= w <= MS_SHOT_MAX[0] and MS_SHOT_MIN[1] <= h <= MS_SHOT_MAX[1]):
                    errors.append(f"{f}: {w}×{h} pixels, want between 1366×768 and 3840×2160")
                if info[4]:
                    errors.append(f"{f}: animated PNG, want a still image")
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
    errors = check() + check_msstore()
    for e in errors:
        print(e, file=sys.stderr)
    if errors:
        return 1
    print(f"store metadata: {len(set(LOCALES.values()))} localizations OK, Microsoft Store listing OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
