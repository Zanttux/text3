"""Private API packaging regressions; synthetic outputs written for Text³."""

import importlib.util
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


SPEC = importlib.util.spec_from_file_location(
    "check_mas_api", Path(__file__).with_name("check-mas-api.py"))
checker = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(checker)


class MasApiCheckTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.binary = Path(self.directory.name) / "Text³.app" / "Contents/MacOS/text3"
        self.binary.parent.mkdir(parents=True)
        self.binary.write_bytes(b"synthetic executable")

    def output(self, data):
        return subprocess.CompletedProcess([], 0, stdout=data, stderr=b"")

    def test_public_imports_and_strings_pass_both_inspections(self):
        with mock.patch.object(checker.subprocess, "run", side_effect=[
            self.output(b"_CGWindowListCopyWindowInfo\n_NSApplicationMain\n"),
            self.output(b"Text3\nordinary application text\n"),
        ]) as run:
            checker.check(self.binary)
        self.assertEqual([call.args[0][:2] for call in run.call_args_list],
                         [("/usr/bin/nm", "-u"), ("/usr/bin/strings", "-a")])
        for call in run.call_args_list:
            self.assertEqual(call.args[0][-1], str(self.binary.resolve()))
            self.assertTrue(call.kwargs["check"])

    def test_private_imports_are_rejected(self):
        for name in checker.PRIVATE_APIS:
            with self.subTest(name=name), mock.patch.object(
                    checker.subprocess, "run", return_value=self.output(b"_" + name + b"\n")):
                with self.assertRaisesRegex(ValueError, name.decode()):
                    checker.check(self.binary)

    def test_dynamic_lookup_string_is_rejected_without_an_import(self):
        with mock.patch.object(checker.subprocess, "run", side_effect=[
            self.output(b"_NSApplicationMain\n"),
            self.output(b"CGSSetWindowBackgroundBlurRadius\n"),
        ]):
            with self.assertRaisesRegex(ValueError, "strings found private API"):
                checker.check(self.binary)

    def test_either_inspection_failure_is_not_a_pass(self):
        for index in (0, 1):
            for failure in (FileNotFoundError("tool missing"),
                            subprocess.CalledProcessError(1, "inspection")):
                with self.subTest(index=index, failure=failure), mock.patch.object(
                        checker.subprocess, "run",
                        side_effect=[self.output(b"")] * index + [failure]):
                    with self.assertRaises(type(failure)):
                        checker.check(self.binary)

    def test_missing_binary_fails_before_tools_run(self):
        self.binary.unlink()
        with mock.patch.object(checker.subprocess, "run") as run:
            with self.assertRaises(FileNotFoundError):
                checker.check(self.binary)
        run.assert_not_called()

    def test_cli_returns_failure(self):
        with mock.patch.object(checker.sys, "argv", ["check-mas-api.py", str(self.binary)]), \
                mock.patch.object(checker, "check", side_effect=ValueError("private API")), \
                mock.patch("sys.stderr"):
            self.assertEqual(checker.main(), 1)

    @unittest.skipUnless(sys.platform == "darwin", "requires Apple's Mach-O tools")
    def test_real_macho_import_and_string_regressions(self):
        # Our tiny fixtures are compiled and inspected, never loaded or run.
        fixtures = (
            ("int fixture(void) { return 0; }", True),
            ("extern void CGSSetWindowBackgroundBlurRadius(void);\n"
             "void fixture(void) { CGSSetWindowBackgroundBlurRadius(); }", False),
            ('const char *fixture(void) { return "CGSSetWindowBackgroundBlurRadius"; }',
             False),
        )
        for source, passes in fixtures:
            with self.subTest(source=source):
                path = Path(self.directory.name) / "fixture.c"
                path.write_text(source)
                subprocess.run(("/usr/bin/xcrun", "clang", "-dynamiclib",
                                "-Wl,-undefined,dynamic_lookup", str(path),
                                "-o", str(self.binary)), check=True, capture_output=True)
                result = subprocess.run((sys.executable, str(Path(checker.__file__)),
                                         str(self.binary)), capture_output=True, text=True)
                self.assertEqual(result.returncode, 0 if passes else 1, result.stderr)
                if not passes:
                    self.assertIn("CGSSetWindowBackgroundBlurRadius", result.stderr)


if __name__ == "__main__":
    unittest.main()
