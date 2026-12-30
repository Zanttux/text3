#!/usr/bin/env python3
"""Tests of the theme gallery, website/gallery.py (#1015):
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import os
import re
import sys
import tempfile
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "website"))
import build  # noqa: E402
import gallery  # noqa: E402

with open(os.path.join(ROOT, "themes", "plum-dusk.theme"), encoding="utf-8") as f:
    GOOD = f.read()


def parse(text, file="x.theme"):
    return gallery.parse(file, text if isinstance(text, bytes) else text.encode())


class Rules(unittest.TestCase):
    def refused(self, text, why, file="x.theme"):
        with self.assertRaisesRegex(gallery.Bad, why):
            parse(text, file)

    def test_a_good_theme(self):
        t = parse(GOOD + "# plain comment\n")
        self.assertEqual((t.name, t.author, t.licence, t.dark), ("Plum Dusk", "Text³ project", "CC0-1.0", True))

    def test_broken_files(self):
        self.refused(GOOD + "nonsense\n", "expected key = value")
        self.refused(GOOD.replace("#231e2a", "purple"), "canvas needs a colour")
        self.refused(GOOD.replace("#231e2a", "#231e2a;x:url(//a)"), "canvas needs a colour")
        self.refused(GOOD.replace("#231e2a", "#231e2a bold"), "canvas has a value")
        self.refused(GOOD + "canvas = #000000\n", "canvas is given twice")
        self.refused(re.sub(r"tag = .*\n", "", GOOD), "missing: tag")
        self.refused(GOOD.replace("dark = true", ""), "dark = true or")
        self.refused(GOOD.replace("name = Plum Dusk", ""), "the name must")
        self.refused(b"\xff" + GOOD.encode(), "not UTF-8")
        self.refused(GOOD + "#" * 9000, "larger than 8 KB")

    def test_unlicensed(self):
        self.refused(GOOD.replace("# licence: CC0-1.0", ""), "licence")
        self.refused(GOOD.replace("CC0-1.0", "GPL-3.0"), "licence")
        self.refused(GOOD.replace("# author: Text³ project", "# author:"), "author")

    def test_unreadable(self):
        self.refused(GOOD.replace("#e8e2ee", "#6a6472"), "low contrast: text on canvas is 2")
        self.refused(GOOD.replace("#46385f", "#e0d8ff"), "text on selection")
        self.refused(GOOD.replace("#9d93ab", "#4a4452"), "comment on canvas")

    def test_hidden_characters(self):
        for ch in "\u202e\u200b\u2066\x07\u2028\ue000":
            self.refused(GOOD.replace("Plum", "Pl" + ch + "um"), "is not allowed")

    def test_file_names(self):
        for file in ("X.theme", "a b.theme", "a.txt", "-a.theme", "a--b.theme", "../a.theme", "con.theme", "a.theme\n", "ä.theme"):
            self.refused(GOOD, "file name", file)

    def test_duplicates_and_links(self):
        with tempfile.TemporaryDirectory() as d:
            for file, text in (("a.theme", GOOD), ("b.theme", GOOD.replace("Plum Dusk", "PLUM dusk"))):
                with open(os.path.join(d, file), "w", encoding="utf-8") as f:
                    f.write(text)
            os.symlink(os.path.join(d, "a.theme"), os.path.join(d, "c.theme"))
            themes, errors = gallery.load(d)
            self.assertEqual([t.file for t in themes], ["a.theme"])
            self.assertEqual(errors, ["themes/b.theme: the name is already used by a.theme",
                                      "themes/c.theme: not a plain file"])
            with self.assertRaises(SystemExit):
                gallery.checked(d)


class Page(unittest.TestCase):
    def test_the_gallery_is_accepted_and_on_the_page(self):
        themes = gallery.checked()
        self.assertGreaterEqual(len(themes), 3)
        page = build.themes_page(build.T["en"], themes)
        for t in themes:
            self.assertIn(f'href="themes/{t.file}" download', page)
        self.assertEqual(page.count("<h1>"), 1)
        self.assertNotIn("<script", page)
        self.assertNotIn("url(", page)
        self.assertIn('href="./#speed"', page)
        self.assertIn('<link rel="canonical" href="https://text3.app/themes.html">', page)
        self.assertIn('href="themes.html"', build.page(build.T["en"], "v1.2.3"))

    def test_names_are_escaped(self):
        t = parse(GOOD.replace("Plum Dusk", "<b>&\"'").replace("Text³ project", "<script>x</script>"))
        out = gallery.card(t)
        self.assertNotIn("<b>", out)
        self.assertNotIn("<script", out)
        self.assertIn("&lt;b&gt;&amp;&quot;&#x27;", out)

    def test_published_and_the_form_offers_the_licences(self):
        def read(*path):
            with open(os.path.join(ROOT, *path), encoding="utf-8") as f:
                return f.read()
        workflow = read(".github", "workflows", "pages.yml")
        for text in ("- themes/**", "website/themes.html", "cp themes/*.theme _site/themes/"):
            self.assertIn(text, workflow)
        form = read(".github", "ISSUE_TEMPLATE", "share-theme.yml")
        self.assertEqual(re.findall(r"^        - ([A-Z][\w.-]+)$", form, re.M), list(gallery.LICENCES))


if __name__ == "__main__":
    unittest.main()
