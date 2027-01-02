"""scripts/ci/health.py: what the CI report counts (#1330)."""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).parent / "ci"))
import health  # noqa: E402


def run(i, end, event="pull_request", branch="b"):
    return {"id": i, "name": "CI", "event": event, "head_branch": branch, "conclusion": end,
            "created_at": f"2027-01-02T10:0{i}:00Z"}


def job(end):
    return {"name": "rust", "conclusion": end, "created_at": "2027-01-02T10:00:00Z", "html_url": "u",
            "started_at": "2027-01-02T10:10:00Z", "completed_at": "2027-01-02T10:30:00Z",
            "steps": [{"name": "fmt", "conclusion": "success"}, {"name": "cargo test", "conclusion": end}]}


class Health(unittest.TestCase):
    def test_counts_times_and_failures(self):
        runs = [run(1, "success"), run(2, "failure"), run(3, "cancelled"), run(4, None)]
        lines, broken = health.report(runs, {1: [job("success")], 2: [job("failure"), job("skipped")]})
        text = "\n".join(lines)
        for part in ("1  CI, pull_request: cancelled", "1  CI, pull_request: running", " 20  20   10  10  CI: rust",
                     "Failed jobs: 1", "b: rust: cargo test", "main: passes"):
            self.assertIn(part, text)
        self.assertFalse(broken)

    def test_main_is_judged_by_its_newest_finished_run(self):
        main = dict(event="push", branch="main")
        old, new = run(1, "success", **main), run(2, "failure", **main)
        self.assertTrue(health.report([run(3, "cancelled", **main), new, old], {})[1])
        self.assertFalse(health.report([run(3, "success", **main), new], {})[1])


if __name__ == "__main__":
    unittest.main()
