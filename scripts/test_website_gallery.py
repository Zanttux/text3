#!/usr/bin/env python3
"""Tests of the theme gallery, website/gallery.py (#1015):
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import os
import re
import sys
import tempfile
import unittest
from unittest import mock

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

    def test_what_the_app_would_read_differently(self):
        # The app ends a line only at \n: this canvas is a comment there.
        self.refused(GOOD.replace("canvas = ", "# note\rcanvas = "), "is not allowed")
        self.assertEqual(parse(GOOD.replace("\n", "\r\n")).name, "Plum Dusk")
        self.refused(GOOD + "backgrund = #000000\n", "unknown key backgrund")
        with open(os.path.join(ROOT, "crates", "text3-app", "src", "themes.rs"), encoding="utf-8") as f:
            keys = re.search(r"COLOUR_KEY_ORDER: [^=]*= \[(.*?)\]", f.read(), re.S)[1]
        self.assertEqual(re.findall(r'"([a-z-]+)"', keys), list(gallery.KEYS))
        # Without a warning colour the app tints matches with its own.
        bare = re.sub(r"(match|warning) = .*\n", "", GOOD)
        self.refused(bare.replace("#e8e2ee", "#c8c0d0"), "text on match")

    def test_every_text_is_readable_on_its_background(self):
        for line, why in (("gutter = #a99fb6", "muted on gutter"), ("statusbar = #e8e2ee", "text on statusbar"),
                          ("sidebar = #e8e2ee", "text on sidebar"), ("tab-active = #e8e2ee", "text on tab-active"),
                          ("tab-inactive = #a99fb6", "muted on tab-inactive")):
            self.refused(GOOD + line + "\n", why)
        self.refused(GOOD.replace("current-line = #2a2432", "current-line = #5a5066"), "on current-line")

    def test_a_name_must_be_visible(self):
        self.refused(GOOD.replace("Plum Dusk", "…"), "the name must")
        self.refused(GOOD.replace("Plum Dusk", "Plum\u3164"), "is not allowed")

    def test_the_site_is_built_without_a_bad_theme(self):
        with tempfile.TemporaryDirectory() as d:
            for file, text in (("a.theme", GOOD), ("b.theme", "?"), (".DS_Store", "x")):
                with open(os.path.join(d, file), "w", encoding="utf-8") as f:
                    f.write(text)
            themes, errors = gallery.load(d)
            self.assertEqual(([t.file for t in themes], len(errors)), (["a.theme"], 1))
            with mock.patch("sys.stderr") as err:
                self.assertEqual([t.file for t in build.usable_themes(d)], ["a.theme"])
            self.assertIn("::warning::themes/b.theme", "".join(c.args[0] for c in err.write.call_args_list))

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
        self.assertGreaterEqual(len(themes), 10)
        page = build.themes_page(build.T["en"], themes)
        for t in themes:
            self.assertIn(f'href="themes/{t.file}" download', page)
        self.assertEqual(page.count("<h1>"), 1)
        self.assertNotIn("<script", page)
        self.assertNotIn("url(", page)
        self.assertIn('href="./#speed"', page)
        # The themes come first (#1148): only the title and a link before them.
        top = page[page.index("<h1>"):page.index('<ul class="themes">')]
        self.assertEqual(re.sub(r"<[^>]*>", " ", top).split(), ["Themes", "How", "to", "install"])
        self.assertIn('<section id="install">', page)
        self.assertIn('<link rel="canonical" href="https://text3.app/themes.html">', page)
        self.assertIn('href="themes.html"', build.page(build.T["en"], "v1.2.3"))

    def test_the_preview(self):
        t = parse(GOOD.replace("keyword = #d3a1f5", "keyword = #d3a1f5 bold italic"))
        out = gallery.preview(t)
        self.assertIn('class="p-keyword bold italic"', out)
        # Every syntax colour is in the code, and style.css draws it.
        with open(os.path.join(ROOT, "website", "style.css"), encoding="utf-8") as f:
            css = f.read()
        for key in gallery.SYNTAX + ("match", "selection", "muted"):
            self.assertRegex(out, f'class="p-{key}[ "]')
            self.assertIn(f".p-{key} {{", css)
        for key in re.findall(r"var\(--p-([a-z-]+)\)", css):
            self.assertIn(key, gallery.PREVIEW)
        # Only checked colours and the lengths of our own words.
        for style in re.findall(r'style="([^"]*)"', out):
            self.assertRegex(style, r"\A(--p-[a-z-]+:#[0-9a-f]{6}(;|\Z))+\Z|\Awidth:[0-9]+px\Z")
        # As in the app, marks between words are muted; words are not.
        plain = re.sub(r"<span class=.*?</span>", "", re.search(r'<div class="pv-code">(.*?)</div>', out)[1])
        self.assertNotRegex(re.sub(r"<[^>]*>|&[a-z#0-9]+;", "", plain), r"[^\w\s]")
        self.assertNotRegex(out, r'class="p-muted">[^<]*\w')
        for line in gallery.CODE:
            self.assertLessEqual(sum(len(t if isinstance(t, str) else t[1]) for t in line), 34)

    def test_light_and_dark_in_turns(self):
        light = GOOD.replace("dark = true", "dark = false")
        def kinds(some):
            return "".join("D" if t.dark else "L" for t in gallery.arranged([parse(x) for x in some]))
        self.assertEqual(kinds([GOOD] * 3 + [light] * 3), "LDDLLD")
        self.assertEqual(kinds([GOOD] * 3 + [light]), "LDDD")
        self.assertEqual(kinds([]), "")

    def test_no_name_of_the_wiki_example(self):
        # People keep that file in the folder a download goes to.
        with open(os.path.join(ROOT, "docs", "wiki", "examples", "harbour-night.theme"), encoding="utf-8") as f:
            name = re.search(r"^name = (.*)$", f.read(), re.M)[1]
        for t in gallery.checked():
            self.assertNotEqual(t.file, "harbour-night.theme")
            self.assertNotEqual(t.name.casefold(), name.strip().casefold())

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
