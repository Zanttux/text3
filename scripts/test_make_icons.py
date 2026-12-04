#!/usr/bin/env python3
"""Tests of the small-size hinting in make-icons.py (#321): python3 -m
unittest discover -s scripts -p 'test_*.py'. Only the SVG that app_icon and
mac_icon build is inspected, so neither resvg nor the macOS tools are
needed."""

import importlib.util
import os
import re
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("make_icons", os.path.join(HERE, "make-icons.py"))
mi = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mi)

MASCOT = mi.master("text3-mascot.svg")
PATHS = re.findall(r"<path [^>]*/>", MASCOT[1])


def shapes(svg):
    """The `d` of every path in an icon SVG."""
    return re.findall(r'<path [^>]*\bd="([^"]*)"', svg)


def strokes(svg):
    """(fill, stroke, stroke-width) of every stroked path."""
    return [(re.search(r'fill="([^"]*)"', p).group(1), re.search(r'stroke="([^"]*)"', p).group(1),
             float(re.search(r'stroke-width="([^"]*)"', p).group(1)))
            for p in re.findall(r"<path [^>]*/>", svg) if "stroke=" in p]


class SmallMarks(unittest.TestCase):
    def test_master_has_the_expected_small_ink_marks(self):
        small = [p for p in PATHS if mi.is_detail(p)]
        self.assertEqual(len(small), mi.DETAIL_MARKS)
        for p in small:
            self.assertIn(f'fill="{mi.INK}"', p)

    def test_16_to_24_px_leave_out_only_the_small_marks(self):
        small = {re.search(r'd="([^"]*)"', p).group(1) for p in PATHS if mi.is_detail(p)}
        for n in (16, 20, 24, 28):
            drawn = shapes(mi.app_icon(MASCOT, n))
            self.assertFalse(small & set(drawn), n)
            self.assertEqual(len(drawn), len(PATHS) - mi.DETAIL_MARKS, n)
            self.assertEqual(strokes(mi.app_icon(MASCOT, n)), [], n)

    def test_retrace_with_other_count_stops(self):
        vb, body = MASCOT
        extra = (vb, body + f'<path d="M0 0 C1 1 2 2 3 3 Z" fill="{mi.INK}"/>')
        with self.assertRaises(SystemExit):
            mi.app_icon(extra, 16)


class HeavierInk(unittest.TestCase):
    def test_30_to_48_px_stroke_ink_half_a_pixel(self):
        ink = sum(f'fill="{mi.INK}"' in p for p in PATHS)
        for n in (30, 32, 36, 40, 42, 48):
            svg = mi.app_icon(MASCOT, n)
            self.assertEqual(len(shapes(svg)), len(PATHS), n)
            got = strokes(svg)
            self.assertEqual(len(got), ink, n)
            crop = (mi.HEAD if n <= mi.SMALL else mi.BUST)[2]
            drawn = float(re.search(r'<svg x="[^"]*" y="[^"]*" width="([^"]*)"', svg).group(1))
            for fill, stroke, width in got:
                self.assertEqual((fill, stroke), (mi.INK, mi.INK), n)
                self.assertAlmostEqual(width, crop / drawn * 0.5, places=6)
            self.assertIn('stroke-linejoin="round"', svg)

    def test_64_px_and_up_and_macos_are_drawn_as_is(self):
        for svg in [mi.app_icon(MASCOT, n) for n in (64, 128, 256, 1024)] + \
                   [mi.mac_icon(MASCOT, n) for n in (16, 32, 64, 1024)]:
            self.assertEqual(strokes(svg), [])
            self.assertEqual(len(shapes(svg)), len(PATHS))


class Bands(unittest.TestCase):
    def view(self, n):
        return tuple(float(v) for v in re.search(
            r'<svg x="[^"]*" y="[^"]*" width="[^"]*" height="[^"]*" viewBox="([^"]*)"',
            mi.app_icon(MASCOT, n)).group(1).split())

    def test_crops_per_size(self):
        """#598: 28 px (175 % title bar) shows the face, 42 px (175 %
        taskbar) the head, 48 px and up the bust."""
        for n, crop in ((16, mi.FACE), (24, mi.FACE), (28, mi.FACE), (30, mi.HEAD),
                        (40, mi.HEAD), (42, mi.HEAD), (48, mi.BUST), (60, mi.BUST), (72, mi.BUST)):
            self.assertEqual(self.view(n), tuple(map(float, crop)), n)

    def test_ico_has_every_size_the_check_wants(self):
        spec = importlib.util.spec_from_file_location(
            "check_windows_icon", os.path.join(HERE, "check-windows-icon.py"))
        check = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(check)
        self.assertLessEqual(set(check.SIZES), set(mi.ICO_SIZES))
        for n in (28, 42, 60, 72):
            self.assertIn(n, mi.ICO_SIZES)


if __name__ == "__main__":
    unittest.main()
