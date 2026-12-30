#!/usr/bin/env python3
"""Tests of the Flatpak manifest (#782)."""

import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("make_flatpak", ROOT / "scripts/make-flatpak.py")
make_flatpak = importlib.util.module_from_spec(spec)
spec.loader.exec_module(make_flatpak)
LOCK = (ROOT / "Cargo.lock").read_text(encoding="utf-8")


class FlatpakTest(unittest.TestCase):
    def test_every_crate_comes_with_its_checksum(self):
        sources = make_flatpak.cargo_sources(LOCK)
        archives = [s for s in sources if s["type"] == "archive"]
        self.assertEqual(len(archives), LOCK.count("\nchecksum = "))
        self.assertGreater(len(archives), 100)
        for s in archives:
            self.assertRegex(s["sha256"], r"^[0-9a-f]{64}$")
            self.assertTrue(s["url"].startswith("https://static.crates.io/crates/"))
        self.assertEqual(len({s["dest"] for s in archives}), len(archives))

    def test_a_crate_from_elsewhere_is_refused(self):
        lock = '[[package]]\nname = "x"\nversion = "1.0.0"\nsource = "git+https://example.org/x"\n'
        with self.assertRaises(ValueError):
            make_flatpak.cargo_sources(lock)

    def test_the_app_may_reach_files_but_not_the_network(self):
        m = make_flatpak.manifest({"type": "dir", "path": "."})
        self.assertEqual(m["id"], make_flatpak.APP_ID)
        self.assertIn("--filesystem=host", m["finish-args"])
        for arg in m["finish-args"]:
            self.assertNotIn("network", arg)
            self.assertNotIn("org.freedesktop.Flatpak", arg)

    def test_what_is_installed_exists(self):
        commands = "\n".join(make_flatpak.manifest({})["modules"][0]["build-commands"])
        self.assertIn("--features store", commands)
        paths = re.findall(r"(?:packaging|scripts|assets)/[\w./-]+(?![\w./$-])", commands)
        self.assertGreater(len(paths), 4)
        for path in paths:
            self.assertTrue((ROOT / path).exists(), path)

    def test_the_files_written(self):
        with tempfile.TemporaryDirectory() as d:
            subprocess.run(
                [sys.executable, ROOT / "scripts/make-flatpak.py", d],
                check=True, stdout=subprocess.DEVNULL,
            )
            m = json.loads((Path(d) / f"{make_flatpak.APP_ID}.json").read_text(encoding="utf-8"))
            self.assertEqual(m["modules"][0]["sources"][1], "cargo-sources.json")
            json.loads((Path(d) / "cargo-sources.json").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
