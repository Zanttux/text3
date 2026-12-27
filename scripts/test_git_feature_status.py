"""Keep the competitor research status in sync with Git change actions."""

import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]


class GitFeatureStatusTests(unittest.TestCase):
    def test_completed_git_change_actions_are_not_listed_as_gaps(self):
        product = (ROOT / "docs/PRODUCT.md").read_text()
        roadmap = (ROOT / "docs/ROADMAP.md").read_text()
        guide = (ROOT / "docs/wiki/Change-marks.md").read_text()
        locale = (ROOT / "locales/en-US/main.ftl").read_text()

        for action in ("Stage Change", "Discard Change"):
            self.assertIn(action, guide)
            self.assertIn(action, locale)

        for path, content in (("PRODUCT.md", product), ("ROADMAP.md", roadmap)):
            mentions = [line for line in content.splitlines() if "#929" in line]
            self.assertTrue(mentions, path)
            for line in mentions:
                with self.subTest(path=path, line=line):
                    self.assertIn("Stage Change", line)
                    self.assertIn("Discard Change", line)
                    self.assertIsNone(
                        re.search(r"\b(?:open|no hunk stage|hunk stage/discard is)\b", line, re.I)
                    )


if __name__ == "__main__":
    unittest.main()
