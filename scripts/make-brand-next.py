#!/usr/bin/env python3
"""Generate the T³ brand mark (#721, #725) into assets/brand-next/.

The mark is drawn here in code (no traced artwork): an oblique ink T with cut
ends and a diagonal foot, and a flat-topped white superscript three, on a warm
ochre plate. Every SVG and raster in assets/brand-next/ comes from this file.

Needs resvg on PATH or in ~/.cargo/bin (`cargo install resvg`). On macOS it
also writes the .icns files with iconutil, renders the macOS 26 appearance
previews with Icon Composer's ictool when Xcode is installed, and outlines
the wordmark with scripts/outline-text.swift (Core Text) when the font is
present; otherwise it keeps the committed wordmark outlines.

Nothing here is wired into the app or packaging yet (#725).

Usage: python3 scripts/make-brand-next.py
"""

import importlib.util
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "brand-next")
APP_ID = "io.github.zanttux.text3"

# Colours (see tokens.json in OUT for roles and contrast).
INK = "#25251F"
WHITE = "#FFFFFF"
OCHRE = "#E5A13B"
PLATE = ("#F0B24E", "#D98F2A")        # light appearance, top to bottom
PLATE_DARK = ("#D2913A", "#A9671B")   # macOS dark appearance
PAGE_EDGE, PAGE_FOLD = "#D4D4D4", "#F4F4F4"

# The mark, in its drawing space. The T: trapezoid crossbar with cut ends,
# stem ending in a diagonal foot. The three: top bar, diagonal, one bowl.
T_PATH = "M226,282 H676 L640,398 H536 V722 L404,770 V398 H262 Z"
THREE_PATH = ("M706,236 H812 L752,316 C808,312 836,350 832,388 "
              "C828,436 778,456 732,450 C712,447 698,440 688,430")
THREE_WIDTH = 50
# Drawing space -> a 1024 canvas whose full extent is the plate (the Icon
# Composer canvas). Oblique by 9 degrees like the wordmark.
CANVAS = ("translate(512 512) scale(0.86) translate(-512 -512) translate(-14 6) "
          f"scale({1024 / 824:.6f}) translate(-100 -100) "
          "translate(-26 34) translate(512 512) scale(0.92) translate(-512 -512) "
          "translate(86 0) skewX(-9)")
# Small sizes: 32 px keeps the three, enlarged; 16 px is the T alone.
CANVAS_32 = ("translate(-64 44) translate(512 512) scale(1.16) translate(-512 -512) "
             "translate(86 0) skewX(-9)")
CANVAS_16 = ("translate(16 34) translate(512 512) scale(1.30) translate(-512 -512) "
             "translate(86 0) skewX(-9)")


def resvg_bin():
    for c in (shutil.which("resvg"), os.path.expanduser("~/.cargo/bin/resvg")):
        if c and os.path.exists(c):
            return c
    sys.exit("resvg not found (cargo install resvg)")


RESVG = resvg_bin()


def squircle(x, y, s, n=5.0, steps=192):
    """Continuous-corner plate (superellipse), Apple's icon shape."""
    c, r = x + s / 2, s / 2
    pts = []
    for i in range(steps):
        t = 2 * math.pi * i / steps
        ct, st = math.cos(t), math.sin(t)
        pts.append((c + r * math.copysign(abs(ct) ** (2 / n), ct),
                    y + r + r * math.copysign(abs(st) ** (2 / n), st)))
    return "M" + " L".join(f"{a:.1f} {b:.1f}" for a, b in pts) + " Z"


def t_shape(fill=INK, stroke_w=14):
    return (f'<path d="{T_PATH}" fill="{fill}" stroke="{fill}" stroke-width="{stroke_w}" '
            'stroke-linejoin="round"/>')


def three_shape(colour=WHITE, w=THREE_WIDTH):
    return (f'<path d="{THREE_PATH}" fill="none" stroke="{colour}" stroke-width="{w}" '
            'stroke-linecap="round" stroke-linejoin="round"/>')


def mark(size="full"):
    """T³ on the 1024 plate canvas."""
    if size == "16":
        return f'<g transform="{CANVAS_16}">{t_shape(stroke_w=22)}</g>'
    if size == "32":
        three = (f'<g transform="translate(700 236) scale(1.30) translate(-706 -236)">'
                 f'{three_shape(w=56)}</g>')
        return f'<g transform="{CANVAS_32}">{t_shape(stroke_w=18)}{three}</g>'
    return f'<g transform="{CANVAS}">{t_shape()}{three_shape()}</g>'


def svg(w, h, body, defs="", title=None):
    t = f"<title>{title}</title>" if title else ""
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}">{t}<defs>{defs}</defs>{body}</svg>\n')


def gradient(gid, top, bottom):
    return (f'<linearGradient id="{gid}" x1="0" y1="0" x2="0" y2="1">'
            f'<stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>')


def icon(kind="tile", size="full", plate=PLATE, title="Text³"):
    """kind 'apple': plate 824 at 100 on the 1024 grid with Apple's drop
    shadow (legacy .icns). kind 'tile': plate 928 at 48, no shadow (Windows,
    Linux, web, small sizes). kind 'bleed': full-bleed square (apple-touch,
    maskable web icon), the platform rounds it."""
    if kind == "apple":
        x, s = 100, 824
    elif kind == "tile":
        x, s = 48, 928
    else:
        x, s = 0, 1024
    shape = squircle(x, x, s) if kind != "bleed" else "M0 0 H1024 V1024 H0 Z"
    defs = gradient("plate", *plate)
    shadow = ""
    if kind == "apple":
        defs += ('<filter id="drop" x="-20%" y="-20%" width="140%" height="140%">'
                 '<feDropShadow dx="0" dy="10" stdDeviation="9" flood-color="#000" '
                 'flood-opacity="0.30"/></filter>')
        shadow = ' filter="url(#drop)"'
    body = f'<path d="{shape}" fill="url(#plate)"{shadow}/>'
    inner = mark(size)
    if kind == "bleed":
        # Keep the mark inside the 80 % safe zone of maskable icons.
        inner = f'<g transform="translate(512 512) scale(0.78) translate(-512 -512)">{inner}</g>'
    else:
        inner = f'<g transform="translate({x} {x}) scale({s / 1024:.6f})">{inner}</g>'
    body += inner
    if kind != "bleed":
        body += f'<path d="{shape}" fill="none" stroke="#000" stroke-opacity="0.10" stroke-width="2"/>'
    return svg(1024, 1024, body, defs, title)


def document_icon(size="full"):
    """File-type icon: white page with a fold and the tile mark in the middle."""
    page = ('M232,72 H640 L840,272 V900 a52,52 0 0 1 -52,52 H232 a52,52 0 0 1 -52,-52 '
            'V124 a52,52 0 0 1 52,-52 Z')
    fold = 'M640,72 V232 a40,40 0 0 0 40,40 H840 Z'
    defs = gradient("plate", *PLATE)
    x, s = (272, 476) if size == "full" else (232, 560)
    tile = squircle(48, 48, 928)
    inner = (f'<g transform="translate({x} {x + 100}) scale({s / 1024:.6f})">'
             f'<path d="{tile}" fill="url(#plate)"/>'
             f'<g transform="translate(48 48) scale({928 / 1024:.6f})">{mark("32" if size != "full" else "full")}</g></g>')
    stroke = 6 if size == "full" else 24
    body = (f'<path d="{page}" fill="{WHITE}" stroke="{PAGE_EDGE}" stroke-width="{stroke}"/>'
            f'<path d="{fold}" fill="{PAGE_FOLD}" stroke="{PAGE_EDGE}" stroke-width="{stroke}" '
            'stroke-linejoin="round"/>' + inner)
    return svg(1024, 1024, body, defs, "Text³ document")


def render(src_svg, out, w, tmp):
    p = os.path.join(tmp, "in.svg")
    with open(p, "w", encoding="utf-8") as f:
        f.write(src_svg)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    subprocess.run([RESVG, "-w", str(w), p, out], check=True)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def legacy_helpers():
    """write_ico() from scripts/make-icons.py (classic DIB entries below 256 px)."""
    spec = importlib.util.spec_from_file_location("make_icons", os.path.join(ROOT, "scripts", "make-icons.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def small_for(n):
    return "16" if n <= 24 else "32" if n <= 48 else "full"


def icon_composer(tmp):
    """macOS 26+ layered icon: background fill (with a dark specialisation),
    the T and the three as separate glass layers. In tinted and clear
    appearances the T turns white so it does not vanish."""
    base = os.path.join(OUT, "macos", "Text3.icon")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(os.path.join(base, "Assets"))
    write(os.path.join(base, "Assets", "T.svg"),
          svg(1024, 1024, f'<g transform="{CANVAS}">{t_shape()}</g>'))
    write(os.path.join(base, "Assets", "three.svg"),
          svg(1024, 1024, f'<g transform="{CANVAS}">{three_shape()}</g>'))

    def colour(h):
        h = h.lstrip("#")
        return "srgb:" + ",".join(f"{int(h[i:i + 2], 16) / 255:.5f}" for i in (0, 2, 4)) + ",1.00000"

    def fill(top, bottom):
        return {"linear-gradient": [colour(top), colour(bottom)],
                "orientation": {"start": {"x": 0.5, "y": 0}, "stop": {"x": 0.5, "y": 1}}}

    def layer(name, image, **extra):
        d = {"glass": True, "hidden": False, "image-name": image, "name": name, "opacity": 1,
             "position": {"scale": 1, "translation-in-points": [0, 0]}}
        d.update(extra)
        return d

    group = lambda name, layers: {"name": name, "layers": layers,
                                  "shadow": {"kind": "neutral", "opacity": 0.5},
                                  "translucency": {"enabled": False, "value": 0.5}}
    doc = {
        "fill-specializations": [{"value": fill(*PLATE)},
                                 {"appearance": "dark", "value": fill(*PLATE_DARK)}],
        "groups": [
            group("Superscript", [layer("three", "three.svg")]),
            group("T", [layer("T", "T.svg", **{"fill-specializations": [
                {"appearance": "tinted", "value": {"solid": colour(WHITE)}}]})]),
        ],
        "supported-platforms": {"squares": ["macOS"]},
    }
    write(os.path.join(base, "icon.json"), json.dumps(doc, indent=2) + "\n")

    ictool = "/Applications/Xcode.app/Contents/Applications/Icon Composer.app/Contents/Executables/ictool"
    if not os.path.exists(ictool):
        print("Icon Composer not found: skipped appearance previews", file=sys.stderr)
        return
    prev = os.path.join(OUT, "macos", "appearances")
    os.makedirs(prev, exist_ok=True)
    for r in ("Default", "Dark", "TintedLight", "TintedDark", "ClearLight", "ClearDark"):
        subprocess.run([ictool, base, "--export-image", "--output-file", os.path.join(prev, f"{r}.png"),
                        "--platform", "macOS", "--rendition", r, "--width", "256", "--height", "256",
                        "--scale", "2", "--tint-color", "0.08", "--tint-strength", "0.75"],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def iconset(make, out, tmp, sizes=(16, 32, 128, 256, 512)):
    s = os.path.join(tmp, "x.iconset")
    shutil.rmtree(s, ignore_errors=True)
    os.makedirs(s)
    for n in sizes:
        for px, name in ((n, f"icon_{n}x{n}.png"), (2 * n, f"icon_{n}x{n}@2x.png")):
            render(make(px), os.path.join(s, name), px, tmp)
    subprocess.run(["iconutil", "-c", "icns", s, "-o", out], check=True)


def wordmark():
    """Outlined 'Text' (Montserrat ExtraBold Italic, SIL OFL 1.1) plus the
    drawn three, so the lockup needs no font. Returns (path, advance) at a
    200-unit font size, or the committed copy when the font is missing."""
    cache = os.path.join(OUT, "svg", ".wordmark-outline.txt")
    font = os.path.expanduser("~/Library/Fonts/Montserrat-ExtraBoldItalic.otf")
    if sys.platform == "darwin" and os.path.exists(font) and shutil.which("swift"):
        res = subprocess.run(["swift", os.path.join(ROOT, "scripts", "outline-text.swift"), font, "200", "Text"],
                             check=True, capture_output=True, text=True)
        adv, path = res.stdout.strip().split("\n", 1)
        write(cache, f"{adv}\n{path}\n")
    with open(cache, encoding="utf-8") as f:
        adv, path = f.read().strip().split("\n", 1)
    return path, float(adv)


def lockup(word_fill=INK):
    """Hero lockup: the app icon, then the wordmark with an ochre three.
    word_fill: INK on light backgrounds, #F4F4F4 on dark ones."""
    path, adv = wordmark()
    h = 300
    k = 1.1                      # wordmark scale; cap height about 154 px
    x0, base = 356, 222
    three = (f'<g transform="translate({adv + 34:.1f} -150) scale(0.42) skewX(-9) translate(-688 -236)">'
             f'{three_shape(colour=PLATE[1], w=56)}</g>')
    word = f'<g transform="translate({x0} {base}) scale({k})"><path d="{path}" fill="{word_fill}"/>{three}</g>'
    w = int(x0 + (adv + 116) * k + 24)
    tile = squircle(48, 48, 928)
    ic = (f'<g transform="scale({h / 1024:.6f})"><path d="{tile}" fill="url(#plate)"/>'
          f'<g transform="translate(48 48) scale({928 / 1024:.6f})">{mark()}</g></g>')
    return svg(w, h, ic + word, gradient("plate", *PLATE), "Text³")


def main():
    helpers = legacy_helpers()
    with tempfile.TemporaryDirectory() as tmp:
        # Vector masters.
        masters = {
            "text3-icon.svg": icon("apple", title="Text³"),
            "text3-icon-tile.svg": icon("tile", title="Text³"),
            "text3-icon-32.svg": icon("tile", "32", title="Text³ (32 px)"),
            "text3-icon-16.svg": icon("tile", "16", title="Text³ (16 px)"),
            "text3-icon-dark.svg": icon("apple", plate=PLATE_DARK, title="Text³ (dark appearance)"),
            "text3-document.svg": document_icon(),
            "text3-document-small.svg": document_icon("small"),
            "text3-lockup.svg": lockup(),
            "text3-lockup-dark.svg": lockup("#F4F4F4"),
        }
        for name, s in masters.items():
            write(os.path.join(OUT, "svg", name), s)

        # macOS 26 Icon Composer source + appearance previews.
        icon_composer(tmp)

        # Windows: .ico (16-256) and MSIX logos.
        win = os.path.join(OUT, "windows")
        ico_sizes = [16, 20, 24, 32, 40, 48, 64, 96, 256]
        pngs = []
        for n in ico_sizes:
            p = os.path.join(tmp, f"ico-{n}.png")
            render(icon("tile", small_for(n)), p, n, tmp)
            pngs.append((n, p))
        os.makedirs(win, exist_ok=True)
        helpers.write_ico(pngs, os.path.join(win, "text3.ico"))
        doc_pngs = []
        for n in (16, 32, 48, 256):
            p = os.path.join(tmp, f"doc-{n}.png")
            render(document_icon("small" if n <= 48 else "full"), p, n, tmp)
            doc_pngs.append((n, p))
        helpers.write_ico(doc_pngs, os.path.join(win, "text3-document.ico"))
        msix = os.path.join(win, "msix")
        for name, base in (("Square44x44Logo", 44), ("Square150x150Logo", 150), ("StoreLogo", 50)):
            for scale in (100, 200):
                n = base * scale // 100
                render(icon("tile", small_for(n)), os.path.join(msix, f"{name}.scale-{scale}.png"), n, tmp)
        for n in (16, 24, 32, 48, 256):
            for suffix in ("", "_altform-unplated"):
                render(icon("tile", small_for(n)),
                       os.path.join(msix, f"Square44x44Logo.targetsize-{n}{suffix}.png"), n, tmp)
            render(document_icon("small" if n <= 48 else "full"),
                   os.path.join(msix, f"DocumentLogo.targetsize-{n}.png"), n, tmp)
        render(document_icon("small"), os.path.join(msix, "DocumentLogo.scale-100.png"), 44, tmp)

        # Linux hicolor PNGs and the scalable SVG.
        lin = os.path.join(OUT, "linux", "hicolor")
        for n in (16, 22, 24, 32, 48, 64, 128, 256, 512):
            render(icon("tile", small_for(n)), os.path.join(lin, f"{n}x{n}", "apps", f"{APP_ID}.png"), n, tmp)
        write(os.path.join(lin, "scalable", "apps", f"{APP_ID}.svg"), icon("tile"))
        for n in (16, 32, 48, 64, 128, 256):
            render(document_icon("small" if n <= 48 else "full"),
                   os.path.join(lin, f"{n}x{n}", "mimetypes", f"{APP_ID}-document.png"), n, tmp)

        # Website.
        web = os.path.join(OUT, "web")
        write(os.path.join(web, "favicon.svg"), icon("tile", "32"))
        for n in (16, 32):
            render(icon("tile", small_for(n)), os.path.join(web, f"favicon-{n}.png"), n, tmp)
        fav = []
        for n in (16, 32, 48):
            p = os.path.join(tmp, f"fav-{n}.png")
            render(icon("tile", small_for(n)), p, n, tmp)
            fav.append((n, p))
        helpers.write_ico(fav, os.path.join(web, "favicon.ico"))
        render(icon("bleed"), os.path.join(web, "apple-touch-icon.png"), 180, tmp)
        render(icon("tile"), os.path.join(web, "icon-192.png"), 192, tmp)
        render(icon("tile"), os.path.join(web, "icon-512.png"), 512, tmp)
        render(icon("bleed"), os.path.join(web, "icon-512-maskable.png"), 512, tmp)
        shutil.copy(os.path.join(OUT, "svg", "text3-lockup.svg"), os.path.join(web, "lockup.svg"))
        shutil.copy(os.path.join(OUT, "svg", "text3-lockup-dark.svg"), os.path.join(web, "lockup-dark.svg"))
        render(lockup(), os.path.join(web, "lockup.png"), 1200, tmp)

        # macOS legacy .icns (macOS 11-15 and the fallback on 26+).
        if sys.platform == "darwin":
            mac = os.path.join(OUT, "macos")

            def mac_icon(px):
                return icon("tile", small_for(px)) if px <= 32 else icon("apple")
            iconset(mac_icon, os.path.join(mac, "text3.icns"), tmp)

            def mac_doc(px):
                return document_icon("small" if px <= 64 else "full")
            iconset(mac_doc, os.path.join(mac, "text3-document.icns"), tmp, (16, 32, 128, 256))
        else:
            print("not macOS: skipped .icns", file=sys.stderr)
    print("done")


if __name__ == "__main__":
    main()
