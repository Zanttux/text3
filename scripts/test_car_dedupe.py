#!/usr/bin/env python3
"""Tests of car_dedupe.py and the committed packaging/macos/Assets.car (#731):
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import os
import struct
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import car_dedupe  # noqa: E402

CAR = os.path.join(os.path.dirname(HERE), "packaging", "macos", "Assets.car")


class CommittedCatalog(unittest.TestCase):
    def setUp(self):
        with open(CAR, "rb") as f:
            self.data = f.read()

    def test_no_duplicate_bitmap_is_left(self):
        again, removed = car_dedupe.dedupe(self.data)
        self.assertEqual(removed, 0)
        self.assertEqual(again, self.data)

    def test_the_catalog_stays_small(self):
        # Two flattened 1024 px bitmaps were 1.7 MB; one is about 1.0 MB.
        self.assertLess(len(self.data), 1_200_000)

    def test_size_list_and_header_match_the_renditions(self):
        _ver, _n, _io, _il, _vo, _vl, blocks, vars_ = car_dedupe.parse(self.data)
        blk = lambda i: self.data[blocks[i][0]:blocks[i][0] + blocks[i][1]]
        tree = blk(vars_["RENDITIONS"])
        _, _, root, _, paths, _ = struct.unpack(">4sIIIII", tree[:24])
        node = blk(root)
        count = struct.unpack(">H", node[2:4])[0]
        self.assertEqual(count, paths)
        self.assertEqual(struct.unpack("<I", blk(vars_["CARHEADER"])[16:20])[0], count)
        sizes = []
        for i in range(count):
            val = struct.unpack(">I", node[12 + 8 * i:16 + 8 * i])[0]
            c = blk(val)
            at = c.find(b"SISM")
            if c[:4] == b"ISTC" and at > 0:
                n = struct.unpack("<I", c[at + 8:at + 12])[0]
                self.assertEqual(struct.unpack("<I", c[180:184])[0], 12 + 12 * n)
                sizes = [struct.unpack("<I", c[at + 12 + 12 * r:at + 16 + 12 * r])[0] for r in range(n)]
        self.assertEqual(sizes, [16, 32, 64, 128, 256, 512])


if __name__ == "__main__":
    unittest.main()
