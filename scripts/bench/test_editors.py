#!/usr/bin/env python3
"""Tests of editors.py's content-area comparison (#750): python3 -m
unittest discover -s scripts/bench -p 'test_*.py'. No editor is started;
on macOS the helper is compiled and checks its comparison on images."""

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
                 "content_bytes": 2_672_000, "hit_bytes": [640], "mask_skipped": 0,
                 "full_latency_ms": [], "full_missed": 0, "full_late": 1, "full_noise": 8632}
        with mock.patch.object(editors.Mac, "call", return_value=reply) as call:
            self.assertEqual(mac.latencies((0, 40, 1000, 700, 77), "m", 40), ([15.0], 0, 0))
        call.assert_called_once_with("keys 77 m 40 32")
        self.assertEqual(mac.extra, {k: v for k, v in reply.items()
                                     if k not in ("latency_ms", "missed", "noise")})


class ContentArea(unittest.TestCase):
    """X11 and Win32 (#750): bytes that changed while the window was idle
    are left out; the old whole-grab comparison is kept beside it."""

    def test_masked_diff(self):
        a = bytes(16)
        flicker = bytes([0] * 15 + [1])      # changes while idle
        typed = bytes([0, 9, 9] + [0] * 13)  # the response
        both = bytes([0, 9, 9] + [0] * 12 + [3])
        fake = mock.Mock()
        fake.grab.side_effect = [flicker, a] * 200
        with mock.patch.object(editors, "now", side_effect=[0.0] + [0.1] * 3 + [9.0]):
            mask = editors.idle_mask(fake, None, [a])
        keep = ((1 << 128) - 1) ^ mask
        self.assertEqual(editors.masked_diff(a, both, keep), 2)
        self.assertEqual(editors.masked_diff(a, flicker, keep), 0)
        self.assertEqual(editors.masked_diff(a, typed, keep), 2)
        self.assertEqual(editors.diff_bytes(a, both), 3)

    def test_key_latencies_report_both(self):
        """A flicker byte seen while idle raises the old noise floor but is
        left out of the content area; both see the typed change."""
        idle, flick = bytes(64), bytes([0] * 63 + [5])
        typed = bytes([7] * 60 + [0] * 4)
        be = mock.Mock()
        be.grab.side_effect = [idle] + [typed] * 100  # noise check, then the keys
        with mock.patch.object(editors, "settle_screen", return_value=(1, [idle, flick])), \
                mock.patch.object(editors, "idle_mask", return_value=editors.changed(idle, flick)), \
                mock.patch.object(editors, "wait_still", return_value=idle), \
                mock.patch.object(editors.time, "sleep"):
            lat, missed, noise, extra = editors.key_latencies(be, (0, 0, 4, 4), "m", 2)
        self.assertEqual((len(lat), missed, noise), (2, 0, 0))
        self.assertEqual((len(extra["full_latency_ms"]), extra["full_missed"], extra["full_late"],
                          extra["top"], extra["masked"], extra["full_noise"]),
                         (2, 0, 0, 0, 1, 1))
        self.assertEqual((extra["hit_bytes"], extra["content_bytes"], extra["mask_skipped"]),
                         ([60, 60], 64, 0))

    def test_old_comparison_late_when_content_hit_first(self):
        """The content-area hit ends the wait; a whole-grab threshold the
        change did not reach by then counts as full_late."""
        idle, flick = bytes(64), bytes([0] * 32 + [9] * 32)  # a big idle flicker
        typed = bytes([7] * 60 + [0] * 4)  # under the old floor (32 + 48), over 48
        be = mock.Mock()
        be.grab.side_effect = [idle] + [typed] * 100
        with mock.patch.object(editors, "settle_screen", return_value=(32, [idle, flick])), \
                mock.patch.object(editors, "idle_mask", return_value=editors.changed(idle, flick)), \
                mock.patch.object(editors, "wait_still", return_value=idle), \
                mock.patch.object(editors, "MASK_LIMIT", 1.0), \
                mock.patch.object(editors.time, "sleep"):
            with mock.patch.object(editors, "masked_diff", side_effect=[0] + [60] * 10):
                lat, missed, noise, extra = editors.key_latencies(be, (0, 0, 4, 4), "m", 1)
        self.assertEqual((len(lat), extra["full_latency_ms"], extra["full_late"]), (1, [], 1))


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
