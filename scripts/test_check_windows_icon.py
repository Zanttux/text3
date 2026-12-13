#!/usr/bin/env python3
"""Tests of the application manifest check (#533) and the document icon
check (#725) in check-windows-icon.py:
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import importlib.util
import os
import struct
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("check_windows_icon", os.path.join(HERE, "check-windows-icon.py"))
check = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(check)

MANIFEST = os.path.join(os.path.dirname(HERE), "packaging", "windows", "text3.exe.manifest")
DOCUMENT_ICO = os.path.join(os.path.dirname(HERE), "packaging", "icons", "text3-document.ico")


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

    def test_common_controls_outside_dependency_is_not_counted(self):
        data = manifest()
        start = data.index(b"  <dependency>")
        end = data.index(b"</dependency>\n") + len(b"</dependency>\n")
        block = data[start:end]
        # The same assemblyIdentity, but directly under the assembly.
        moved = data[:start] + data[end:]
        identity = block[block.index(b"<assemblyIdentity"):block.index(b"/>") + 2]
        moved = moved.replace(b"</assembly>", b"  " + identity + b"\n</assembly>")
        problems = check.manifest_problems(moved, "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("Common-Controls", problems[0])

    def test_common_controls_twice_is_an_error(self):
        data = manifest()
        start = data.index(b"  <dependency>")
        end = data.index(b"</dependency>\n") + len(b"</dependency>\n")
        problems = check.manifest_problems(data[:end] + data[start:end] + data[end:], "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("more than once", problems[0])

    def test_settings_outside_windows_settings_are_not_counted(self):
        data = manifest()
        line = next(x for x in data.splitlines(keepends=True) if b"<longPathAware" in x)
        moved = data.replace(line, b"").replace(b"</assembly>", line + b"</assembly>")
        problems = check.manifest_problems(moved, "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("longPathAware", problems[0])

    def test_setting_twice_is_an_error(self):
        data = manifest()
        line = next(x for x in data.splitlines(keepends=True) if b"<dpiAwareness" in x)
        problems = check.manifest_problems(data.replace(line, line + line), "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("dpiAwareness is set more than once", problems[0])

    def test_two_windows_settings_blocks_are_an_error(self):
        data = manifest()
        extra = (b'  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>'
                 b'</windowsSettings></application>\n</assembly>')
        problems = check.manifest_problems(data.replace(b"</assembly>", extra), "m")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("more than one application/windowsSettings", problems[0])

    def test_broken_xml_is_reported(self):
        problems = check.manifest_problems(b"<assembly", "m")
        self.assertEqual(len(problems), 1)
        self.assertIn("not well-formed", problems[0])


def resources_with(group_id, ico_path):
    """PE resources as pe_resources returns them, holding the .ico at
    `ico_path` as icon group `group_id` (images numbered from 100)."""
    with open(ico_path, "rb") as f:
        images = check.ico_images(f.read())
    res = {}
    grp = struct.pack("<HHH", 0, 1, len(images))
    for i, (n, data) in enumerate(images):
        res[(check.RT_ICON, 100 + i)] = data
        grp += struct.pack("<BBBBHHIH", n % 256, n % 256, 0, 0, 1, 32, len(data), 100 + i)
    res[(check.RT_GROUP_ICON, group_id)] = grp
    return res


class DocumentIconTest(unittest.TestCase):
    def test_shipped_document_icon_passes(self):
        res = resources_with(check.DOCUMENT_ICON_ID, DOCUMENT_ICO)
        self.assertEqual(check.document_icon_problems(res, "text3.exe"), [])

    def test_missing_document_group_is_reported(self):
        res = resources_with(1, DOCUMENT_ICO)
        problems = check.document_icon_problems(res, "text3.exe")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("no document icon", problems[0])

    def test_missing_size_is_reported(self):
        res = resources_with(check.DOCUMENT_ICON_ID, DOCUMENT_ICO)
        grp = res[(check.RT_GROUP_ICON, check.DOCUMENT_ICON_ID)]
        # Drop the last entry (256 px) from the group.
        count = struct.unpack_from("<H", grp, 4)[0]
        res[(check.RT_GROUP_ICON, check.DOCUMENT_ICON_ID)] = (
            grp[:4] + struct.pack("<H", count - 1) + grp[6:6 + 14 * (count - 1)])
        problems = check.document_icon_problems(res, "text3.exe")
        self.assertEqual(problems, ["text3.exe document icon: no 256 px image"])


if __name__ == "__main__":
    unittest.main()
