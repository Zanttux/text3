"""Microsoft Store listing check (#410); synthetic listings written for Text³."""

import importlib.util
from pathlib import Path
import tempfile
import unittest


SPEC = importlib.util.spec_from_file_location(
    "check_metadata", Path(__file__).with_name("store") / "check_metadata.py")
cm = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(cm)

GOOD = {
    "name.txt": "Text³",
    "short_description.txt": "A native text editor.",
    "description.txt": "Text³ is a text editor.",
    "whats_new.txt": "First version.",
    "copyright.txt": "© 2026 Text³ contributors",
    "features.txt": "Tabs\nSplit editor",
    "search_terms.txt": "text editor\nmarkdown",
    "captions.txt": "A file in the editor\nMarkdown",
    "trailer.txt": "\n".join(f"Line {n}" for n in range(9)),
}


class MsStoreCheckTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.store = Path(tmp.name)
        self.write("en-US", GOOD)

    def write(self, lang, files):
        d = self.store / lang
        d.mkdir(exist_ok=True)
        for k, v in files.items():
            (d / k).write_text(v + "\n", encoding="utf-8")

    def errors(self):
        return cm.check_msstore(self.store)

    def change(self, name, text, lang="en-US"):
        self.write(lang, {name: text})

    def test_good_listing_passes(self):
        self.assertEqual(self.errors(), [])

    def test_repository_listing_passes(self):
        self.assertEqual(cm.check_msstore(), [])

    def test_en_us_is_required(self):
        (self.store / "en-US").rename(self.store / "de-DE")
        self.assertTrue(any("en-US" in e for e in self.errors()))

    def test_missing_file_in_a_present_language(self):
        self.write("de-DE", GOOD)
        (self.store / "de-DE" / "whats_new.txt").unlink()
        self.assertTrue(any("de-DE/whats_new.txt: missing" in e for e in self.errors()))

    def test_limits_at_the_edge(self):
        self.change("description.txt", "x" * 10000)
        self.change("whats_new.txt", "x" * 1500)
        self.assertEqual(self.errors(), [])
        self.change("description.txt", "x" * 10001)
        self.change("whats_new.txt", "x" * 1501)
        e = "\n".join(self.errors())
        self.assertIn("description.txt: 10001 characters, limit 10000", e)
        self.assertIn("whats_new.txt: 1501 characters, limit 1500", e)

    def test_lengths_count_code_points(self):
        self.change("whats_new.txt", "³" * 1500)
        self.assertEqual(self.errors(), [])

    def test_features(self):
        self.change("features.txt", "\n".join(f"f{i}" for i in range(21)))
        self.assertTrue(any("21 features" in e for e in self.errors()))
        self.change("features.txt", "a" * 201)
        self.assertTrue(any("201 characters" in e for e in self.errors()))
        self.change("features.txt", "- bullet")
        self.assertTrue(any("no bullets" in e for e in self.errors()))

    def test_search_terms(self):
        self.change("search_terms.txt", "\n".join(f"t{i}" for i in range(8)))
        self.assertTrue(any("8 search terms" in e for e in self.errors()))
        self.change("search_terms.txt", "x" * 31)
        self.assertTrue(any("over 30" in e for e in self.errors()))
        self.change("search_terms.txt", "a\nA")
        self.assertTrue(any("duplicate" in e for e in self.errors()))
        self.change("search_terms.txt", "\n".join(["a b c d"] * 6))
        self.assertTrue(any("21 words" in e for e in self.errors()))

    def test_captions_and_trailer_lines(self):
        self.change("captions.txt", "x" * 200)
        self.assertEqual(self.errors(), [])
        self.change("captions.txt", "x" * 201)
        self.assertTrue(any("limit 200" in e for e in self.errors()))
        self.change("captions.txt", "\n".join(f"c{n}" for n in range(11)))
        self.assertTrue(any("11 captions" in e for e in self.errors()))
        self.write("en-US", GOOD)
        self.change("trailer.txt", "one line")
        self.assertTrue(any("want 9" in e for e in self.errors()))

    def test_art_is_not_a_language_and_has_fixed_sizes(self):
        art = self.store / "art"
        art.mkdir()
        self.assertEqual(self.errors(), [])
        (art / "hero.png").write_bytes(b"not a png")
        self.assertTrue(any("3840×2160" in e for e in self.errors()))

    def test_name_and_one_line_fields(self):
        self.change("name.txt", "Editor")
        self.assertTrue(any("must contain Text³" in e for e in self.errors()))
        self.change("name.txt", "Text³")
        self.change("short_description.txt", "a\nb")
        self.assertTrue(any("one line" in e for e in self.errors()))
        self.change("short_description.txt", "x" * 271)
        self.assertTrue(any("270" in e for e in self.errors()))

    def test_empty_and_not_utf8(self):
        self.change("description.txt", "  ")
        self.assertTrue(any("description.txt: empty" in e for e in self.errors()))
        (self.store / "en-US" / "copyright.txt").write_bytes(b"\xff\xfe")
        self.assertTrue(any("not UTF-8" in e for e in self.errors()))

    def test_screenshot_must_be_a_png(self):
        shots = self.store / "en-US" / "screenshots"
        shots.mkdir()
        (shots / "1.png").write_bytes(b"nope")
        self.assertTrue(any("not a PNG" in e for e in self.errors()))


if __name__ == "__main__":
    unittest.main()
