#!/usr/bin/env python3
"""docs/PERFORMANCE.md and its charts are exactly what report.py writes
(#490), so a regeneration never drops a hand-added sentence. Runs with
python3 -m unittest discover -s scripts/bench -p 'test_*.py'."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import report


class CommittedPageTest(unittest.TestCase):
    def test_committed_page_matches_generator(self):
        self.assertEqual(
            report.stale(), [],
            "run scripts/bench/report.py and commit the result; text belongs "
            "in its template or in docs/performance/*.md")

    def test_reports_changed_and_orphaned_files(self):
        """On a copy of docs/: a changed page, a changed chart and a chart
        no longer generated are reported; hand-written *.md inputs are not."""
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            shutil.copytree(report.REPO / "docs" / "performance",
                            repo / "docs" / "performance")
            shutil.copy(report.OUT, repo / "docs" / "PERFORMANCE.md")
            charts = repo / "docs" / "performance"
            (charts / "old-chart.svg").write_text("<svg/>\n", encoding="utf-8")
            (charts / "notes.md").write_text("not generated\n", encoding="utf-8")
            score = charts / "scoreboard.svg"
            score.write_bytes(score.read_bytes() + b"<!-- edited -->\n")
            page = repo / "docs" / "PERFORMANCE.md"
            page.write_bytes(page.read_bytes() + b"\nHand-added.\n")
            with mock.patch.multiple(report, REPO=repo, OUT=page, CHARTS=charts):
                bad = report.stale()
        self.assertEqual(bad, [
            str(Path("docs") / "PERFORMANCE.md"),
            str(Path("docs") / "performance" / "scoreboard.svg"),
            f"{Path('docs') / 'performance' / 'old-chart.svg'} (no longer generated)",
        ])

    def test_rejects_unknown_arguments(self):
        for args in (["--chek"], ["--check", "x"], ["docs"]):
            run = subprocess.run([sys.executable, report.__file__, *args],
                                 capture_output=True, text=True)
            self.assertEqual(run.returncode, 2, args)
            self.assertIn("usage:", run.stderr)


if __name__ == "__main__":
    unittest.main()
