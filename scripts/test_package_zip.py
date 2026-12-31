#!/usr/bin/env python3
"""Tests of the Windows and macOS zips in package.py (#1150, #1176): python3 -m unittest
discover -s scripts -p 'test_*.py'. A fake 7-Zip stands in for the real one,
which the Package workflow runs on Windows and macOS."""

import os
import sys
import tempfile
import unittest
import zipfile
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import package  # noqa: E402


class Zip(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.dist = t.name
        self.stage = os.path.join(t.name, "stage")
        self.archive = os.path.join(t.name, "a-portable.zip")
        os.makedirs(os.path.join(self.stage, "fonts"))
        for name in ("text3.exe", "fonts/A.ttf"):
            with open(os.path.join(self.stage, name), "w", encoding="utf-8") as f:
                f.write(name * 50)
        os.chmod(os.path.join(self.stage, "text3.exe"), 0o755)

    def pack(self, spoil=lambda files: None, method=zipfile.ZIP_DEFLATED, info=lambda i: None):
        def fake(cmd, check, cwd):
            # Names in UTF-8: `Text³.app` would be in a DOS code page.
            self.assertIn("-mcu=on", cmd)
            self.assertEqual((cmd[0], cmd[-2], cmd[-1]), ("7z", self.archive, "a-portable"))
            files = {}
            for name in ("text3.exe", "fonts/A.ttf"):
                with open(os.path.join(cwd, "a-portable", name), "rb") as f:
                    files["a-portable/" + name] = f.read()
            spoil(files)
            with zipfile.ZipFile(self.archive, "a", method) as zf:
                zf.writestr("a-portable/fonts/", b"")
                for name, data in files.items():
                    entry = zipfile.ZipInfo(name)
                    path = os.path.join(cwd, name)
                    mode = os.stat(path).st_mode if os.path.exists(path) else 0
                    entry.external_attr = mode << 16
                    entry.create_system = 3
                    info(entry)
                    zf.writestr(entry, data, method)
        with mock.patch.object(package.subprocess, "run", fake):
            package.zip_with_7zip("7z", self.stage, "a-portable", self.archive)

    def test_the_same_files_and_nothing_left_behind(self):
        self.pack()
        self.pack()  # Over the zip of an earlier run.
        with zipfile.ZipFile(self.archive) as zf:
            self.assertEqual(zf.read("a-portable/text3.exe"), b"text3.exe" * 50)
        self.assertEqual(sorted(os.listdir(self.dist)), ["a-portable.zip", "stage"])

    def test_a_wrong_zip_is_an_error(self):
        for spoil in (lambda f: f.pop("a-portable/text3.exe"), lambda f: f.update({"a-portable/x": b""})):
            with self.assertRaisesRegex(SystemExit, "other files"):
                self.pack(spoil)
        with self.assertRaisesRegex(SystemExit, "differs"):
            self.pack(lambda f: f.update({"a-portable/text3.exe": b"x"}))
        with self.assertRaisesRegex(SystemExit, "cannot open"):
            self.pack(method=zipfile.ZIP_LZMA)

    @unittest.skipIf(os.name == "nt", "no executable bit")
    def test_a_program_that_would_not_start_is_an_error(self):
        def lost(entry):
            entry.external_attr = 0o644 << 16

        def dos(entry):
            entry.create_system = 0
        for info in (lost, dos):
            with self.assertRaisesRegex(SystemExit, "text3.exe: not executable"):
                self.pack(info=info)

    def test_windows_and_macos_use_7zip_when_it_is_there(self):
        with mock.patch.object(package.shutil, "which", lambda tool: "/bin/" + tool):
            self.assertEqual(package.seven_zip(), "/bin/7z")
        with mock.patch.object(package.shutil, "which", lambda tool: None):
            with mock.patch.dict(os.environ):
                os.environ.pop("CI", None)
                self.assertIsNone(package.seven_zip())
            # A runner without it would make a larger package unnoticed.
            with mock.patch.dict(os.environ, {"CI": "true"}):
                self.assertRaisesRegex(SystemExit, "7-Zip", package.seven_zip)


class Checksum(unittest.TestCase):
    def test_a_line_ends_in_lf_on_every_system(self):
        # As on Windows, where text mode writes CR LF unless told not to.
        real = open

        def windows(path, mode="r", **kw):
            if "b" not in mode and "w" in mode:
                kw.setdefault("newline", "\r\n")
            return real(path, mode, **kw)
        with tempfile.TemporaryDirectory() as d, mock.patch("builtins.open", windows), mock.patch("builtins.print"):
            path = os.path.join(d, "a.zip")
            with real(path, "wb") as f:
                f.write(b"abc")
            package.checksum(path)
            with real(path + ".sha256", "rb") as f:
                line = f.read()
        self.assertEqual(line, b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  a.zip\n")


if __name__ == "__main__":
    unittest.main()
