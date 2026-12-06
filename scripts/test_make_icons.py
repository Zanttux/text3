#!/usr/bin/env python3
"""Tests of make-icons.py, the T³ mark generator (#725): python3 -m
unittest discover -s scripts -p 'test_*.py'. Only the SVG the script draws
and its .ico writer are inspected, so neither resvg nor the macOS tools
are needed."""

import importlib.util
import os
import plistlib
import struct
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


mi = load("make_icons", "make-icons.py")
check = load("check_windows_icon", "check-windows-icon.py")


def png(w, h, rgba):
    """An 8-bit RGBA PNG of one colour."""
    raw = b"".join(b"\0" + bytes(rgba) * w for _ in range(h))

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))


class Drawing(unittest.TestCase):
    def test_small_sizes_are_drawn_for_their_size(self):
        for n in (16, 20, 24):
            self.assertNotIn(mi.THREE_PATH, mi.tile(n), f"{n} px is the T alone")
            self.assertIn(mi.T_PATH, mi.tile(n), n)
        for n in (28, 30, 32, 36, 40, 42, 48):
            self.assertIn(mi.CANVAS_32, mi.tile(n), n)
            self.assertIn(mi.THREE_PATH, mi.tile(n), n)
        for n in (60, 64, 256):
            self.assertIn(mi.CANVAS, mi.tile(n), n)
            self.assertIn(mi.THREE_PATH, mi.tile(n), n)

    def test_every_drawing_is_well_formed(self):
        for name, text in mi.masters().items():
            ET.fromstring(text)
        for n in (16, 32, 256):
            ET.fromstring(mi.tile(n))
            ET.fromstring(mi.document(n))
        ET.fromstring(mi.icon("bleed"))

    def test_committed_masters_are_what_the_script_draws(self):
        """assets/brand is generated: a hand edit would be lost on the next run."""
        for name, text in mi.masters().items():
            with open(os.path.join(mi.BRAND, name), encoding="utf-8") as f:
                self.assertEqual(f.read(), text, name)
        with open(os.path.join(mi.ICONS, "text3.svg"), encoding="utf-8") as f:
            self.assertEqual(f.read(), mi.icon("tile"))

    def test_no_retired_artwork_is_left(self):
        for gone in ("text3-mascot.svg", "approved-reference.png", "drafts",
                     "text3-lockup-plate.svg", "text3-lockup-mono.svg"):
            self.assertFalse(os.path.exists(os.path.join(mi.BRAND, gone)), gone)


class Sizes(unittest.TestCase):
    def test_ico_sizes_cover_what_the_check_asks_for(self):
        self.assertTrue(set(check.SIZES) <= set(mi.ICO_SIZES))
        self.assertEqual(tuple(check.DOCUMENT_SIZES), mi.DOCUMENT_ICO_SIZES)
        self.assertEqual(tuple(check.MSIX_TARGET_SIZES), mi.MSIX_TARGET_SIZES)

    def test_linux_sizes_are_shipped(self):
        package = load("package", "package.py")
        self.assertEqual(package.LINUX_ICON_SIZES, mi.LINUX_SIZES)
        for n in mi.LINUX_SIZES:
            self.assertTrue(os.path.isfile(os.path.join(mi.ICONS, f"text3-{n}.png")), n)


class MacIcon(unittest.TestCase):
    def test_bundle_names_the_icon_that_assets_car_holds(self):
        """CFBundleIconName must name the icon actool compiled (--app-icon)."""
        with open(os.path.join(mi.MACOS, "Info.plist"), "rb") as f:
            # @VERSION@ placeholders are plain strings; the plist parses.
            plist = plistlib.load(f)
        self.assertEqual(plist["CFBundleIconName"], mi.APP_ICON_NAME)
        self.assertEqual(plist["CFBundleIconFile"], "text3")
        with open(os.path.join(mi.MACOS, "Assets.car"), "rb") as f:
            car = f.read()
        self.assertTrue(car.startswith(b"BOMStore"), "a compiled asset catalog")
        self.assertIn(mi.APP_ICON_NAME.encode(), car)
        self.assertTrue(os.path.isdir(os.path.join(mi.MACOS, "Text3.icon")))

    def test_bundle_script_ships_assets_car(self):
        with open(os.path.join(ROOT, "scripts", "macos-bundle.sh"), encoding="utf-8") as f:
            self.assertIn("packaging/macos/Assets.car", f.read())


class Ico(unittest.TestCase):
    def test_small_sizes_are_bitmaps_and_256_is_png(self):
        with tempfile.TemporaryDirectory() as tmp:
            pngs = []
            for n in (16, 256):
                p = os.path.join(tmp, f"{n}.png")
                with open(p, "wb") as f:
                    f.write(png(n, n, (229, 161, 59, 255)))
                pngs.append((n, p))
            out = os.path.join(tmp, "x.ico")
            mi.write_ico(pngs, out)
            with open(out, "rb") as f:
                images = check.ico_images(f.read())
        self.assertEqual([n for n, _ in images], [16, 256])
        self.assertEqual(check.image_problems(images, "x.ico", (16, 256)), [])
        self.assertEqual(images[0][1][:4], b"\x28\0\0\0")
        self.assertTrue(images[1][1].startswith(b"\x89PNG"))

    def test_dib_is_bottom_up_bgra_with_a_mask(self):
        dib = mi.dib_icon(png(2, 1, (10, 20, 30, 0)))
        w, h = struct.unpack_from("<ii", dib, 4)
        self.assertEqual((w, h), (2, 2))  # the height counts the AND mask
        self.assertEqual(dib[40:44], bytes((30, 20, 10, 0)))
        self.assertEqual(dib[48] & 0xC0, 0xC0, "transparent pixels are masked")


if __name__ == "__main__":
    unittest.main()
