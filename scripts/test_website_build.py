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
        self.assertIn('href="https://github.com/Zanttux/text3/releases/tag/v1.2.3">Download Text³ 1.2.3<', html)
        self.assertLess(html.index("/releases/tag/v1.2.3", html.index('id="download"')),
                        html.index("/releases/tag/nightly", html.index('id="download"')))
        self.assertNotIn("{version}", html)

    def test_platform_downloads_and_keyboard_entry(self):
        page = build.page(build.T["en"], "v1.2.3")
        hero = page[page.index('<section class="hero band">'):page.index('<section class="stats')]
        for label in build.T["en"]["platforms"]:
            self.assertIn(f'href="{build.REPO}/releases/latest">{label}</a>', hero)
        self.assertEqual(hero.count("<h1>"), 1)
        self.assertIn('href="#content">Skip to content</a>', page)
        self.assertIn('<main id="content">', page)
        self.assertIn('tabindex="0" role="region" aria-label="Download"', page)
        self.assertEqual(page.count('class="feature-icon"'), len(build.T["en"]["feats"]))
        self.assertNotIn("<script", page)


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
        self.assertIn('class="score-cards"', speed)
        self.assertIn('<details class="all">', speed)
        self.assertIn('<i class="me" style="width:100.0%">', speed)  # Text³ 18 ms vs best 7.2 ms
        self.assertIn('<i style="width:40.0%">', speed)

    def test_bars_scale_with_values(self):
        sb = build.load_scoreboard()
        html = build.page(build.T["en"], "v1.2.3", sb)
        # Every system and test has a bar pair; the larger value is full width.
        pairs = sum(1 for s in sb["systems"] for r in sb["rows"] if s["cells"].get(r))
        self.assertEqual(html.count('<i class="me"'), pairs)
        self.assertEqual(html.count('width:100.0%'), pairs)

    def test_hero_typing_demo_has_static_text(self):
        html = build.page(build.T["en"], "v1.2.3")
        self.assertIn('class="typed"', html)
        self.assertIn("prefers-reduced-motion", open(os.path.join(os.path.dirname(_PATH), "style.css"), encoding="utf-8").read())
        self.assertNotIn("compare-window.svg", html)
        self.assertNotIn("TextEdit, CotEditor", html)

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
