#!/usr/bin/env python3
"""docs/PERFORMANCE.md and its charts are exactly what report.py writes
(#490), so a regeneration never drops a hand-added sentence. Runs with
python3 -m unittest discover -s scripts/bench -p 'test_*.py'."""

import unittest

import report


class CommittedPageTest(unittest.TestCase):
    def test_committed_page_matches_generator(self):
        self.assertEqual(
            report.stale(), [],
            "run scripts/bench/report.py and commit the result; text belongs "
            "in its template or in docs/performance/*.md")


if __name__ == "__main__":
    unittest.main()
