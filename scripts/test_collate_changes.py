"""Tests for scripts/collate-changes.py: the fragment format and release mode (#487).

Run: python3 -m unittest discover -s scripts -p 'test_collate_changes.py'
Standard library only (Python 3.9+).
"""
import contextlib
import importlib.util
import io
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("collate_changes", HERE / "collate-changes.py")
collate = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(collate)

NORMAL = """### Fixed
- A user-visible fix.

## Status
- #1: implementation notes.
"""

STATUS_ONLY = """## Status
- #2: developer-only change (CI).
"""

CHANGELOG = """# Changelog

All notable changes are listed here.

## [Unreleased]

## [0.2.4] — 2026-12-03

### Fixed
- An older fix.
"""

STATUS = """# Status

## Done
- #0: an older entry.
"""


class ParseTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)

    def frag(self, text, name="frag.md"):
        path = Path(self.tmp.name) / name
        path.write_text(text, encoding="utf-8")
        return path

    def assert_rejected(self, text, message):
        with self.assertRaises(SystemExit) as cm:
            collate.parse(self.frag(text))
        self.assertIn(message, str(cm.exception))
        self.assertTrue(str(cm.exception).startswith("frag.md: "))

    def test_empty_file(self):
        self.assert_rejected("", "needs '### Section'")

    def test_blank_lines_only(self):
        self.assert_rejected("\n\n\n", "needs '### Section'")

    def test_status_without_entry(self):
        self.assert_rejected("## Status\n", "'## Status' needs an entry")
        self.assert_rejected("## Status\n\n\n", "'## Status' needs an entry")

    def test_status_then_section(self):
        self.assert_rejected(
            "## Status\n- notes\n\n### Fixed\n- a fix\n",
            "a Status-only fragment cannot contain '### ' sections",
        )

    def test_status_then_section_without_entry(self):
        self.assert_rejected(
            "## Status\n### Fixed\n- a fix\n",
            "a Status-only fragment cannot contain '### ' sections",
        )

    def test_section_without_entry(self):
        self.assert_rejected("### Fixed\n\n## Status\n- notes\n", "needs '### Section'")
        self.assert_rejected("### Fixed\n## Status\n- notes\n", "needs '### Section'")

    def test_section_without_status(self):
        self.assert_rejected("### Fixed\n- a fix\n", "needs '### Section'")
        self.assert_rejected("### Fixed\n- a fix\n\n## Status\n", "needs '### Section'")

    def test_plain_text(self):
        self.assert_rejected("Fixed a bug.\n", "needs '### Section'")

    def test_unrelated_heading(self):
        self.assert_rejected("## Notes\n- something\n", "needs '### Section'")
        self.assert_rejected("### Fixed\n- a fix\n\n## Notes\n- notes\n", "needs '### Section'")

    def test_valid_normal_fragment(self):
        self.assertEqual(
            collate.parse(self.frag(NORMAL)),
            ("Fixed", "- A user-visible fix.", "- #1: implementation notes."),
        )

    def test_valid_status_only_fragment(self):
        self.assertEqual(
            collate.parse(self.frag(STATUS_ONLY)),
            (None, None, "- #2: developer-only change (CI)."),
        )

    def test_repository_fragments_are_valid(self):
        for path in sorted((HERE.parent / "changelog.d").glob("*.md")):
            if path.name != "README.md":
                with self.subTest(path.name):
                    collate.parse(path)


class ReleaseTests(unittest.TestCase):
    """Release mode (--write) on a temporary copy of the repository files."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        (self.root / "changelog.d").mkdir()
        (self.root / "docs").mkdir()
        shutil.copy(HERE.parent / "changelog.d" / "README.md", self.root / "changelog.d")
        (self.root / "CHANGELOG.md").write_text(CHANGELOG, encoding="utf-8")
        (self.root / "docs" / "STATUS.md").write_text(STATUS, encoding="utf-8")

    def run_collate(self, *fragments, check=False, args=None):
        for name, text in fragments:
            (self.root / "changelog.d" / name).write_text(text, encoding="utf-8")
        if args is None:
            args = ["--check"] if check else ["--write"]
        argv = ["collate-changes.py"] + args
        out = io.StringIO()
        with mock.patch.object(collate, "ROOT", self.root), \
                mock.patch.object(collate, "FRAGMENTS", self.root / "changelog.d"), \
                mock.patch.object(sys, "argv", argv), \
                contextlib.redirect_stdout(out):
            collate.main()
        return out.getvalue()

    def assert_untouched(self, *names):
        self.assertEqual(self.read("CHANGELOG.md"), CHANGELOG)
        self.assertEqual(self.read("docs/STATUS.md"), STATUS)
        self.assertEqual(self.fragments_left(), ["README.md", *names])

    def run_refused(self, args):
        """Runs with `args`, which must end in usage (exit status 0 for
        --help, 2 for an error) without touching any file (#696)."""
        err = io.StringIO()
        with contextlib.redirect_stderr(err), self.assertRaises(SystemExit) as exit_:
            self.run_collate(("a.md", NORMAL), args=args)
        self.assert_untouched("a.md")
        return exit_.exception.code, err.getvalue()

    def test_help_changes_nothing(self):
        for flag in ("--help", "-h"):
            with self.subTest(flag=flag):
                out = io.StringIO()
                with contextlib.redirect_stdout(out):
                    code, _ = self.run_refused([flag])
                self.assertEqual(code, 0)

    def test_help_prints_usage(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), self.assertRaises(SystemExit):
            collate.main(["--help"])
        self.assertIn("usage: collate-changes.py", out.getvalue())
        for flag in ("--check", "--dry-run", "--write"):
            self.assertIn(flag, out.getvalue())

    def test_no_mode_changes_nothing(self):
        code, err = self.run_refused([])
        self.assertEqual(code, 2)
        self.assertIn("--write", err)

    def test_unknown_arguments_change_nothing(self):
        for args in (["--bogus"], ["--write", "extra"], ["--writ"], ["--dry"], ["-w"],
                     ["--check", "--write"], ["--dry-run", "--write"]):
            with self.subTest(args=args):
                code, _ = self.run_refused(args)
                self.assertEqual(code, 2)

    def test_dry_run_lists_and_changes_nothing(self):
        out = self.run_collate(("a.md", NORMAL), ("b.md", STATUS_ONLY), args=["--dry-run"])
        self.assertIn("a.md: Fixed", out)
        self.assertIn("b.md: Status only", out)
        self.assertIn("would collate 2 fragments", out)
        self.assert_untouched("a.md", "b.md")

    def read(self, rel):
        return (self.root / rel).read_text(encoding="utf-8")

    def fragments_left(self):
        return sorted(p.name for p in (self.root / "changelog.d").iterdir())

    def assert_no_empty_headings(self, text):
        lines = text.split("\n")
        for i, line in enumerate(lines):
            if line.startswith("### "):
                nxt = lines[i + 1] if i + 1 < len(lines) else ""
                self.assertTrue(
                    nxt.strip() and not nxt.startswith("#"),
                    f"empty heading {line!r}",
                )

    def test_check_changes_nothing(self):
        out = self.run_collate(("a.md", NORMAL), ("b.md", STATUS_ONLY), check=True)
        self.assertEqual(out.strip(), "2 fragments ok")
        self.assertEqual(self.read("CHANGELOG.md"), CHANGELOG)
        self.assertEqual(self.read("docs/STATUS.md"), STATUS)
        self.assertEqual(self.fragments_left(), ["README.md", "a.md", "b.md"])

    def test_status_only_fragment(self):
        self.run_collate(("dev.md", STATUS_ONLY))
        self.assertEqual(self.read("CHANGELOG.md"), CHANGELOG)
        status = self.read("docs/STATUS.md")
        self.assertTrue(status.startswith(
            "# Status\n\n## Done\n- #2: developer-only change (CI).\n- #0: an older entry.\n"))
        self.assertEqual(self.fragments_left(), ["README.md"])
        self.assert_no_empty_headings(status)

    def test_normal_fragment_goes_under_unreleased(self):
        self.run_collate(("fix.md", NORMAL))
        log = self.read("CHANGELOG.md")
        unreleased = log[log.index("## [Unreleased]\n"):log.index("## [0.2.4]")]
        self.assertEqual(unreleased, "## [Unreleased]\n\n### Fixed\n- A user-visible fix.\n\n")
        # The older release is untouched.
        self.assertTrue(log.endswith("## [0.2.4] — 2026-12-03\n\n### Fixed\n- An older fix.\n"))
        self.assertIn("## Done\n- #1: implementation notes.\n- #0:", self.read("docs/STATUS.md"))
        self.assertEqual(self.fragments_left(), ["README.md"])
        self.assert_no_empty_headings(log)

    def test_mixed_fragments_merge_sections(self):
        second = "### Fixed\n- Another fix.\n\n## Status\n- #3: notes.\n"
        added = "### Added\n- A feature.\n\n## Status\n- #4: notes.\n"
        self.run_collate(("a.md", NORMAL), ("b.md", STATUS_ONLY), ("c.md", second), ("d.md", added))
        log = self.read("CHANGELOG.md")
        unreleased = log[log.index("## [Unreleased]\n"):log.index("## [0.2.4]")]
        self.assertEqual(
            unreleased,
            "## [Unreleased]\n\n### Added\n- A feature.\n\n"
            "### Fixed\n- Another fix.\n- A user-visible fix.\n\n",
        )
        self.assertEqual(log.count("### Fixed\n"), 2)  # Unreleased and 0.2.4
        status = self.read("docs/STATUS.md")
        self.assertIn(
            "## Done\n- #4: notes.\n- #3: notes.\n- #2: developer-only change (CI).\n"
            "- #1: implementation notes.\n- #0:",
            status,
        )
        self.assertEqual(self.fragments_left(), ["README.md"])
        self.assert_no_empty_headings(log)
        self.assert_no_empty_headings(status)

    def test_real_files(self):
        log = (HERE.parent / "CHANGELOG.md").read_text(encoding="utf-8")
        status = (HERE.parent / "docs" / "STATUS.md").read_text(encoding="utf-8")
        (self.root / "CHANGELOG.md").write_text(log, encoding="utf-8")
        (self.root / "docs" / "STATUS.md").write_text(status, encoding="utf-8")
        self.run_collate(("a.md", NORMAL), ("b.md", STATUS_ONLY))
        new_log = self.read("CHANGELOG.md")
        head = "## [Unreleased]\n\n"
        i = new_log.index(head) + len(head)
        end = new_log.find("\n## [", i - 1)
        self.assertIn("- A user-visible fix.\n", new_log[i:end])
        # Only the one entry (and at most its heading) was added.
        added = len(new_log) - len(log)
        self.assertIn(added, (len("- A user-visible fix.\n"),
                              len("### Fixed\n- A user-visible fix.\n\n")))
        new_status = self.read("docs/STATUS.md")
        self.assertIn(
            "## Done\n- #2: developer-only change (CI).\n- #1: implementation notes.\n",
            new_status,
        )
        self.assertEqual(len(new_status) - len(status),
                         len("- #2: developer-only change (CI).\n- #1: implementation notes.\n"))
        self.assertEqual(self.fragments_left(), ["README.md"])

    def test_invalid_fragment_changes_nothing(self):
        (self.root / "changelog.d" / "good.md").write_text(NORMAL, encoding="utf-8")
        with self.assertRaises(SystemExit):
            self.run_collate(("bad.md", "## Status\n### Fixed\n- x\n"))
        self.assertEqual(self.read("CHANGELOG.md"), CHANGELOG)
        self.assertEqual(self.read("docs/STATUS.md"), STATUS)
        self.assertEqual(self.fragments_left(), ["README.md", "bad.md", "good.md"])


if __name__ == "__main__":
    unittest.main()
