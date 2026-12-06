#!/usr/bin/env python3
"""Regenerate every derived Text³ brand raster from the SVG masters in
assets/brand (text3-mascot.svg, text3-lockup.svg, text3-document.svg).

Needs resvg on PATH (`cargo install resvg`, MPL-2.0) and, for the macOS
.icns, BMP and TIFF outputs, the macOS tools iconutil, sips and tiffutil.
No Python packages beyond the standard library.

Outputs:
  packaging/icons/text3-N.png            app icon on a plate (Windows, Linux, window)
  packaging/icons/text3.ico              Windows executable/installer icon
  packaging/icons/text3.icns             macOS app icon (white plate)
  packaging/icons/text3-document-N.png   document glyph
  packaging/icons/text3-document.icns    macOS document icon
  packaging/windows/wizard-*.bmp         Inno Setup wizard artwork
  packaging/windows/msix/Assets/*.png    Microsoft Store package logos
                                         (only these: --msix)
  packaging/macos/dmg-background.tiff    DMG window background (1x + 2x)
  assets/brand/about-lockup.png          About dialog artwork (embedded)
  assets/brand/text3-lockup-plate.svg    lockup on a white plate (dark surfaces)
  assets/brand/text3-lockup-mono.svg     one-colour lockup (ink on white)
  assets/brand/social-preview.png        GitHub social preview (1280x640)
  website/favicon-32.png, icon-192.png, apple-touch-icon.png

The app icon sits on a white rounded plate so it stays bold on dark
desktops, taskbars and panels (#321). Small sizes are hinted, not just
scaled: 16 to 28 px show the face only, without the small ink marks,
30 to 42 px the head with ear tufts, 48 px and up the bust; 30 to 48 px
draw the ink lines half a pixel heavier (docs/BRAND.md).

Usage: python3 scripts/make-icons.py
"""

import os
import re
import shutil
import struct
import zlib
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BRAND = os.path.join(ROOT, "assets", "brand")
ICONS = os.path.join(ROOT, "packaging", "icons")
WHITE, GRAY, BORDER = "#FFFFFF", "#F4F4F4", "#D4D4D4"
ARROW = "#9A9A9A"  # neutral; the DMG arrow must read on white
# The "Text³" wordmark inside the lockup (viewBox units), without the mascot.
WORDMARK = (795, 515, 690, 315)

# Regions of the mascot master (reference pixel coordinates), square.
HEAD = (228, 52, 520, 520)   # ears, tufts, face: app icon 30 to 42 px
FACE = (282, 150, 420, 420)  # ears without tuft tips, face: 16 to 28 px
BUST = (120, 52, 682, 682)   # head, paw and document top: app icon 48 px and up
# Largest app icon showing the face crop (title bar sizes up to 175 %,
# taskbar at 100 %); the head starts above it (#598).
FACE_MAX = 28
# Largest app icon drawn as a small icon: plate edge to edge, no bust
# (42 px is the taskbar at 175 %, #598).
SMALL = 42
# Ink colour of the mascot master. At 16 to FACE_MAX px the ink marks whose
# bounding box is under DETAIL x DETAIL master units (about 2 px or less)
# are left out: they came out as grey specks (three forehead stripes in
# the face crop, five body spots mostly outside it). DETAIL_MARKS is how many the master has; a retrace that
# changes it stops the script, so the rule can never drop the eyes (#321).
INK = "#221E13"
DETAIL = 50
DETAIL_MARKS = 8
# At 30 to 48 px each ink path gets a stroke of its own colour this many
# output pixels wide, so tufts, ear edges and outlines show as solid dark
# pixels rather than grey anti-aliasing (#321).
INK_WEIGHT = 0.5
# Sizes in text3.ico: each size Windows 11 asks for at 100 to 200 % scale
# (title bar, taskbar, Start, desktop), 175 % (28 px title bar, 42 px
# taskbar) and the taskbar at 250 and 300 % (60, 72 px). Without an exact
# size Windows stretches the nearest one, e.g. the 48 px bust on a 150 %
# taskbar (36 px) (#321, #598). The four sizes of #598 add 47 KB of
# bitmaps to the .ico and the executable (0.1 %), about 7 KB to the
# LZMA installer and 10 KB to the zip; Windows reads only the frame it
# asks for.
ICO_SIZES = (16, 20, 24, 28, 30, 32, 36, 40, 42, 48, 60, 64, 72, 128, 256)
# MSIX Square44x44Logo target sizes: the same Windows sizes up to 200 %,
# 60/72/80/96 for 250 to 300 % and 256 (scripts/check-windows-icon.py).
MSIX_TARGET_SIZES = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256)


def master(name):
    with open(os.path.join(BRAND, name), encoding="utf-8") as f:
        svg = f.read()
    vb = tuple(float(v) for v in re.search(r'viewBox="([^"]+)"', svg).group(1).split())
    body = svg[svg.index("<path"):svg.rindex("</svg>")]
    return vb, body


def is_detail(path):
    """True for an ink path smaller than DETAIL x DETAIL master units (the
    box of its points, control points included)."""
    if f'fill="{INK}"' not in path:
        return False
    d = re.search(r'\bd="([^"]*)"', path).group(1)
    if re.search(r"[^MCLZ0-9.\-\s,eE]", d):
        sys.exit(f"make-icons: unexpected path commands in the mascot master: {d[:40]}")
    nums = [float(v) for v in re.findall(r"-?\d*\.?\d+(?:[eE]-?\d+)?", d)]
    xs, ys = nums[0::2], nums[1::2]
    return max(xs) - min(xs) < DETAIL and max(ys) - min(ys) < DETAIL


def without_detail(art):
    """The art without its small ink marks (16 to FACE_MAX px)."""
    vb, body = art
    paths = re.findall(r"<path [^>]*/>", body)
    small = [p for p in paths if is_detail(p)]
    if len(small) != DETAIL_MARKS:
        sys.exit(f"make-icons: the mascot has {len(small)} ink marks under {DETAIL} units, "
                 f"expected {DETAIL_MARKS}; check what the 16 to {FACE_MAX} px icons leave out")
    for p in small:
        body = body.replace(p, "", 1)
    return vb, body


def heavier_ink(art, width):
    """The art with each ink path stroked in its own colour, `width` master
    units wide (30 to 48 px)."""
    vb, body = art
    return vb, body.replace(f'fill="{INK}"', f'fill="{INK}" stroke="{INK}" '
                            f'stroke-width="{width}" stroke-linejoin="round"')


def nested(art, x, y, w, h, view=None):
    vb, body = art
    vx, vy, vw, vh = view or vb
    return (f'<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="{vx} {vy} {vw} {vh}" '
            f'preserveAspectRatio="xMidYMid meet">{body}</svg>')


def doc(w, h, inner, defs=""):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}"><defs>{defs}</defs>{inner}</svg>\n')


def render(svg, out, tmp, width=None):
    src = os.path.join(tmp, "in.svg")
    with open(src, "w", encoding="utf-8") as f:
        f.write(svg)
    cmd = ["resvg", src, out]
    if width:
        cmd[1:1] = ["-w", str(width)]
    subprocess.run(cmd, check=True)


def app_icon(mascot, n):
    """App icon of n px (Windows, Linux, web): the mascot on a white rounded
    plate (#D4D4D4 rim) that fills the tile, so it stays bold on dark
    desktops and panels without recolouring the art (#321). Up to FACE_MAX
    (28) px show the face, up to SMALL (42) px the head; 48 px and up the
    bust (head, paw and document top), cut by the plate's lower edge. Up
    to FACE_MAX px leave out the small ink marks; from there to 48 px draw
    the ink INK_WEIGHT px heavier."""
    k = n / 256
    inset = 0 if n <= SMALL else max(1.0, 6 * k)
    s = n - 2 * inset
    rim = 1.0 if n <= 64 else 2 * k
    shape = (f'x="{inset + rim / 2}" y="{inset + rim / 2}" width="{s - rim}" '
             f'height="{s - rim}" rx="{s * (0.16 if n <= SMALL else 0.18)}"')
    pad = s * (0.05 if n <= SMALL else 0.06)
    view = FACE if n <= FACE_MAX else HEAD if n <= SMALL else BUST
    # The bust is pushed down by one padding so its cut lies under the plate edge.
    top = inset + pad * (1 if n <= SMALL else 2)
    drawn = s - 2 * pad
    if n <= FACE_MAX:
        mascot = without_detail(mascot)
    elif n <= 48:
        mascot = heavier_ink(mascot, view[2] / drawn * INK_WEIGHT)
    art = nested(mascot, inset + pad, top, drawn, drawn, view)
    return doc(n, n, f'<rect {shape} fill="{WHITE}"/><g clip-path="url(#plate)">{art}</g>'
               f'<rect {shape} fill="none" stroke="{BORDER}" stroke-width="{rim}"/>',
               f'<clipPath id="plate"><rect {shape}/></clipPath>')


def mac_icon(mascot, n):
    """macOS icon: white plate on Apple's grid (824/1024), mascot inside."""
    k = n / 1024
    x, s, rad = 100 * k, 824 * k, 185.4 * k
    stroke = max(1.0, 2 * k)
    plate = (f'<rect x="{x + stroke / 2}" y="{x + stroke / 2}" width="{s - stroke}" height="{s - stroke}" '
             f'rx="{rad}" fill="{WHITE}" stroke="{BORDER}" stroke-width="{stroke}"/>')
    if n <= 32:
        art = nested(mascot, x + s * 0.08, x + s * 0.08, s * 0.84, s * 0.84, FACE if n <= 16 else HEAD)
    else:
        art = nested(mascot, x + s / 8, x + s / 8, s * 0.75, s * 0.75)
    return doc(n, n, plate + art)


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
    blobs = []
    for n, p in pngs:
        data = open(p, "rb").read()
        blobs.append(data if n >= 256 else dib_icon(data))
    head = struct.pack("<HHH", 0, 1, len(pngs))
    offset = 6 + 16 * len(pngs)
    dirs = b""
    for (n, _), b in zip(pngs, blobs):
        dirs += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(b), offset)
        offset += len(b)
    with open(out, "wb") as f:
        f.write(head + dirs + b"".join(blobs))


def iconset(make, out, tmp, sizes=(16, 32, 128, 256, 512)):
    s = os.path.join(tmp, "x.iconset")
    shutil.rmtree(s, ignore_errors=True)
    os.makedirs(s)
    for n in sizes:
        render(make(n), os.path.join(s, f"icon_{n}x{n}.png"), tmp)
        render(make(2 * n), os.path.join(s, f"icon_{n}x{n}@2x.png"), tmp)
    subprocess.run(["iconutil", "-c", "icns", s, "-o", out], check=True)


def bmp(svg, out, tmp):
    """Render `svg` to a 24-bit, bottom-up BMP on white. Inno Setup draws
    the top-down 32-bit BMPs that sips writes (negative height) upside
    down (#167), so the file is written here row by row instead."""
    png = os.path.join(tmp, "b.png")
    raw = os.path.join(tmp, "b.bmp")
    render(svg, png, tmp)
    subprocess.run(["sips", "-s", "format", "bmp", png, "--out", raw],
                   check=True, stdout=subprocess.DEVNULL)
    data = open(raw, "rb").read()
    offset, = struct.unpack_from("<I", data, 10)
    hsize, w, h = struct.unpack_from("<Iii", data, 14)
    bpp, comp = struct.unpack_from("<HI", data, 28)
    if bpp != 32 or comp not in (0, 3):
        sys.exit(f"unexpected BMP from sips: {bpp} bpp, compression {comp}")
    masks = struct.unpack_from("<IIII", data, 54) if hsize >= 56 else (
        0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000)
    if comp == 0:
        masks = (0x00FF0000, 0x0000FF00, 0x000000FF, 0xFF000000)

    def chan(px, m):
        if not m:
            return 255
        shift = (m & -m).bit_length() - 1
        return (px & m) >> shift

    top_down = h < 0
    h = abs(h)
    rows = []
    for y in range(h):
        src = y if top_down else h - 1 - y
        row = bytearray()
        for x in range(w):
            px, = struct.unpack_from("<I", data, offset + 4 * (src * w + x))
            r, g, b, a = (chan(px, m) for m in masks)
            # Composite over white (sips keeps straight alpha).
            row += bytes((b * a + 255 * (255 - a)) // 255 for b in (b, g, r))
        row += b"\0" * ((4 - len(row) % 4) % 4)
        rows.append(bytes(row))
    pixels = b"".join(reversed(rows))  # bottom-up
    header = struct.pack("<2sIHHI", b"BM", 54 + len(pixels), 0, 0, 54)
    info = struct.pack("<IiiHHIIiiII", 40, w, h, 1, 24, 0, len(pixels), 2835, 2835, 0, 0)
    with open(out, "wb") as f:
        f.write(header + info + pixels)


def lockup_on(lockup, w, h, lw, x=None, y=None, bg=WHITE):
    vb = lockup[0]
    lh = lw * vb[3] / vb[2]
    x = (w - lw) / 2 if x is None else x
    y = (h - lh) / 2 if y is None else y
    back = f'<rect width="{w}" height="{h}" fill="{bg}"/>' if bg else ""
    return doc(w, h, back + nested(lockup, x, y, lw, lh))


def msix_assets(mascot, document, tmp):
    """Microsoft Store package logos (packaging/windows/msix/Assets): the
    plated app icon at each scale and target size Windows asks for;
    the small target sizes reuse the hinted crops. `altform-unplated`
    copies are what the taskbar and Start show without a tile plate, and
    `altform-lightunplated` the same on the light taskbar (Microsoft lists
    both; without them Windows may add a system plate)."""
    out = os.path.join(ROOT, "packaging", "windows", "msix", "Assets")
    os.makedirs(out, exist_ok=True)
    for name, base in (("Square44x44Logo", 44), ("Square150x150Logo", 150), ("StoreLogo", 50)):
        for scale in (100, 200):
            n = base * scale // 100
            render(app_icon(mascot, n), os.path.join(out, f"{name}.scale-{scale}.png"), tmp)
    for n in MSIX_TARGET_SIZES:
        plated = os.path.join(out, f"Square44x44Logo.targetsize-{n}.png")
        render(app_icon(mascot, n), plated, tmp)
        for form in ("unplated", "lightunplated"):
            shutil.copy(plated, os.path.join(out, f"Square44x44Logo.targetsize-{n}_altform-{form}.png"))
    for n in (16, 32, 48, 256):
        render(doc(n, n, nested(document, 0, 0, n, n)),
               os.path.join(out, f"DocumentLogo.targetsize-{n}.png"), tmp)
    render(doc(44, 44, nested(document, 0, 0, 44, 44)),
           os.path.join(out, "DocumentLogo.scale-100.png"), tmp)


def main():
    if not shutil.which("resvg"):
        sys.exit("resvg not found (cargo install resvg)")
    mascot = master("text3-mascot.svg")
    lockup = master("text3-lockup.svg")
    document = master("text3-document.svg")
    if "--msix" in sys.argv[1:]:
        with tempfile.TemporaryDirectory() as tmp:
            msix_assets(mascot, document, tmp)
        return
    mac = sys.platform == "darwin"
    with tempfile.TemporaryDirectory() as tmp:
        os.makedirs(ICONS, exist_ok=True)
        sizes = [16, 24, 32, 48, 64, 128, 256, 512, 1024]
        for n in sizes:
            render(app_icon(mascot, n), os.path.join(ICONS, f"text3-{n}.png"), tmp)
        # The in-between Windows sizes go only into the .ico: package.py
        # installs a fixed list of hicolor sizes from packaging/icons.
        ico = []
        for n in ICO_SIZES:
            png = os.path.join(ICONS if n in sizes else tmp, f"text3-{n}.png")
            if n not in sizes:
                render(app_icon(mascot, n), png, tmp)
            ico.append((n, png))
        write_ico(ico, os.path.join(ICONS, "text3.ico"))
        def document_icon(n):
            return doc(n, n, nested(document, 0, 0, n, n))
        for n in (16, 32, 48, 64, 128, 256):
            render(document_icon(n), os.path.join(ICONS, f"text3-document-{n}.png"), tmp)
        msix_assets(mascot, document, tmp)

        # Lockup variants (vector).
        vb = lockup[0]
        pad = vb[2] / 16
        pw, ph = vb[2] + 2 * pad, vb[3] + 2 * pad
        plate = doc(pw, ph, f'<rect width="{pw}" height="{ph}" rx="{pad}" fill="{WHITE}"/>'
                    + nested(lockup, pad, pad, vb[2], vb[3]))
        with open(os.path.join(BRAND, "text3-lockup-plate.svg"), "w", encoding="utf-8") as f:
            f.write(plate)
        ink = "#221E13"
        mono = re.sub(r'fill="#([0-9A-F]{6})"',
                      lambda m: 'fill="%s"' % (ink if m.group(1) in ("221E13", "6F811B") else WHITE),
                      open(os.path.join(BRAND, "text3-lockup.svg"), encoding="utf-8").read())
        mono = mono.replace("<title>Text³ lockup</title>", "<title>Text³ lockup, one colour</title>")
        with open(os.path.join(BRAND, "text3-lockup-mono.svg"), "w", encoding="utf-8") as f:
            f.write(mono)

        render(lockup_on(lockup, 640, 400, 640, 0, 0, bg=None).replace('height="400"', f'height="{640 * vb[3] / vb[2]:.0f}"').replace("0 0 640 400", f"0 0 640 {640 * vb[3] / vb[2]:.0f}"),
               os.path.join(BRAND, "about-lockup.png"), tmp)
        render(lockup_on(lockup, 1280, 640, 760), os.path.join(BRAND, "social-preview.png"), tmp)

        web = os.path.join(ROOT, "website")
        render(app_icon(mascot, 32), os.path.join(web, "favicon-32.png"), tmp)
        render(app_icon(mascot, 192), os.path.join(web, "icon-192.png"), tmp)
        render(doc(180, 180, f'<rect width="180" height="180" fill="{WHITE}"/>'
                   + nested(mascot, 18, 18, 144, 144)), os.path.join(web, "apple-touch-icon.png"), tmp)

        if not mac:
            print("not macOS: skipped .icns, BMP and TIFF outputs", file=sys.stderr)
            return 0
        iconset(lambda n: mac_icon(mascot, n), os.path.join(ICONS, "text3.icns"), tmp)
        iconset(document_icon, os.path.join(ICONS, "text3-document.icns"), tmp, (16, 32, 128))

        # Inno Setup wizard, laid out like the NSIS Modern UI installers
        # (Notepad++): a full-height panel on the Welcome and Finished pages
        # with the mascot above the wordmark, and the head in the top-right
        # corner of the inner pages. Neutral gray panel (docs/BRAND.md).
        win = os.path.join(ROOT, "packaging", "windows")
        for w, h, tag in ((164, 314, "100"), (328, 628, "200")):
            mw = w * 0.80
            mh = mw * mascot[0][3] / mascot[0][2]
            ww = w * 0.62
            wh = ww * WORDMARK[3] / WORDMARK[2]
            top = h * 0.24
            art = (f'<rect width="{w}" height="{h}" fill="{GRAY}"/>'
                   + nested(mascot, (w - mw) / 2, top, mw, mh)
                   + nested(lockup, (w - ww) / 2, top + mh + h * 0.04, ww, wh, WORDMARK))
            bmp(doc(w, h, art), os.path.join(win, f"wizard-image-{tag}.bmp"), tmp)
        for w, h, tag in ((55, 58, "100"), (110, 116, "200")):
            m = w * 0.04
            bmp(doc(w, h, f'<rect width="{w}" height="{h}" fill="{WHITE}"/>'
                    + nested(mascot, m, m, w - 2 * m, h - 2 * m, HEAD)),
                os.path.join(win, f"wizard-small-{tag}.bmp"), tmp)

        # DMG window, 660x400 content, in the same style as the Windows
        # wizard: a full-height gray panel on the left with the mascot above
        # the wordmark; on white, the app and the Applications link (placed
        # by scripts/package.py at x=330 and x=550, y=190) with an arrow
        # between them. No text, so the window needs no translation.
        one, two = os.path.join(tmp, "dmg.png"), os.path.join(tmp, "dmg@2x.png")
        pw, h = 220, 400
        mw = 170
        mh = mw * mascot[0][3] / mascot[0][2]
        ww = 128
        wh = ww * WORDMARK[3] / WORDMARK[2]
        top = (h - mh - 14 - wh) / 2
        panel = (f'<rect width="{pw}" height="{h}" fill="{GRAY}"/>'
                 f'<rect x="{pw}" width="1" height="{h}" fill="{BORDER}"/>'
                 + nested(mascot, (pw - mw) / 2, top, mw, mh)
                 + nested(lockup, (pw - ww) / 2, top + mh + 14, ww, wh, WORDMARK))
        arrow = (f'<g fill="none" stroke="{ARROW}" stroke-width="4" stroke-linecap="round" '
                 f'stroke-linejoin="round"><path d="M398 190 H480"/><path d="M464 173 L483 190 L464 207"/></g>')
        bg = doc(660, h, f'<rect width="660" height="{h}" fill="{WHITE}"/>' + panel + arrow)
        render(bg, one, tmp)
        render(bg, two, tmp, width=1320)
        subprocess.run(["tiffutil", "-cathidpicheck", one, two, "-out",
                        os.path.join(ROOT, "packaging", "macos", "dmg-background.tiff")],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print("done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
