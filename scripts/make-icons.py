#!/usr/bin/env python3
"""Regenerate every Text³ brand file: the T³ mark (#721, #725, D49).

The mark is drawn here in code (no traced artwork): an oblique ink T with
cut ends and a diagonal foot, and a flat-topped white superscript three, on
a warm ochre plate. The wordmark "Text" is an outline of Montserrat
ExtraBold Italic (SIL OFL 1.1), kept in assets/brand/.wordmark-outline.txt
so the font is never needed or shipped. docs/BRAND.md has the rules.

Needs resvg on PATH or in ~/.cargo/bin (`cargo install resvg`, MPL-2.0).
On macOS it also writes the .icns files (iconutil) and the DMG background
(tiffutil), compiles the macOS 26 icon into
Assets.car (Xcode 26 or later: actool; stops if that fails) and renders its appearance previews
(Icon Composer's ictool); with the font installed it outlines the wordmark
again (scripts/outline-text.swift). No Python packages beyond the
standard library.

Outputs:
  assets/brand/text3-*.svg               vector masters (icon, small sizes,
                                         dark plate, document, lockups)
  assets/brand/about-lockup(-dark).png   About dialog artwork, light and dark (embedded)
  assets/brand/social-preview.png        GitHub social preview (1280x640)
  assets/brand/macos-appearances/*.png   macOS 26 renditions (previews)
  packaging/icons/text3-N.png, text3.svg app icon tile (Linux hicolor, window)
  packaging/icons/text3.ico              Windows program and installer icon
  packaging/icons/text3-document.ico     Windows file icon (second resource)
  packaging/icons/text3.icns             CFBundleIconFile fallback (Assets.car wins)
  packaging/icons/text3-document.icns    macOS document icon
  packaging/macos/Text3.icon/            macOS 26 Icon Composer source
  packaging/macos/Assets.car             ... compiled (CFBundleIconName Text3; layered
                                         on macOS 26, flattened images before)
  packaging/macos/dmg-background.tiff    DMG window background (1x + 2x)
  packaging/windows/wizard-*.bmp         Inno Setup wizard artwork
  packaging/windows/msix/Assets/*.png    Microsoft Store package logos
                                         (only these: --msix)
  store/msstore/art/hero.png, tile.png   Microsoft Store listing art (#1076)
                                         (only these: --store)
  website/favicon.svg, favicon.ico (16, 32, 48 px), apple-touch-icon.png,
  icon-192.png, icon-512.png, icon-512-maskable.png

Small sizes are drawn, not only scaled: up to 24 px the T alone (the three
was a white smudge), up to 48 px the T with a larger, heavier three.

Usage: python3 scripts/make-icons.py [--msix | --store]
"""

import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BRAND = os.path.join(ROOT, "assets", "brand")
ICONS = os.path.join(ROOT, "packaging", "icons")
MACOS = os.path.join(ROOT, "packaging", "macos")
WINDOWS = os.path.join(ROOT, "packaging", "windows")
WEB = os.path.join(ROOT, "website")
STORE_ART = os.path.join(ROOT, "store", "msstore", "art")
APP_ID = "io.github.zanttux.text3"
# The icon's name in Assets.car: CFBundleIconName in packaging/macos/Info.plist.
APP_ICON_NAME = "Text3"

# Colours (assets/brand/tokens.json has their roles and contrast).
INK = "#25251F"
WHITE = "#FFFFFF"
GRAY, BORDER = "#F4F4F4", "#D4D4D4"
ARROW = "#9A9A9A"  # neutral; the DMG arrow must read on white
PLATE = ("#F0B24E", "#D98F2A")        # light appearance, top to bottom
PLATE_DARK = ("#D2913A", "#A9671B")   # macOS dark appearance
PAGE_EDGE, PAGE_FOLD = BORDER, GRAY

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

# Sizes in text3.ico: each size Windows 11 asks for at 100 to 200 % scale
# (title bar, taskbar, Start, desktop), 175 % (28 px title bar, 42 px
# taskbar) and the taskbar at 250 and 300 % (60, 72 px). Without an exact
# size Windows stretches the nearest one (#321, #598); Windows reads only
# the frame it asks for. scripts/check-windows-icon.py checks them.
ICO_SIZES = (16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 128, 256)
DOCUMENT_ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
# MSIX Square44x44Logo target sizes: the same Windows sizes up to 200 %,
# 60/72/80/96 for 250 to 300 % and 256 (scripts/check-windows-icon.py).
MSIX_TARGET_SIZES = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256)
# Linux hicolor sizes installed by scripts/package.py (plus scalable/).
LINUX_SIZES = (16, 22, 24, 32, 48, 64, 128, 256, 512)


def resvg_bin():
    for c in (shutil.which("resvg"), os.path.expanduser("~/.cargo/bin/resvg")):
        if c and os.path.exists(c):
            return c
    sys.exit("resvg not found (cargo install resvg)")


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


def small_for(n):
    """Which drawing an n px icon uses: the T alone, the larger three, or full."""
    return "16" if n <= 24 else "32" if n <= 48 else "full"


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


def tile(n):
    """The app icon tile drawn for n px."""
    return icon("tile", small_for(n))


def document_icon(size="full"):
    """File-type icon: white page with a fold and the tile mark in the middle."""
    page = ('M232,72 H640 L840,272 V900 a52,52 0 0 1 -52,52 H232 a52,52 0 0 1 -52,-52 '
            'V124 a52,52 0 0 1 52,-52 Z')
    fold = 'M640,72 V232 a40,40 0 0 0 40,40 H840 Z'
    defs = gradient("plate", *PLATE)
    x, s = (272, 476) if size == "full" else (232, 560)
    plate = squircle(48, 48, 928)
    inner = (f'<g transform="translate({x} {x + 100}) scale({s / 1024:.6f})">'
             f'<path d="{plate}" fill="url(#plate)"/>'
             f'<g transform="translate(48 48) scale({928 / 1024:.6f})">{mark("32" if size != "full" else "full")}</g></g>')
    stroke = 6 if size == "full" else 24
    body = (f'<path d="{page}" fill="{WHITE}" stroke="{PAGE_EDGE}" stroke-width="{stroke}"/>'
            f'<path d="{fold}" fill="{PAGE_FOLD}" stroke="{PAGE_EDGE}" stroke-width="{stroke}" '
            'stroke-linejoin="round"/>' + inner)
    return svg(1024, 1024, body, defs, "Text³ document")


def document_tiny():
    """File icon up to 24 px: the page itself in the ochre plate gradient,
    a white fold and the ink T alone (no inner tile, no three), so it
    still reads as a page and as Text³ where the full drawing is a speck."""
    page = ('M232,72 H640 L840,272 V900 a52,52 0 0 1 -52,52 H232 a52,52 0 0 1 -52,-52 '
            'V124 a52,52 0 0 1 52,-52 Z')
    fold = 'M640,72 V232 a40,40 0 0 0 40,40 H840 Z'
    # The page (180..840 x 72..952) scaled to fill the height.
    k = 1000 / 880
    fit = f"translate(512 512) scale({k:.6f}) translate(-510 -512)"
    # The 16 px T drawing, about 70 % of the page width, below the fold.
    t = f'<g transform="translate(512 560) scale(0.80) translate(-512 -512)">{mark("16")}</g>'
    body = (f'<g transform="{fit}"><path d="{page}" fill="url(#plate)"/>'
            f'<path d="{fold}" fill="{WHITE}" stroke="{PAGE_EDGE}" stroke-width="40" '
            f'stroke-linejoin="round"/>{t}</g>')
    return svg(1024, 1024, body, gradient("plate", *PLATE), "Text³ document")


def document(n):
    """The file icon drawn for n px."""
    if n <= 24:
        return document_tiny()
    return document_icon("small" if n <= 64 else "full")


def wordmark(refresh=True):
    """Outlined 'Text' (Montserrat ExtraBold Italic, SIL OFL 1.1). Returns
    (path, advance) at a 200-unit font size. With the font installed on
    macOS the outline is made again; otherwise (and in the tests) the
    committed copy is used."""
    cache = os.path.join(BRAND, ".wordmark-outline.txt")
    font = os.path.expanduser("~/Library/Fonts/Montserrat-ExtraBoldItalic.otf")
    if refresh and sys.platform == "darwin" and os.path.exists(font) and shutil.which("swift"):
        res = subprocess.run(["swift", os.path.join(ROOT, "scripts", "outline-text.swift"), font, "200", "Text"],
                             check=True, capture_output=True, text=True)
        adv, path = res.stdout.strip().split("\n", 1)
        write(cache, f"{adv}\n{path}\n")
    with open(cache, encoding="utf-8") as f:
        adv, path = f.read().strip().split("\n", 1)
    return path, float(adv)


# Lockup geometry: icon 300 px high, wordmark from x = WORD_X on baseline
# WORD_BASE at scale WORD_SCALE (cap height about 154 px).
LOCKUP_H, WORD_X, WORD_BASE, WORD_SCALE = 300, 356, 222, 1.1


def lockup(word_fill=INK, refresh=False):
    """Lockup: the app icon, then the wordmark with an ochre three.
    word_fill: INK on light backgrounds, #F4F4F4 on dark ones."""
    path, adv = wordmark(refresh)
    three = (f'<g transform="translate({adv + 34:.1f} -150) scale(0.42) skewX(-9) translate(-688 -236)">'
             f'{three_shape(colour=PLATE[1], w=56)}</g>')
    word = (f'<g transform="translate({WORD_X} {WORD_BASE}) scale({WORD_SCALE})">'
            f'<path d="{path}" fill="{word_fill}"/>{three}</g>')
    w = int(WORD_X + (adv + 116) * WORD_SCALE + 24)
    plate = squircle(48, 48, 928)
    ic = (f'<g transform="scale({LOCKUP_H / 1024:.6f})"><path d="{plate}" fill="url(#plate)"/>'
          f'<g transform="translate(48 48) scale({928 / 1024:.6f})">{mark()}</g></g>')
    return svg(w, LOCKUP_H, ic + word, gradient("plate", *PLATE), "Text³")


def masters(refresh=False):
    """The vector masters in assets/brand, by file name."""
    return {
        "text3-icon.svg": icon("apple", title="Text³"),
        "text3-icon-tile.svg": icon("tile", title="Text³"),
        "text3-icon-32.svg": icon("tile", "32", title="Text³ (32 px)"),
        "text3-icon-16.svg": icon("tile", "16", title="Text³ (16 px)"),
        "text3-icon-dark.svg": icon("apple", plate=PLATE_DARK, title="Text³ (dark appearance)"),
        "text3-document.svg": document_icon(),
        "text3-document-small.svg": document_icon("small"),
        "text3-document-16.svg": document_tiny(),
        "text3-lockup.svg": lockup(refresh=refresh),
        "text3-lockup-dark.svg": lockup("#F4F4F4"),
    }


def view_box(text):
    w = float(text.split('width="', 1)[1].split('"', 1)[0])
    h = float(text.split('height="', 1)[1].split('"', 1)[0])
    return w, h


def inner(text):
    """The defs and body of an SVG from this file, to nest in another."""
    return text[text.index("<defs>"):text.rindex("</svg>")]


def nested(text, x, y, w, h, view=None):
    vw, vh = view_box(text)
    vx, vy, vw, vh = view or (0, 0, vw, vh)
    return (f'<svg x="{x:.2f}" y="{y:.2f}" width="{w:.2f}" height="{h:.2f}" '
            f'viewBox="{vx} {vy} {vw} {vh}" preserveAspectRatio="xMidYMid meet">{inner(text)}</svg>')


def word_view(text):
    """The wordmark's box inside a lockup SVG (without the icon)."""
    w = view_box(text)[0]
    return (WORD_X - 20, 40, w - WORD_X + 20, 220)


def social_preview(lock):
    """Owner's 2026-12-09 social card; original layout, existing mark intact."""
    lw, lh = view_box(lock)
    width = 760
    return svg(1280, 640,
               '<rect width="1280" height="640" fill="#F4F4F4"/>'
               + nested(lock, (1280 - width) / 2, 176, width, width * lh / lw)
               + '<text x="640" y="456" text-anchor="middle" '
               'font-family="Arial, sans-serif" font-size="40" fill="#333333">'
               'Light, fast, native text editor</text>', title="Text³")


def readme_banner(lock):
    """The top of the README (#1099): the lockup unchanged on neutral gray,
    beside an ochre field with an abstract page of text: the lines and
    caret of an editor, not a second mark."""
    lw, lh = view_box(lock)
    w, h, split, word = 1760, 480, 1130, 700
    rows = [(0, 250, 0), (44, 330, 1), (44, 190, 0), (88, 300, 0), (88, 210, 1), (44, 270, 0), (0, 160, 0)]
    page = []
    for i, (indent, length, light) in enumerate(rows):
        x, y = split + 120 + indent, 72 + i * 50
        page.append(f'<rect x="{split + 56}" y="{y}" width="26" height="16" rx="8" fill="{INK}" opacity=".35"/>'
                    f'<rect x="{x}" y="{y}" width="{length}" height="16" rx="8" '
                    f'fill="{WHITE if light else INK}"/>')
    caret = f'<rect x="{split + 120 + 160 + 14}" y="{72 + 6 * 50 - 11}" width="6" height="38" fill="{INK}"/>'
    return svg(w, h, f'<g clip-path="url(#card)"><rect width="{w}" height="{h}" fill="#F4F4F4"/>'
               f'<path d="M{split + 40} 0H{w}V{h}H{split - 40}Z" fill="{PLATE[1]}"/>'
               + "".join(page) + caret + "</g>"
               + nested(lock, 84, 84, word, word * lh / lw)
               + '<g font-family="Arial, sans-serif" font-size="34" fill="#333333">'
               '<text x="96" y="352">Native, open-source text editor</text>'
               '<text x="96" y="398">for everyday text, code and Markdown</text></g>',
               f'<clipPath id="card"><rect width="{w}" height="{h}" rx="24"/></clipPath>', title="Text³")


class Renderer:
    def __init__(self, tmp):
        self.tmp, self.bin = tmp, resvg_bin()

    def __call__(self, text, out, w):
        p = os.path.join(self.tmp, "in.svg")
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        subprocess.run([self.bin, "-w", str(w), p, out], check=True)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def png_rgba(data):
    """Pixels of an 8-bit RGBA, non-interlaced PNG (what resvg writes), as
    rows of bytes, top row first."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos, idat = 8, b""
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h, depth, colour, _, _, interlace = struct.unpack(">IIBBBBB", body)
            assert (depth, colour, interlace) == (8, 6, 0), "need 8-bit RGBA"
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw, stride, rows, prev = zlib.decompress(idat), w * 4, [], bytearray(w * 4)
    for y in range(h):
        f = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - 4] if i >= 4 else 0
            b = prev[i]
            c = prev[i - 4] if i >= 4 else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if pa <= pb and pa <= pc else b if pb <= pc else c
                line[i] = (line[i] + pr) & 255
        rows.append(bytes(line))
        prev = line
    return w, h, rows


def dib_icon(png):
    """A classic icon image (32-bit BGRA DIB plus AND mask). Sizes below
    256 px are stored this way: the Inno Setup wizard's window and taskbar
    button showed no icon with PNG-compressed small sizes (#313)."""
    w, h, rows = png_rgba(png)
    head = struct.pack("<IiiHHIIiiII", 40, w, h * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    xor = b"".join(bytes(px for i in range(0, w * 4, 4)
                         for px in (r[i + 2], r[i + 1], r[i], r[i + 3]))
                   for r in reversed(rows))
    mask_stride = (w + 31) // 32 * 4
    mask = b""
    for r in reversed(rows):
        bits = bytearray(mask_stride)
        for x in range(w):
            if r[x * 4 + 3] == 0:
                bits[x // 8] |= 0x80 >> (x % 8)
        mask += bytes(bits)
    return head + xor + mask


def write_ico(pngs, out):
    """pngs: [(size, path)] -> an .ico, PNG-compressed only at 256 px."""
    blobs = []
    for n, p in pngs:
        with open(p, "rb") as f:
            data = f.read()
        blobs.append(data if n >= 256 else dib_icon(data))
    head = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    dirs = b""
    for (n, _), b in zip(pngs, blobs):
        dirs += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(b), offset)
        offset += len(b)
    with open(out, "wb") as f:
        f.write(head + dirs + b"".join(blobs))


def iconset(render, make, out, tmp, sizes=(16, 32, 128, 256, 512)):
    s = os.path.join(tmp, "x.iconset")
    shutil.rmtree(s, ignore_errors=True)
    os.makedirs(s)
    for n in sizes:
        for px, name in ((n, f"icon_{n}x{n}.png"), (2 * n, f"icon_{n}x{n}@2x.png")):
            render(make(px), os.path.join(s, name), px)
    subprocess.run(["iconutil", "-c", "icns", s, "-o", out], check=True)


def bmp(render, text, out, tmp):
    """Render `text` to a 24-bit, bottom-up BMP on white. Inno Setup draws
    the top-down 32-bit BMPs that sips writes (negative height) upside
    down (#167), so the file is written here row by row instead."""
    png = os.path.join(tmp, "b.png")
    render(text, png, int(view_box(text)[0]))
    with open(png, "rb") as f:
        w, h, rows = png_rgba(f.read())
    out_rows = []
    for r in rows:
        row = bytearray()
        for x in range(w):
            red, green, blue, a = r[4 * x:4 * x + 4]
            # Composite over white.
            row += bytes((c * a + 255 * (255 - a)) // 255 for c in (blue, green, red))
        row += b"\0" * ((4 - len(row) % 4) % 4)
        out_rows.append(bytes(row))
    pixels = b"".join(reversed(out_rows))  # bottom-up
    header = struct.pack("<2sIHHI", b"BM", 54 + len(pixels), 0, 0, 54)
    info = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(pixels), 2835, 2835, 0, 0)
    with open(out, "wb") as f:
        f.write(header + info + pixels)


def msix_assets(render, tmp):
    """Microsoft Store package logos (packaging/windows/msix/Assets): the
    tile at each scale and target size Windows asks for. `altform-unplated`
    copies are what the taskbar and Start show without a tile plate, and
    `altform-lightunplated` the same on the light taskbar (Microsoft lists
    both; without them Windows may add a system plate). The tile brings
    its own ochre plate, so all three are the same image."""
    out = os.path.join(WINDOWS, "msix", "Assets")
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(out)
    for name, base in (("Square44x44Logo", 44), ("Square150x150Logo", 150), ("StoreLogo", 50)):
        for scale in (100, 200):
            n = base * scale // 100
            render(tile(n), os.path.join(out, f"{name}.scale-{scale}.png"), n)
    for n in MSIX_TARGET_SIZES:
        plated = os.path.join(out, f"Square44x44Logo.targetsize-{n}.png")
        render(tile(n), plated, n)
        for form in ("unplated", "lightunplated"):
            shutil.copy(plated, os.path.join(out, f"Square44x44Logo.targetsize-{n}_altform-{form}.png"))
    for n in (16, 24, 32, 48, 256):
        render(document(n), os.path.join(out, f"DocumentLogo.targetsize-{n}.png"), n)
    render(document(44), os.path.join(out, "DocumentLogo.scale-100.png"), 44)


def store_hero():
    """Microsoft Store 16:9 super hero art (#1076): the icon tile on the
    app's dark canvas. No title or text, as Microsoft asks; the tile sits
    above the band where the Store lays its gradient and text."""
    return svg(3840, 2160, '<rect width="3840" height="2160" fill="#1A1A1A"/>'
               + nested(icon("tile"), 1478, 458, 884, 884), title="Text³")


def store_art(render):
    render(store_hero(), os.path.join(STORE_ART, "hero.png"), 3840)
    render(tile(300), os.path.join(STORE_ART, "tile.png"), 300)


def icon_composer(tmp):
    """macOS 26+ layered icon: background fill (with a dark specialisation),
    the T and the three as separate glass layers. In tinted and clear
    appearances the T turns white so it does not vanish. Compiled into
    Assets.car with actool when Xcode 26 or later is installed."""
    base = os.path.join(MACOS, "Text3.icon")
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

    def group(name, layers):
        return {"name": name, "layers": layers,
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

    if sys.platform != "darwin":
        return
    car = os.path.join(tmp, "car")
    os.makedirs(car)
    res = subprocess.run(["xcrun", "actool", base, "--compile", car, "--platform", "macosx",
                          "--minimum-deployment-target", "11.0", "--app-icon", APP_ICON_NAME,
                          "--output-partial-info-plist", os.path.join(tmp, "partial.plist")],
                         capture_output=True, text=True)
    if res.returncode != 0 or not os.path.exists(os.path.join(car, "Assets.car")):
        # A stale Assets.car would ship an icon that no longer matches.
        sys.exit("actool (Xcode 26 or later) failed: Assets.car not updated\n" + res.stdout + res.stderr)
    # actool stores the 1024 px image twice (512 pt @2x and 1024 pt @1x, #731).
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import car_dedupe
    with open(os.path.join(car, "Assets.car"), "rb") as f:
        data, dropped = car_dedupe.dedupe(f.read())
    with open(os.path.join(MACOS, "Assets.car"), "wb") as f:
        f.write(data)
    print(f"Assets.car: {len(data)} bytes ({dropped} duplicate bitmap(s) dropped)")

    ictool = "/Applications/Xcode.app/Contents/Applications/Icon Composer.app/Contents/Executables/ictool"
    if not os.path.exists(ictool):
        print("Icon Composer not found: skipped appearance previews", file=sys.stderr)
        return
    prev = os.path.join(BRAND, "macos-appearances")
    os.makedirs(prev, exist_ok=True)
    for r in ("Default", "Dark", "TintedLight", "TintedDark", "ClearLight", "ClearDark"):
        subprocess.run([ictool, base, "--export-image", "--output-file", os.path.join(prev, f"{r}.png"),
                        "--platform", "macOS", "--rendition", r, "--width", "256", "--height", "256",
                        "--scale", "2", "--tint-color", "0.08", "--tint-strength", "0.75"],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def main():
    mac = sys.platform == "darwin"
    with tempfile.TemporaryDirectory() as tmp:
        render = Renderer(tmp)
        if "--msix" in sys.argv[1:]:
            msix_assets(render, tmp)
            return 0
        if "--store" in sys.argv[1:]:
            store_art(render)
            return 0
        m = masters(refresh=True)
        for name, text in m.items():
            write(os.path.join(BRAND, name), text)
        lock = m["text3-lockup.svg"]
        lw, lh = view_box(lock)

        # App icon tiles: Linux hicolor and the window icon.
        os.makedirs(ICONS, exist_ok=True)
        for n in LINUX_SIZES:
            render(tile(n), os.path.join(ICONS, f"text3-{n}.png"), n)
        write(os.path.join(ICONS, "text3.svg"), icon("tile"))

        # Windows: program icon, file icon, Store logos.
        ico = []
        for n in ICO_SIZES:
            p = os.path.join(tmp, f"ico-{n}.png")
            render(tile(n), p, n)
            ico.append((n, p))
        write_ico(ico, os.path.join(ICONS, "text3.ico"))
        doc_ico = []
        for n in DOCUMENT_ICO_SIZES:
            p = os.path.join(tmp, f"doc-{n}.png")
            render(document(n), p, n)
            doc_ico.append((n, p))
        write_ico(doc_ico, os.path.join(ICONS, "text3-document.ico"))
        msix_assets(render, tmp)
        store_art(render)

        # macOS 26 icon.
        icon_composer(tmp)

        # About dialog (640 px wide, shown at 280 pt; transparent, the
        # dark lockup for dark themes) and social preview.
        render(lock, os.path.join(BRAND, "about-lockup.png"), 640)
        render(m["text3-lockup-dark.svg"], os.path.join(BRAND, "about-lockup-dark.png"), 640)
        render(social_preview(lock),
               os.path.join(BRAND, "social-preview.png"), 1280)
        render(readme_banner(lock), os.path.join(BRAND, "readme-banner.png"), 1760)

        # Website icons.
        write(os.path.join(WEB, "favicon.svg"), icon("tile", "32"))
        fav = []
        for n in (16, 32, 48):
            p = os.path.join(tmp, f"fav-{n}.png")
            render(tile(n), p, n)
            fav.append((n, p))
        write_ico(fav, os.path.join(WEB, "favicon.ico"))
        render(icon("bleed"), os.path.join(WEB, "apple-touch-icon.png"), 180)
        render(icon("tile"), os.path.join(WEB, "icon-192.png"), 192)
        render(icon("tile"), os.path.join(WEB, "icon-512.png"), 512)
        render(icon("bleed"), os.path.join(WEB, "icon-512-maskable.png"), 512)

        # Inno Setup wizard, laid out like the NSIS Modern UI installers: a
        # full-height gray panel on the Welcome and Finished pages with the
        # icon above the wordmark, the icon alone in the top-right corner
        # of the inner pages. Neutral gray panel (docs/BRAND.md).
        wv = word_view(lock)
        for w, h, tag in ((164, 314, "100"), (328, 628, "200")):
            iw = w * 0.56
            ww = w * 0.66
            wh = ww * wv[3] / wv[2]
            top = h * 0.24
            art = (f'<rect width="{w}" height="{h}" fill="{GRAY}"/>'
                   + nested(tile(int(iw)), (w - iw) / 2, top, iw, iw)
                   + nested(lock, (w - ww) / 2, top + iw + h * 0.03, ww, wh, wv))
            bmp(render, svg(w, h, art), os.path.join(WINDOWS, f"wizard-image-{tag}.bmp"), tmp)
        for w, h, tag in ((55, 58, "100"), (110, 116, "200")):
            s = w * 0.92
            art = (f'<rect width="{w}" height="{h}" fill="{WHITE}"/>'
                   + nested(tile(int(s)), (w - s) / 2, (h - s) / 2, s, s))
            bmp(render, svg(w, h, art), os.path.join(WINDOWS, f"wizard-small-{tag}.bmp"), tmp)

        if not mac:
            print("not macOS: skipped .icns, Assets.car and the DMG background", file=sys.stderr)
            return 0
        iconset(render, lambda px: tile(px) if px <= 32 else icon("apple"),
                os.path.join(ICONS, "text3.icns"), tmp)
        iconset(render, document, os.path.join(ICONS, "text3-document.icns"), tmp, (16, 32, 128, 256))

        # DMG window, 660x400 content, in the same style as the Windows
        # wizard: a full-height gray panel on the left with the icon above
        # the wordmark; on white, the app and the Applications link (placed
        # by scripts/package.py at x=330 and x=550, y=190) with an arrow
        # between them. No text, so the window needs no translation.
        one, two = os.path.join(tmp, "dmg.png"), os.path.join(tmp, "dmg@2x.png")
        pw, h = 220, 400
        iw, ww = 112, 140
        wh = ww * wv[3] / wv[2]
        top = (h - iw - 16 - wh) / 2
        panel = (f'<rect width="{pw}" height="{h}" fill="{GRAY}"/>'
                 f'<rect x="{pw}" width="1" height="{h}" fill="{BORDER}"/>'
                 + nested(tile(256), (pw - iw) / 2, top, iw, iw)
                 + nested(lock, (pw - ww) / 2, top + iw + 16, ww, wh, wv))
        arrow = (f'<g fill="none" stroke="{ARROW}" stroke-width="4" stroke-linecap="round" '
                 f'stroke-linejoin="round"><path d="M398 190 H480"/><path d="M464 173 L483 190 L464 207"/></g>')
        bg = svg(660, h, f'<rect width="660" height="{h}" fill="{WHITE}"/>' + panel + arrow)
        render(bg, one, 660)
        render(bg, two, 1320)
        subprocess.run(["tiffutil", "-cathidpicheck", one, two, "-out",
                        os.path.join(MACOS, "dmg-background.tiff")],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print("done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
