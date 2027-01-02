#!/usr/bin/env python3
"""Tests of the release-tag choice in website/build.py (#587):
python3 -m unittest discover -s scripts -p 'test_*.py'. No network: the
fetch and git helpers are replaced."""

import importlib.util
import os
import re
import subprocess
import unittest
from unittest import mock

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "website", "build.py")
_SPEC = importlib.util.spec_from_file_location("website_build", _PATH)
build = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(build)


def read_css():
    with open(os.path.join(os.path.dirname(_PATH), "style.css"), encoding="utf-8") as f:
        return f.read()


class TagRules(unittest.TestCase):
    def test_numeric_order_newest_first(self):
        self.assertEqual(
            build.newest_first(["v0.9.0", "v0.10.0", "v0.2.4", "v1.0.0", "v0.10.0"]),
            ["v1.0.0", "v0.10.0", "v0.9.0", "v0.2.4"],
        )

    def test_other_tags_ignored(self):
        for tag in ["nightly", "v1.0.0-rc1", "v1.0.0^{}", "v1.0", "1.0.0", "v1.0.0.1", "V1.0.0", ""]:
            with self.subTest(tag=tag):
                self.assertIsNone(build.release_key(tag))
        self.assertEqual(build.newest_first(["nightly", "v9.0.0-rc1", "v0.2.4^{}", "v0.2.3"]), ["v0.2.3"])

    def test_newline_and_non_ascii_digits_rejected(self):
        for tag in ["v0.2.4\n", "\nv0.2.4", "v0.2.4 ", "v０.2.4", "v0.٢.4", "v0.2.4³"]:
            with self.subTest(tag=tag):
                self.assertIsNone(build.release_key(tag))

    def test_refs_output_parsed(self):
        out = "abc\trefs/tags/v0.2.3\ndef\trefs/tags/v0.2.4\nfff\trefs/tags/nightly\n"
        self.assertEqual(build.tags_from_refs(out), ["v0.2.3", "v0.2.4", "nightly"])
        self.assertEqual(build.tags_from_refs("v0.1.0\nv0.2.0\n"), ["v0.1.0", "v0.2.0"])


class ApiChoice(unittest.TestCase):
    def test_drafts_and_empty_releases_skipped(self):
        releases = [
            {"tag_name": "nightly", "draft": False, "prerelease": True, "assets": [{}]},
            {"tag_name": "v0.3.0", "draft": True, "prerelease": True, "assets": [{}]},
            {"tag_name": "v0.2.5", "draft": False, "prerelease": True, "assets": []},
            {"tag_name": "v0.2.4", "draft": False, "prerelease": True, "assets": [{}]},
            {"tag_name": "v0.2.3", "draft": False, "prerelease": False, "assets": [{}]},
        ]
        self.assertEqual(build.newest_first(build.tags_from_api(releases)), ["v0.2.4", "v0.2.3"])


class Fallbacks(unittest.TestCase):
    def test_api_first(self):
        api = b'[{"tag_name": "v0.2.4", "draft": false, "assets": [{}]}]'
        with mock.patch.object(build, "fetch", return_value=api):
            self.assertEqual(build.latest_release([]), ("v0.2.4", "api"))

    def test_remote_skips_tags_without_a_release(self):
        refs = "a\trefs/tags/v0.2.1\nb\trefs/tags/v0.2.4\nc\trefs/tags/v0.2.5\n"
        errors = []
        with mock.patch.object(build, "fetch", side_effect=OSError("offline api")), \
                mock.patch.object(build, "git", return_value=refs), \
                mock.patch.object(build, "has_files", side_effect=lambda t: t != "v0.2.5"):
            self.assertEqual(build.latest_release(errors), ("v0.2.4", "remote"))
        self.assertEqual(errors[0][0], "api")

    def test_every_failure_reported_then_exit(self):
        failed = subprocess.CalledProcessError(128, ["git"], stderr="fatal: no network\n")
        with mock.patch.dict(os.environ, {"TEXT3_RELEASE_TAG": ""}), \
                mock.patch.object(build, "fetch", side_effect=OSError("offline")), \
                mock.patch.object(build, "git", side_effect=failed), \
                mock.patch("sys.stderr") as err, self.assertRaises(SystemExit):
            build.resolve_release()
        printed = "".join(c.args[0] for c in err.write.call_args_list)
        for source in ("api:", "remote:", "local:"):
            self.assertIn(source, printed)
        self.assertIn("fatal: no network", printed)

    def test_env_override_checked(self):
        with mock.patch.dict(os.environ, {"TEXT3_RELEASE_TAG": "v0.2.3"}):
            self.assertEqual(build.resolve_release(), ("v0.2.3", "env"))
        with mock.patch.dict(os.environ, {"TEXT3_RELEASE_TAG": "v0.2.3\n"}), self.assertRaises(SystemExit):
            build.resolve_release()


class Page(unittest.TestCase):
    def test_release_linked_before_nightly(self):
        html = build.page(build.T["en"], "v1.2.3")
        self.assertIn('<a class="btn primary" href="#download">Download Text³ 1.2.3</a>', html)
        download = html.index('id="download"')
        self.assertIn('href="https://github.com/Zanttux/text3/releases/tag/v1.2.3">Text³ 1.2.3<', html[download:])
        self.assertLess(html.index("/releases/tag/v1.2.3", download),
                        html.index("/releases/tag/nightly", download))
        self.assertNotIn("{version}", html)
        self.assertIn("1.2.3 pre-alpha", html)

    def test_platform_downloads_and_keyboard_entry(self):
        """#918: one ochre button, direct links to the release's files, and
        never /releases/latest (it skips pre-releases, and every Text³
        release is one)."""
        page = build.page(build.T["en"], "v1.2.3")
        self.assertEqual(page.count('class="btn primary"'), 1)
        self.assertNotIn("/releases/latest", page)
        for name in ("text3-1.2.3-windows-x86_64-setup.exe", "text3-1.2.3-windows-x86_64-portable.zip",
                     "text3-1.2.3-macos-aarch64.dmg", "text3-1.2.3-macos-aarch64-portable.zip",
                     "text3_1.2.3_amd64.deb", "text3-1.2.3-linux-x86_64-portable.tar.xz"):
            self.assertIn(f'href="{build.REPO}/releases/download/v1.2.3/{name}"', page)
        self.assertEqual(page.count("<h1>"), 1)
        self.assertIn('href="#content">Skip to content</a>', page)
        self.assertIn('<main id="content">', page)
        self.assertIn('tabindex="0" role="region" aria-label="All numbers"', page)
        self.assertNotIn("<script", page)

    def test_release_page_when_a_file_is_missing(self):
        names = ["text3-1.2.3-windows-x86_64-setup.exe"]
        self.assertFalse(build.links_ok("v1.2.3", names))
        self.assertTrue(build.links_ok("v1.2.3", None))
        files = [f for pair in build.dl_files("v1.2.3").values() for f in pair]
        self.assertTrue(build.links_ok("v1.2.3", files + ["SHA256SUMS"]))
        page = build.page(build.T["en"], "v1.2.3", direct=False)
        self.assertNotIn("/releases/download/", page)
        self.assertEqual(page.count(f'<a class="btn" href="{build.REPO}/releases/tag/v1.2.3">'), 6)

    def test_hero_caret(self):
        html = build.page(build.T["en"], "v1.2.3")
        self.assertIn('data.<span class="caret" aria-hidden="true"></span>', html)
        css = read_css()
        motion = css[css.index("@media (prefers-reduced-motion: no-preference)"):]
        self.assertIn(".caret { animation:", motion)
        self.assertNotIn("animation", css[:css.index("@media (prefers-reduced-motion: no-preference)")])
        self.assertIn("prefers-color-scheme: dark", css)


class NoOtherSites(unittest.TestCase):
    """PRIVACY.md: the page loads nothing from any other site. Links the
    visitor clicks may point anywhere; nothing is fetched by itself."""

    def requests(self, html):
        urls = re.findall(r'<(?:img|source|script|iframe|video|audio|embed|object)\b[^>]*?\s(?:src|srcset|data)="([^"]*)"', html)
        urls += [u for tag in re.findall(r"<link\b[^>]*>", html) if 'rel="canonical"' not in tag
                 for u in re.findall(r'href="([^"]*)"', tag)]
        return [part.strip().split(" ")[0] for u in urls for part in u.split(",")]

    def test_page_and_css_request_nothing_elsewhere(self):
        html = build.page(build.T["en"], "v1.2.3")
        urls = self.requests(html)
        self.assertIn("screenshots/markdown-light-1600.webp", urls)
        self.assertIn("screenshots/split-light-800.webp", urls)
        for url in urls:
            with self.subTest(url=url):
                self.assertNotRegex(url, r"^(?:[a-z]+:|//)")
        css = read_css()
        self.assertNotIn("@import", css)
        self.assertNotIn("url(", css)

    def test_every_local_file_is_published(self):
        """Each file the page loads is copied to the site by pages.yml."""
        root = os.path.join(os.path.dirname(_PATH), "..")
        with open(os.path.join(root, ".github", "workflows", "pages.yml"), encoding="utf-8") as f:
            workflow = f.read()
        html = build.page(build.T["en"], "v1.2.3")
        for url in set(self.requests(html)):
            with self.subTest(url=url):
                if url.startswith("screenshots/"):
                    self.assertTrue(os.path.exists(os.path.join(root, "docs", url)))
                    self.assertIn("docs/screenshots/*.webp" if url.endswith(".webp") else "docs/" + url, workflow)
                else:
                    self.assertIn(url, workflow)


class SearchEngines(unittest.TestCase):
    """#1320: every page is published, listed and names its own address."""

    def setUp(self):
        here = os.path.dirname(_PATH)
        self.files = {}
        for name in ["sitemap.xml", "robots.txt"] + [p["file"] for p in build.compare.PAGES]:
            with open(os.path.join(here, name), encoding="utf-8") as f:
                self.files[name] = f.read()
        with open(os.path.join(here, "..", ".github", "workflows", "pages.yml"), encoding="utf-8") as f:
            self.workflow = f.read()

    def test_every_page_is_in_the_sitemap(self):
        pages = ["index.html", "themes.html", "extensions.html"] + [p["file"] for p in build.compare.PAGES]
        self.assertEqual(self.files["sitemap.xml"], build.sitemap(pages))
        self.assertEqual(self.files["robots.txt"], build.ROBOTS)
        self.assertIn("Sitemap: https://text3.app/sitemap.xml", build.ROBOTS)
        for name in [*pages, "sitemap.xml", "robots.txt"]:
            self.assertIn("website/" + name, self.workflow)

    def test_committed_comparisons_are_build_output(self):
        sb = build.load_scoreboard()
        for p in build.compare.PAGES:
            html = build.compare_page(build.T["en"], p, sb)
            self.assertEqual(self.files[p["file"]], html, "run website/build.py and commit")
            self.assertIn(f'<link rel="canonical" href="https://text3.app/{p["file"]}">', html)
            self.assertIn(f'href="{p["file"]}"', build.page(build.T["en"], "v1.2.3", sb))

    def test_comparison_shows_every_test_also_those_lost(self):
        sb = build.load_scoreboard()
        for p in build.compare.PAGES:
            system = next(s for s in sb["systems"] if s["name"] == p["system"])
            table = build.compare.measured(p, sb)
            self.assertEqual(table.count('<th scope="row">'), len(sb["rows"]))
            for row in sb["rows"]:
                for name in ("Text³", p["name"]):
                    value = system["cells"][row]["all"][name].replace(" ", "&nbsp;")
                    self.assertIn(f"<td>{value}</td>", table)


class Ahead(unittest.TestCase):
    def test_tests_the_other_editor_won_lead_the_page(self):
        sb = {"rows": ["Start-up", "Typing latency", "Memory"], "systems": [{"name": "Windows", "cells": {
            "Start-up": {"all": {"Text³": "900 ms", "Notepad++": "1.1 s"}},
            "Typing latency": {"all": {"Text³": "15.4 ms", "Notepad++": "15.0 ms"}},
            "Memory": {"all": {"Text³": "92 MiB"}}}}]}
        self.assertEqual(
            build.compare.ahead(build.compare.PAGES[0], sb, build.num),
            ["These matter most to you, where it was ahead: typing latency (15.0 ms against 15.4 ms)."])


class StickyMenu(unittest.TestCase):
    """The menu stays at the top while the page scrolls (#1188)."""

    def setUp(self):
        self.css = read_css()

    def test_menu_stays_and_leaves_room_for_headings(self):
        block = re.search(r"@media \(min-height: 30rem\) \{\n(.*?)\n\}", self.css, re.S)
        self.assertIsNotNone(block, "only where the window is tall enough")
        self.assertRegex(block[1], r"header\.top \{ position: sticky; top: 0;")
        self.assertRegex(block[1], r"html \{ scroll-padding-top: 4rem; \}")

    def test_focus_in_the_menu_does_not_move_the_page(self):
        self.assertRegex(self.css, r"header\.top a \{ scroll-margin-top: -4rem; \}")

    def test_theme_change_is_drawn_under_the_menu(self):
        self.assertRegex(self.css, r"header\.top \{[^}]*view-transition-name: top;")

    def test_skip_link_above_the_menu(self):
        skip = int(re.search(r"\.skip \{[^}]*z-index: (\d+)", self.css)[1])
        menu = int(re.search(r"position: sticky; top: 0; z-index: (\d+)", self.css)[1])
        self.assertGreater(skip, menu)


class SigningNotes(unittest.TestCase):
    def test_readme_and_website_say_the_same(self):
        """#372: the README's signing list is the website's, per platform."""
        path = os.path.join(os.path.dirname(_PATH), "..", "README.md")
        with open(path, encoding="utf-8") as f:
            readme = " ".join(f.read().split())
        notes = [(card[0], card[-1]) for card in build.T["en"]["dl_cards"]]
        self.assertEqual({name for name, _ in notes}, {"macOS", "Windows", "Linux"})
        for name, text in notes:
            with self.subTest(platform=name):
                # The README continues the sentence after a colon, so its
                # first letter is lower case; the website card starts one.
                self.assertIn(f"- **{name}**: {text[0].lower()}{text[1:]}", readme)


class Speed(unittest.TestCase):
    """#739: the "Fast and light" section is the README scoreboard's data
    as a table (cards on phones), rank in text, reasons with issue links;
    no hand-written numbers and no build without the data."""

    SB = {"rows": ["Start-up", "Typing latency"], "page": "docs/PERFORMANCE.md",
          "systems": [{"name": "Linux", "editors": 8, "machine": "VM, no GPU",
                       "date": "2026-12-06", "version": "0.2.4", "commit": "abc",
                       "cells": {"Start-up": {"rank": 1, "of": 8, "value": "124 ms",
                                              "other_word": "next", "other": "Geany",
                                              "other_value": "126 ms", "reason": None},
                                 "Typing latency": {"rank": 7, "of": 8, "value": "18 ms",
                                                    "other_word": "best",
                                                    "other": "Mousepad",
                                                    "other_value": "7.2 ms", "reason": 1}}}],
          "reasons": [{"system": "Linux", "row": "Typing latency",
                       "text": "no GPU (#742, #741)"}]}

    def test_table_from_data(self):
        html = build.page(build.T["en"], "v1.2.3", self.SB)
        speed = html[html.index('id="speed"'):html.index('id="features"')]
        self.assertIn("<caption>Latest runs: Linux 2026-12-06 · Text³ 0.2.4</caption>", speed)
        self.assertIn('<th scope="row">Typing latency</th>', speed)
        self.assertIn('<span class="rank r1" aria-hidden="true">1</span>', speed)
        self.assertIn('<span class="vh">Rank 7 of 8: </span><strong>18&nbsp;ms</strong>'
                      '<sup><a href="#why-1" aria-label="Reason 1">1</a></sup>', speed)
        self.assertIn('<li id="why-1"><strong>Linux · Typing latency:</strong> no GPU ('
                      '<a href="https://github.com/Zanttux/text3/issues/742">#742</a>, '
                      '<a href="https://github.com/Zanttux/text3/issues/741">#741</a>)</li>',
                      speed)
        self.assertIn('class="scroll"', speed)
        self.assertIn('<details class="all">', speed)
        self.assertIn('<i class="me" style="width:100.0%">', speed)  # Text³ 18 ms vs best 7.2 ms
        self.assertIn('<i style="width:40.0%">', speed)

    def test_bars_scale_with_values(self):
        sb = build.load_scoreboard()
        html = build.page(build.T["en"], "v1.2.3", sb)
        # Every system and test has a bar pair; the larger value is full width,
        # and both are when the two values are shown as equal ("15 ms" twice).
        cells = [s["cells"][r] for s in sb["systems"] for r in sb["rows"] if s["cells"].get(r)]
        pairs = len(cells)
        ties = sum(1 for c in cells if build.num(c["value"]) == build.num(c["other_value"]))
        speed = html[html.index('id="speed"'):html.index('id="features"')]
        self.assertEqual(speed.count('<i class="me"'), pairs)
        self.assertEqual(speed.count('width:100.0%'), pairs + ties)

    def test_numbers_band_shows_the_runner_up(self):
        """The big figures carry their proof: rank, the next or best editor
        and a bar pair, all from the data (#918 review)."""
        html = build.page(build.T["en"], "v1.2.3", self.SB)
        band = html[html.index('<section class="stats"'):html.index('id="speed"')]
        self.assertIn('<h2 id="stats-h" class="eyebrow">Measured, not claimed</h2>', band)
        self.assertIn('<p class="num">124<span>&nbsp;ms</span></p>', band)
        self.assertIn('<span class="rank r1" aria-hidden="true">1</span>Linux · 1st of 8', band)
        self.assertIn('<p class="runner">Next best: 126 ms Geany</p>', band)
        self.assertIn('<i class="me" style="width:98.4%">', band)

    def test_bars_share_a_unit(self):
        """"1.1 s" against "750 ms" is the longer bar (Linux, Open a 10 MB file)."""
        self.assertEqual(build.num("1.1 s"), 1100)
        self.assertEqual(build.num("750 ms"), 750)
        self.assertEqual(build.num("2 GiB"), 2048)
        with self.assertRaises(SystemExit):
            build.num("3 parsecs")
        cell = {"rank": 2, "of": 8, "value": "1.1 s", "other": "Geany", "other_value": "750 ms"}
        bars = build.bar_cell(build.T["en"], "Linux", cell)
        self.assertIn('<i class="me" style="width:100.0%">', bars)
        self.assertIn('<i style="width:68.2%">', bars)

    def test_committed_data_renders(self):
        sb = build.load_scoreboard()
        html = build.page(build.T["en"], "v1.2.3", sb)
        self.assertEqual(html.count('<th scope="row">'), len(sb["rows"]))
        self.assertEqual(html.count('<li id="why-'), len(sb["reasons"]))

    def test_committed_page_is_build_output(self):
        """website/index.html is what build.py writes for the release it links."""
        path = os.path.join(os.path.dirname(_PATH), "index.html")
        with open(path, encoding="utf-8") as f:
            committed = f.read()
        tag = re.search(r"/releases/tag/(v\d+\.\d+\.\d+)", committed).group(1)
        self.assertEqual(committed, build.page(build.T["en"], tag),
                         "run TEXT3_RELEASE_TAG=<tag> python3 website/build.py and commit")

    def test_missing_data_stops_the_build(self):
        with mock.patch("sys.stderr"), self.assertRaises(SystemExit):
            build.load_scoreboard(os.path.join(os.path.dirname(_PATH), "no-such.json"))


if __name__ == "__main__":
    unittest.main()
