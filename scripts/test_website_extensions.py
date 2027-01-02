#!/usr/bin/env python3
"""Tests of the extensions page, website/extensions.py (#1146):
python3 -m unittest discover -s scripts -p 'test_*.py'."""

import os
import re
import shutil
import sys
import tempfile
import unittest
import zipfile
from unittest import mock

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "website"))
import build  # noqa: E402
import extensions  # noqa: E402
import gallery  # noqa: E402


class Case(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.root = os.path.join(t.name, "packages")
        self.dir = os.path.join(self.root, "log-files")
        shutil.copytree(os.path.join(extensions.PACKAGES, "log-files"), self.dir)

    def put(self, path, data):
        path = os.path.join(self.dir, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data if isinstance(data, bytes) else data.encode())

    def change(self, path, old, new):
        with open(os.path.join(self.dir, path), encoding="utf-8") as f:
            text = f.read()
        self.assertIn(old, text)
        self.put(path, text.replace(old, new))


class Rules(Case):
    def refused(self, why):
        with self.assertRaisesRegex(gallery.Bad, why):
            extensions.read(self.dir)

    def test_a_good_package(self):
        p = extensions.read(self.dir)
        self.assertEqual((p.id, p.info["name"], p.licence), ("log-files", "Log files", "CC0-1.0"))
        self.assertEqual(p.languages, [("Log", ["*.log"])])

    def test_the_manifest(self):
        for old, new, why in (
            ("# licence: CC0-1.0", "", "licence"), ("CC0-1.0", "GPL-3.0", "licence"),
            ("format = 1", "format = 2", "format"), ("name = Log files", "name =", "name with"),
            ("name = Log files", "name = " + "x" * 41, "name with"), ("author = Text³ project", "", "author with"),
            ("version = 1.0", "version = 1.0\nrun = sh", "unknown"), ("version = 1.0", "version = 1\nversion = 2", "twice"),
            ("version = 1.0", "nonsense", "expected key = value"),
            # The app reads no comment after a value and no quotes inside one.
            ("name = Log files", "name = Log # files", "name has"), ("name = Log files", 'name = a "b"', "name has"),
            ("name = Log files", 'name = "a', "name has"), ("name = Log files", "name = [a]", "name has"), ("Log files", "Log \u202efiles", "is not allowed"),
        ):
            with self.subTest(new=new):
                self.change("package.toml", old, new)
                self.refused(why)
                shutil.copy(os.path.join(extensions.PACKAGES, "log-files", "package.toml"), self.dir)

    def test_code_is_not_shared_here_yet(self):
        # The app installs such a package (#1209); the page shares data only.
        for old, new in (("format = 1", "format = 1\napi = 1"), ("format = 1", "format = 1\ncommand.1 = Shout")):
            with self.subTest(new=new):
                self.change("package.toml", old, new)
                self.refused("text commands cannot be shared")
                shutil.copy(os.path.join(extensions.PACKAGES, "log-files", "package.toml"), self.dir)
        self.put("code/commands.wasm", b"\0asm\x01\0\0\0")
        self.refused("text commands cannot be shared")

    def test_files_that_do_not_belong(self):
        for path in ("run.sh", "languages/x.sh", "languages/A.language", "themes/con.theme", "recipes/a b.t3recipe.json"):
            with self.subTest(path=path):
                self.put(path, "x")
                self.refused("does not belong|a file here is named")
                os.remove(os.path.join(self.dir, path))

    def test_limits(self):
        self.put("languages/big.language", "#" * (64 * 1024 + 1))
        self.refused("larger than 64 KB")
        os.remove(os.path.join(self.dir, "languages", "big.language"))
        for n in range(64):
            self.put(f"languages/x{n}.language", f"name = X{n}")
        self.refused("more than 64 files")

    def test_links_and_folders(self):
        os.symlink("log.language", os.path.join(self.dir, "languages", "b.language"))
        self.refused("not a plain file")
        os.remove(os.path.join(self.dir, "languages", "b.language"))
        os.mkdir(os.path.join(self.dir, "languages", "c.language"))
        self.refused("not a plain file")

    def test_broken_parts(self):
        good = '{"version": 1, "name": "A", "steps": [{"id": "lines.unique"}]}'
        self.put("recipes/a.t3recipe.json", good)
        self.assertEqual(extensions.read(self.dir).recipes, ["A"])
        for text in ("{}", "[]", '{"name": "x"}', good.replace("1", "2"), good.replace("1", "true"),
                     good.replace('"A"', '" "'), good.replace('"A"', "1"), good.replace("A", "A" * 101),
                     good.replace('[{"id": "lines.unique"}]', "{}")):
            with self.subTest(text=text):
                self.put("recipes/a.t3recipe.json", text)
                self.refused("not a recipe")
        # JSON can spell what the file itself may not hold; a lone surrogate
        # would stop the site's build when the page is written.
        for escape in ("\\ud800", "\\u202e", "\\u0000", "\\n"):
            with self.subTest(escape=escape):
                self.put("recipes/a.t3recipe.json", good.replace('"A"', f'"A{escape}"'))
                self.refused("is not allowed")
        os.remove(os.path.join(self.dir, "recipes", "a.t3recipe.json"))
        self.put("languages/b.language", "name = B\nkeyword = x")
        self.refused("b.language: unknown key 'keyword'")
        # The app refuses a .zip packed more than 100 to 1.
        self.put("languages/b.language", "name = B\n" + "#" * 60000)
        self.refused("repeats too much")
        os.remove(os.path.join(self.dir, "languages", "b.language"))
        # A preview puts a theme's colours in a style attribute.
        self.put("themes/a.theme", "canvas = #000000;x:url(//a)")
        self.refused("themes/a.theme: line 1: canvas needs a colour")

    def test_empty(self):
        shutil.rmtree(os.path.join(self.dir, "languages"))
        self.refused("at least one")

    def test_the_site_is_built_without_a_bad_package(self):
        shutil.copytree(self.dir, os.path.join(self.root, "same-name"))
        os.mkdir(os.path.join(self.root, "Bad\n::error::x"))
        with mock.patch("sys.stderr") as err:
            self.assertEqual([p.id for p in build.usable_extensions(self.root)], ["log-files"])
        said = "".join(c.args[0] for c in err.write.call_args_list)
        self.assertIn("already used by log-files", said)
        self.assertNotIn("\n::error", said)


class Page(Case):
    def page(self, packages, tag="v0.2.7"):
        return build.extensions_page(build.T["en"], packages, {p.id: 1234 for p in packages}, tag)

    def test_every_package_is_accepted_and_on_the_page(self):
        packages, errors = extensions.load()
        self.assertEqual(errors, [])
        self.assertGreaterEqual(len(packages), 5)
        page = self.page(packages)
        for p in packages:
            self.assertIn(f'href="extensions/{p.id}.zip" download', page)
            self.assertIn(extensions.sha256(p.files), page.replace(" ", ""))
        page.encode()
        self.assertEqual(page.count("<h1>"), 1)
        self.assertEqual(page.lower().count("<script"), 1)
        self.assertIn('<script src="extensions.js" defer></script>', page)
        for text in ("url(", "http-equiv"):
            self.assertNotIn(text, page)
        self.assertIn('<a href="extensions.html" aria-current="page">', page)
        self.assertIn('href="extensions.html"', build.page(build.T["en"], "v1.2.3"))
        self.assertIn('href="extensions.html"', build.themes_page(build.T["en"], []))

    def test_which_version_it_needs(self):
        page = self.page([])
        self.assertIn("nightly build</a>.", page)
        # Before the packages, not after a download (#1148).
        self.assertLess(page.index("nightly build"), page.index("<h1>"))
        for tag in ("v0.2.8", "v0.10.0", "v1.0.0"):
            page = self.page([], tag)
            self.assertIn("newer than 0.2.7", page)
            self.assertNotIn("nightly", page)

    def test_every_package_shows_what_it_does(self):
        packages, _ = extensions.load()
        shown = extensions.samples()
        # Made by a test of the app; a theme shows itself.
        self.assertEqual(sorted(shown), sorted(p.id for p in packages if not p.themes))
        for p in packages:
            with self.subTest(package=p.id):
                picture = extensions.window(p, shown.get(p.id))
                self.assertIn('class="pv"', picture)
                card = extensions.card(p, 1, shown.get(p.id))
                self.assertIn(picture, card)
                self.assertIn('class="bit"', card)
                # Without the script the tile itself says everything.
                plain = re.sub(r"<template>.*</template>", "", card, flags=re.S)
                for text in (p.info["description"], p.info["author"], p.licence, "Details and SHA-256"):
                    self.assertIn(extensions.e(text), plain)
                # A theme has its own colours, the others the app's.
                self.assertEqual('style="--p-' in plain, bool(p.themes))
        recipe = next(p for p in packages if p.recipes)
        both = extensions.window(recipe, shown[recipe.id])
        self.assertNotIn("aria-hidden", both)
        self.assertLess(both.index("Before"), both.index("After"))

    def test_sharing_is_offered_before_the_packages(self):
        page = self.page(extensions.load()[0])
        self.assertLess(page.index('href="#share"'), page.index('<ul class="wall'))
        self.assertIn('<section id="share">', page)
        self.assertIn("issues/new?template=share-extension.yml", page)

    def test_texts_are_escaped(self):
        self.change("package.toml", "Log files", "<b>&'")
        self.change("package.toml", "Text³ project", "<script>x</script>")
        self.change("languages/log.language", "extensions = log", 'extensions = <i>"')
        out = extensions.card(extensions.read(self.dir), 1)
        for text in ("<script", "<i>", "<b>&"):
            self.assertNotIn(text, out)
        self.assertIn("&lt;b&gt;&amp;&#x27;", out)
        self.assertIn("*.&lt;i&gt;&quot;", out)

    def test_many_file_types_are_counted(self):
        self.change("languages/log.language", "extensions = log", "extensions = .a b c d e f g h i j")
        self.assertIn("(*.a, *.b, *.c, *.d, *.e, *.f, *.g, *.h and 2 more)", extensions.card(extensions.read(self.dir), 1))

    def test_the_zip(self):
        p = extensions.read(self.dir)
        a, b = os.path.join(self.root, "a.zip"), os.path.join(self.root, "b.zip")
        self.assertEqual(extensions.write_zip(p, a), os.path.getsize(a))
        os.utime(os.path.join(self.dir, "package.toml"), (1, 1))
        extensions.write_zip(extensions.read(self.dir), b)
        with open(a, "rb") as x, open(b, "rb") as y:
            self.assertEqual(x.read(), y.read())
        with zipfile.ZipFile(a) as z:
            self.assertEqual(z.namelist(), ["log-files/languages/log.language", "log-files/package.toml"])

    def test_published_and_the_form_offers_the_licences(self):
        def read(*path):
            with open(os.path.join(ROOT, *path), encoding="utf-8") as f:
                return f.read()
        workflow = read(".github", "workflows", "pages.yml")
        for text in ("- examples/extensions/**", "website/extensions.html", "website/extensions.js", "cp website/extensions/*.zip _site/extensions/"):
            self.assertIn(text, workflow)
        form = read(".github", "ISSUE_TEMPLATE", "share-extension.yml")
        self.assertEqual(re.findall(r"^        - ([A-Z][\w.-]+)$", form, re.M), list(gallery.LICENCES))


if __name__ == "__main__":
    unittest.main()
