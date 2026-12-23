#!/usr/bin/env python3
"""Tests of the weekly hosted-runner comparison (#775): python3 -m
unittest discover -s scripts/bench -p 'test_*.py'. No editor is started."""

import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import compose
import editors
import hosted
import report


def part(group, platform="linux", version="1", **top):
    """What editors.py writes for one workload group on one runner."""
    summary = {"runs": 1, "failed": 0, "window_ms_median": 123, "window_ms_p95": 123,
               "ready_ms_median": 200, "ready_ms_p95": 200,
               "latency_ms_median": 9, "latency_ms_p95": 9, "keys": 1, "missed": 0}
    return {"kind": "editors", "platform": platform, "os": "TestOS", "machine": "x86_64",
            "cpus": 4, "date": "2026-12-28", "commit": "abc1234", "note": "hosted", "settle_s": 5,
            "editors": [{"app": "Text³", "version": version, "size_mib": 1.0, "size_note": "binary"}],
            "skipped": [],
            "workloads": {w: {"Text³": {"summary": summary, "raw": []}} for w in hosted.GROUPS[group]},
            **top}


class Groups(unittest.TestCase):
    def test_every_workload_is_in_exactly_one_group(self):
        named = [w for names in hosted.GROUPS.values() for w in names]
        self.assertEqual(sorted(named), sorted(editors.WORKLOADS))


class Collect(unittest.TestCase):
    def collect(self, parts):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        downloads, results = Path(tmp.name) / "dl", Path(tmp.name) / "results"
        results.mkdir()
        for i, p in enumerate(parts):
            d = downloads / f"a{i}"
            d.mkdir(parents=True)
            (d / f"p{i}.json").write_text(json.dumps(p), encoding="utf-8")
        for module in (compose, report):
            patch = mock.patch.object(module, "RESULTS", results.resolve())
            patch.start()
            self.addCleanup(patch.stop)
        with contextlib.redirect_stdout(io.StringIO()):
            return results, hosted.collect(downloads)

    def test_groups_become_one_result_labelled_by_runner_and_kept_apart(self):
        results, problems = self.collect([part("main"), part("long")])
        self.assertEqual(problems, [])
        out = results / "hosted" / "2026-12-28-editors-linux.json"
        self.assertEqual(sorted(json.loads(out.read_text(encoding="utf-8"))["workloads"]),
                         sorted(editors.WORKLOADS))
        manifest = results / "parts" / "2026-12-28-hosted-linux" / "manifest.json"
        self.assertEqual(compose.compose(manifest)[1], out.read_text(encoding="utf-8"))
        self.assertEqual(report.latest_editors(), {})  # never a scoreboard or local row
        page = "\n".join(report.hosted_section())
        self.assertIn("## Hosted runners", page)
        headings = [l for l in page.splitlines() if l.startswith("### ")]
        self.assertTrue(headings)
        for heading in headings:
            self.assertIn("hosted ubuntu-24.04 runner", heading)

    def test_a_missing_group_publishes_nothing_for_that_platform(self):
        results, problems = self.collect(
            [part("main"), part("long"), part("main", platform="windows")])
        self.assertIn("windows", problems[0])
        self.assertIn("find-100mb", problems[0])
        self.assertEqual([p.name for p in (results / "hosted").iterdir()],
                         ["2026-12-28-editors-linux.json"])

    def test_runners_with_different_editors_are_not_merged(self):
        results, problems = self.collect([part("main"), part("long", version="2")])
        self.assertIn("editors", problems[0])
        self.assertFalse((results / "hosted").exists())

    def test_nothing_downloaded_is_a_problem(self):
        self.assertTrue(self.collect([])[1])


if __name__ == "__main__":
    unittest.main()
