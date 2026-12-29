"""The Store trailer's timing (scripts/screenshots/trailer.py)."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("trailer", ROOT / "scripts/screenshots/trailer.py")
trailer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(trailer)


class TrailerTests(unittest.TestCase):
    def test_length_and_one_caption_per_beat(self):
        self.assertEqual(sum(sec for sec, _ in trailer.BEATS) + trailer.CARD, 56)
        for sec, scenes in trailer.BEATS:
            self.assertEqual(sec, sum(s for _, s in scenes))
        for path in ROOT.glob("store/msstore/*/trailer.txt"):
            lines = path.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(lines), len(trailer.BEATS) + 1, path)

    def test_last_image_fills_the_scene(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / "t.txt").write_text("t-00.png 1\nt-01.png 0.125\nt-02.png 2\n")
            got = trailer.frames(folder, "t", 6)
            self.assertEqual([sec for _, sec in got], [1, 0.125, 4.875])
            with self.assertRaises(SystemExit):
                trailer.frames(folder, "t", 2)


if __name__ == "__main__":
    unittest.main()
