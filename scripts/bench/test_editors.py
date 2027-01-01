#!/usr/bin/env python3
"""Tests of editors.py's content-area comparison (#750): python3 -m
unittest discover -s scripts/bench -p 'test_*.py'. No editor is started;
on macOS the helper is compiled and checks its comparison on images."""

import ast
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


class StartMarks(unittest.TestCase):
    def test_marks_missing_from_the_first_run_are_kept_in_order(self):
        runs = [{"window_ms": 100, "marks_ms": {"files": 2, "window": 60}},
                {"window_ms": 100, "marks_ms": {"files": 4, "gl_driver": 30, "window": 70}}]
        marks = editors.summarize("start", runs)["marks_ms_median"]
        self.assertEqual(list(marks.items()), [("files", 3), ("gl_driver", 30), ("window", 65)])


class RequireText3(unittest.TestCase):
    def test_missing_is_an_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            for macos in (True, False):
                with self.assertRaises(SystemExit) as cm:
                    editors.require_text3(Path(tmp) / "nope", macos)
                self.assertIn("not measuring without it", str(cm.exception))

    def test_mac_wants_the_bundle(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / "text3"
            binary.write_text("x")
            with self.assertRaises(SystemExit) as cm:
                editors.require_text3(binary, True)
            self.assertIn("Text³.app", str(cm.exception))
            self.assertIn("macos-bundle.sh", str(cm.exception))

    def test_mac_bundle_and_binary_inside_it(self):
        with tempfile.TemporaryDirectory() as tmp:
            app = Path(tmp) / "Text³.app"
            (app / "Contents" / "MacOS").mkdir(parents=True)
            (app / "Contents" / "MacOS" / "text3").write_text("x")
            self.assertEqual(editors.require_text3(app, True), str(app))
            self.assertEqual(editors.require_text3(app / "Contents/MacOS/text3", True), str(app))

    def test_other_systems_want_the_executable(self):
        with tempfile.TemporaryDirectory() as tmp:
            binary = Path(tmp) / "text3"
            binary.write_text("x")
            self.assertEqual(editors.require_text3(binary, False), str(binary))


class StopLinux(unittest.TestCase):
    def test_a_helper_that_runs_as_root_does_not_end_the_run(self):
        # GNOME Text Editor starts fusermount3, which is the system's (#1215).
        be = editors.X11.__new__(editors.X11)
        run = {"proc": mock.Mock(pid=10), "sessions": {10}}
        killed = []

        def kill(pid, _signal):
            killed.append(pid)
            if pid == 11:
                raise PermissionError
            if pid == 12:
                raise ProcessLookupError

        with mock.patch.object(be, "pids", return_value=[11, 12, 13]), \
                mock.patch.object(editors.os, "killpg", create=True), \
                mock.patch.object(editors.os, "kill", kill):
            be.stop(run)
        self.assertEqual(killed, [11, 12, 13])


class MacLatencies(unittest.TestCase):
    def test_title_bar_rows_passed_and_comparison_recorded(self):
        mac = editors.Mac.__new__(editors.Mac)  # no helper process
        mac.top = 32
        reply = {"latency_ms": [15.0], "missed": 0, "noise": 0, "top": 32, "masked": 9000,
                 "content_bytes": 2_672_000, "hit_bytes": [640], "final_bytes": [700],
                 "settled_ms": [40.0], "timeouts": 0, "half_latency_ms": [15.0],
                 "limit_rule": "idle-content", "limit": 48, "mask_skipped": 0, "rounding": 3,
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
        # A caret-sized first frame, then the redraw: the first change over
        # the limit is the hit; the half rule (diagnostic) is the redraw.
        seen = [(1.0, 300, 300), (2.0, 9000, 9100), (3.0, 9600, 9700)]
        self.assertEqual(editors.response(seen, 100, 1000), (1.0, 300, 9600, 3.0, 2.0, 2.0))
        # Nothing over the limit: no hit.
        self.assertEqual(editors.response([(1.0, 40, 40)], 48, 48)[0], None)
        self.assertEqual(editors.response([], 48, 48), (None, 0, 0, None, None, None))

    def test_watch_key_settles_and_compares_after(self):
        """Only (time, image) is kept while waiting; images are compared
        once the window has settled, and a change under the limit does
        not end the wait."""
        base = bytes(512)
        small = bytes([1] * 10 + [0] * 502)   # under the limit (49)
        typed = bytes([1] * 300 + [0] * 212)
        grabs = iter([small] * 200 + [typed] * 400)
        be = mock.Mock()
        be.grab.side_effect = lambda rect: next(grabs)
        keep = (1 << (8 * 512)) - 1
        calls = []
        real = editors.masked_diff
        with mock.patch.object(editors, "now", side_effect=itertools.count(0, 0.001)), \
                mock.patch.object(editors, "masked_diff",
                                  side_effect=lambda a, b, k: calls.append(1) or real(a, b, k)), \
                mock.patch.object(editors.time, "sleep"):
            seen, settled, skipped = editors.watch_key(be, None, base, 0.0, keep, 49)
        self.assertTrue(settled)
        self.assertEqual([x[1] for x in seen], [10, 300])
        self.assertEqual(len(calls), 2)  # one comparison per new image
        self.assertEqual(skipped, 0)

    def test_watch_key_timeout(self):
        base = bytes(64)
        be = mock.Mock()
        be.grab.return_value = bytes([1] * 10 + [0] * 54)  # never over the limit
        with mock.patch.object(editors, "now", side_effect=itertools.count(0, 0.01)), \
                mock.patch.object(editors.time, "sleep"):
            seen, settled, _ = editors.watch_key(be, None, base, 0.0, (1 << 512) - 1, 49)
        self.assertFalse(settled)
        self.assertEqual([x[1] for x in seen], [10])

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
                          extra["top"], extra["masked"], extra["full_noise"], extra["timeouts"]),
                         (2, 0, 0, 0, 1, 1, 0))
        self.assertEqual((extra["hit_bytes"], extra["final_bytes"], extra["content_bytes"],
                          extra["mask_skipped"], extra["limit_rule"]),
                         ([60, 60], [60, 60], 64, 0, "idle-content"))
        self.assertEqual(extra["half_latency_ms"], lat)

    def test_first_change_is_ranked(self):
        """A caret-sized first change over the limit is the hit; the half
        rule (diagnostic only) would have taken the later redraw."""
        caret = bytes([7] * 60 + [0] * 452)
        typed = bytes([7] * 300 + [0] * 212)
        frames = iter([caret] * 5 + [typed] * 500)
        lat, missed, noise, extra = self.run_keys(lambda rect: next(frames, typed),
                                                  idle_noise=1, size=512)
        self.assertEqual((len(lat), extra["hit_bytes"], extra["final_bytes"]), (1, [60], [300]))
        self.assertLess(lat[0], extra["half_latency_ms"][0])
        self.assertLess(extra["half_latency_ms"][0], extra["settled_ms"][0] + 0.001)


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


class WindowsDownload(unittest.TestCase):
    def test_script_fetches_every_local_module(self):
        """run-windows.ps1 runs editors.py from a folder holding only what it fetched (#1062)."""
        here = Path(__file__).resolve().parent
        line = next(row for row in (here / "run-windows.ps1").read_text(encoding="utf-8").splitlines()
                    if row.startswith("foreach ($f in 'editors.py'"))
        for node in ast.walk(ast.parse((here / "editors.py").read_text(encoding="utf-8"))):
            names = ([node.module] if isinstance(node, ast.ImportFrom)
                     else [a.name for a in node.names] if isinstance(node, ast.Import) else [])
            for name in names:
                if (here / f"{name}.py").exists():
                    self.assertIn(f"'{name}.py'", line)


if __name__ == "__main__":
    unittest.main()
