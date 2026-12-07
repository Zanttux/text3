#!/usr/bin/env python3
"""Tests of editors.py's content-area comparison (#750): python3 -m
unittest discover -s scripts/bench -p 'test_*.py'. No editor is started;
on macOS the helper is compiled and checks its comparison on images."""

import itertools
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import editors


class Summary(unittest.TestCase):
    def test_whole_window_comparison_kept_apart(self):
        runs = [{"window_ms": 100, "latency_ms": [10, 20], "missed": 1,
                 "full_latency_ms": [10, 30], "full_missed": 2},
                {"window_ms": 110, "latency_ms": [30], "missed": 0,
                 "full_latency_ms": [40, 50], "full_missed": 0}]
        s = editors.summarize("keys", runs)
        self.assertEqual((s["latency_ms_median"], s["keys"], s["missed"]), (20, 3, 1))
        self.assertEqual((s["full_latency_ms_median"], s["full_missed"]), (35, 2))

    def test_without_whole_window_comparison(self):
        s = editors.summarize("keys", [{"window_ms": 100, "latency_ms": [10], "missed": 0}])
        self.assertNotIn("full_latency_ms_median", s)


class MacLatencies(unittest.TestCase):
    def test_title_bar_rows_passed_and_comparison_recorded(self):
        mac = editors.Mac.__new__(editors.Mac)  # no helper process
        mac.top = 32
        reply = {"latency_ms": [15.0], "missed": 0, "noise": 0, "top": 32, "masked": 9000,
                 "content_bytes": 2_672_000, "hit_bytes": [640], "final_bytes": [700],
                 "first_latency_ms": [15.0], "mask_skipped": 0,
                 "full_latency_ms": [], "full_missed": 0, "full_late": 1, "full_noise": 8632}
        with mock.patch.object(editors.Mac, "call", return_value=reply) as call:
            self.assertEqual(mac.latencies((0, 40, 1000, 700, 77), "m", 40), ([15.0], 0, 0))
        call.assert_called_once_with("keys 77 m 40 32")
        self.assertEqual(mac.extra, {k: v for k, v in reply.items()
                                     if k not in ("latency_ms", "missed", "noise")})


class ContentArea(unittest.TestCase):
    """X11 and Win32 (#750): bytes that changed while the window was idle
    are left out, the largest idle change is the noise floor, and a key's
    response is the first image with at least half of its settled change;
    the old whole-grab comparison is kept beside it."""

    def test_idle_mask_and_noise(self):
        a = bytes(16)
        flicker = bytes([0] * 14 + [1, 1])   # changes while idle
        typed = bytes([0, 9, 9] + [0] * 13)  # the response
        both = bytes([0, 9, 9] + [0] * 12 + [3])
        fake = mock.Mock()
        fake.grab.side_effect = [flicker, a] * 200
        with mock.patch.object(editors, "now", side_effect=[0.0] + [0.1] * 3 + [9.0]):
            mask, noise = editors.idle_mask(fake, None, [a])
        self.assertEqual(noise, 2)
        keep = ((1 << 128) - 1) ^ mask
        self.assertEqual(editors.masked_diff(a, both, keep), 2)
        self.assertEqual(editors.masked_diff(a, flicker, keep), 0)
        self.assertEqual(editors.masked_diff(a, typed, keep), 2)
        self.assertEqual(editors.diff_bytes(a, both), 3)

    def test_response_rule(self):
        # A caret-sized first frame, then the redraw: the redraw counts.
        seen = [(1.0, 300, 300), (2.0, 9000, 9100), (3.0, 9600, 9700)]
        self.assertEqual(editors.response(seen, 100, 1000), (2.0, 9000, 9600, 1.0, 2.0))
        # A partial redraw under half of the settled change does not count.
        seen = [(1.0, 800, 800), (5.0, 500_000, 500_000)]
        self.assertEqual(editors.response(seen, 600, 600)[0], 5.0)
        # Nothing over the limit: no hit.
        self.assertEqual(editors.response([(1.0, 40, 40)], 48, 48)[0], None)
        self.assertEqual(editors.response([], 48, 48), (None, 0, 0, None, None))

    def run_keys(self, frames, idle_noise, full_noise=1, count=1, size=64):
        idle, flick = bytes(size), bytes([0] * (size - 1) + [5])
        be = mock.Mock()
        be.grab.side_effect = frames
        with mock.patch.object(editors, "settle_screen", return_value=(full_noise, [idle, flick])), \
                mock.patch.object(editors, "idle_mask",
                                  return_value=(editors.changed(idle, flick), idle_noise)), \
                mock.patch.object(editors, "wait_still", return_value=idle), \
                mock.patch.object(editors, "now", side_effect=itertools.count(0, 0.001)), \
                mock.patch.object(editors.time, "sleep"):
            return editors.key_latencies(be, (0, 0, 4, 4), "m", count)

    def test_key_latencies_report_both(self):
        typed = bytes([7] * 60 + [0] * 4)
        lat, missed, noise, extra = self.run_keys(lambda rect: typed, idle_noise=1, count=2)
        self.assertEqual((len(lat), missed, noise), (2, 0, 1))
        self.assertEqual((len(extra["full_latency_ms"]), extra["full_missed"], extra["full_late"],
                          extra["top"], extra["masked"], extra["full_noise"]),
                         (2, 0, 0, 0, 1, 1))
        self.assertEqual((extra["hit_bytes"], extra["final_bytes"], extra["content_bytes"],
                          extra["mask_skipped"]), ([60, 60], [60, 60], 64, 0))

    def test_caret_sized_frame_skipped(self):
        """A small first change (a caret blink, a partial redraw) under half
        of the settled change is not the response; the old comparison and
        the first-over-the-limit time saw it first."""
        caret = bytes([7] * 60 + [0] * 452)
        typed = bytes([7] * 300 + [0] * 212)
        frames = iter([caret, typed])
        lat, missed, noise, extra = self.run_keys(lambda rect: next(frames, typed),
                                                  idle_noise=1, size=512)
        self.assertEqual((len(lat), extra["hit_bytes"], extra["final_bytes"]), (1, [300], [300]))
        self.assertLess(extra["first_latency_ms"][0], lat[0])
        self.assertEqual(extra["full_latency_ms"][0], extra["first_latency_ms"][0])


@unittest.skipUnless(sys.platform == "darwin" and shutil.which("swiftc"), "macOS helper")
class MacHelper(unittest.TestCase):
    def test_content_area_comparison(self):
        with tempfile.TemporaryDirectory() as tmp:
            exe = Path(tmp) / "mac-helper"
            subprocess.run(["swiftc", "-O", "-o", str(exe),
                            str(Path(editors.__file__).with_name("mac-helper.swift"))],
                           check=True, capture_output=True)
            out = subprocess.run([str(exe)], input="selftest\ntitlebar\n", text=True,
                                 capture_output=True, timeout=60).stdout.splitlines()
        self.assertEqual(json.loads(out[0]), {"ok": True})
        self.assertGreater(json.loads(out[1])["pt"], 0)


if __name__ == "__main__":
    unittest.main()
