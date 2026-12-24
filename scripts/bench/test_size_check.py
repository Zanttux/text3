import importlib.util
import json
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("size_check", HERE / "size-check.py")
size_check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(size_check)
BUDGET = json.loads((HERE.parents[1] / "bench" / "budgets.json").read_text(encoding="utf-8"))


class DownloadLimit(unittest.TestCase):
    def test_intel_mac_has_its_own_limit(self):
        for name in ("text3-1.0.0-macos-x86_64-portable.zip", "text3-1.0.0-macos-x86_64.dmg"):
            self.assertEqual(size_check.download_limit(name, BUDGET), 15000000)

    def test_other_targets_keep_the_shared_limit(self):
        for name in (
            "text3-1.0.0-macos-aarch64-portable.zip",
            "text3-1.0.0-windows-aarch64-portable.zip",
            "text3-1.0.0-linux-x86_64-portable.tar.xz",
            "text3_1.0.0_arm64.deb",
        ):
            self.assertEqual(size_check.download_limit(name, BUDGET), BUDGET["download_max_bytes"])

    def test_comment_key_never_matches(self):
        self.assertEqual(size_check.download_limit("_comment", BUDGET), BUDGET["download_max_bytes"])


if __name__ == "__main__":
    unittest.main()
