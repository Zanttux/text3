#!/usr/bin/env python3
"""Tests of the application manifest check in check-windows-icon.py (#533):
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import importlib.util
import os
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("check_windows_icon", os.path.join(HERE, "check-windows-icon.py"))
check = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(check)

MANIFEST = os.path.join(os.path.dirname(HERE), "packaging", "windows", "text3.exe.manifest")


def manifest():
    with open(MANIFEST, "rb") as f:
        return f.read()


class ManifestTest(unittest.TestCase):
    def test_shipped_manifest_passes(self):
        self.assertEqual(check.manifest_problems(manifest(), "m"), [])

    def test_trailing_padding_of_a_resource_is_ignored(self):
        self.assertEqual(check.manifest_problems(manifest() + b"\0\0 \r\n", "m"), [])

    def test_sources_pass(self):
        self.assertEqual(check.check_sources(), [])

    def assert_problem(self, old, new, words):
        data = manifest()
        self.assertIn(old, data)
        problems = check.manifest_problems(data.replace(old, new), "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn(words, problems[0])

    def test_common_controls_6_is_required(self):
        self.assert_problem(b'version="6.0.0.0"', b'version="5.82.0.0"', "Common-Controls")

    def test_per_monitor_v2_is_required(self):
        self.assert_problem(b">PerMonitorV2, PerMonitor<", b">PerMonitor<", "PerMonitorV2")

    def test_long_paths_are_required(self):
        self.assert_problem(b'WindowsSettings">true</longPathAware>',
                            b'WindowsSettings">false</longPathAware>', "longPathAware")

    def test_windows_10_is_required(self):
        self.assert_problem(b"8e0f7a12", b"1f676c76", "supportedOS")

    def test_as_invoker_is_required(self):
        self.assert_problem(b'level="asInvoker"', b'level="requireAdministrator"', "asInvoker")

    def test_broken_xml_is_reported(self):
        problems = check.manifest_problems(b"<assembly", "m")
        self.assertEqual(len(problems), 1)
        self.assertIn("not well-formed", problems[0])


if __name__ == "__main__":
    unittest.main()
