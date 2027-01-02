#!/usr/bin/env python3
"""website/gallery.js in a real browser (#1154): sorting, filters and trying
a theme on. Skipped without Chrome or Chromium. python3 -m unittest discover
-s scripts -p 'test_*.py'"""

import functools
import html
import http.server
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "website"))
import build  # noqa: E402
import gallery  # noqa: E402

CHROME = next(filter(None, map(shutil.which, ("google-chrome", "chromium", "chromium-browser"))), None) or next(
    filter(os.path.exists, ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"]), None)
PROBE = """<script>addEventListener("load", () => setTimeout(() => {
const $ = s => document.querySelector(s), all = s => [...document.querySelectorAll(s)];
const seen = () => all(".tile:not([hidden])").map(t => t.dataset.name);
const state = () => ({seen: seen(), said: $(".said").textContent, url: location.search, on: $(".stage .name").textContent,
  get: $(".stage .get-it").getAttribute("href"), back: getComputedStyle($(".stage")).backgroundColor,
  pressed: all(".try[aria-pressed=true]").length, tools: !$(".tools").hidden});
const out = [state()];
for (const act of ACTS) { act($, all); out.push(state()); }
document.documentElement.dataset.out = JSON.stringify(out);
}, 50));</script>"""


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


@unittest.skipUnless(CHROME, "needs Chrome or Chromium")
class Browser(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        t = tempfile.TemporaryDirectory()
        cls.addClassCleanup(t.cleanup)
        cls.dir = t.name
        for name in ("gallery.js", "extensions.js", "style.css"):
            shutil.copy(os.path.join(ROOT, "website", name), t.name)
        cls.themes = gallery.checked()
        for n, theme in enumerate(cls.themes):
            theme.likes = n % 3
            theme.added = f"2026-12-{10 + n}"
        cls.page = build.themes_page(build.T["en"], cls.themes)
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=t.name))
        cls.addClassCleanup(server.server_close)
        cls.addClassCleanup(server.shutdown)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        cls.port = server.server_address[1]

    def run_page(self, query="", acts=(), calm=True, window="800,600"):
        name = self.id().rsplit(".", 1)[1] + ".html"
        with open(os.path.join(self.dir, name), "w", encoding="utf-8") as f:
            f.write(self.page.replace("</body>", PROBE.replace("ACTS", "[" + ",".join(acts) + "]") + "</body>"))
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
            dom = subprocess.run(
                [CHROME, "--headless=new", "--disable-gpu", "--no-sandbox",
                 *(["--force-prefers-reduced-motion"] if calm else []), f"--user-data-dir={profile}", f"--window-size={window}", "--virtual-time-budget=3000", "--dump-dom",
                 f"http://127.0.0.1:{self.port}/{name}{query}"],
                capture_output=True, timeout=60, check=True).stdout.decode()
        found = re.search(r'data-out="([^"]*)"', dom)
        self.assertTrue(found, "the page's script stopped")
        return json.loads(html.unescape(found[1]))

    def test_filter_and_sort(self):
        by_name = sorted((t.name for t in self.themes), key=str.casefold)
        start, dark, name, liked, newest, back = self.run_page(acts=[
            '$ => $("[name=show][value=dark]").click()',
            '$ => { $("#sort").value = "name"; $("#sort").dispatchEvent(new Event("change", {bubbles: true})); }',
            '$ => { $("[name=show][value=all]").click(); $("#sort").value = "liked"; $("#sort").dispatchEvent(new Event("change", {bubbles: true})); }',
            '$ => { $("#sort").value = "newest"; $("#sort").dispatchEvent(new Event("change", {bubbles: true})); }',
            '$ => { $("#sort").value = "mixed"; $("#sort").dispatchEvent(new Event("change", {bubbles: true})); }'])
        self.assertTrue(start["tools"])
        self.assertEqual((sorted(start["seen"], key=str.casefold), start["said"], start["url"]), (by_name, "", ""))
        darks = [t.name for t in self.themes if t.dark]
        self.assertEqual(sorted(dark["seen"]), sorted(darks))
        self.assertEqual((dark["said"], dark["url"]), (f"{len(darks)} dark themes", "?show=dark"))
        self.assertEqual((name["seen"], name["url"]), ([n for n in by_name if n in darks], "?show=dark&sort=name"))
        likes = {t.name: t.likes for t in self.themes}
        self.assertEqual(liked["seen"], sorted(by_name, key=lambda n: -likes[n]))
        added = {t.name: t.added for t in self.themes}
        self.assertEqual(newest["seen"], sorted(by_name, key=lambda n: added[n], reverse=True))
        self.assertEqual((back["seen"], back["url"]), (start["seen"], ""))

    def test_try_a_theme_on(self):
        theme = next(t for t in self.themes if t.file == "ember.theme")
        start, tried, following, home = self.run_page(acts=[
            '$ => $(".tile[data-file=\\"ember.theme\\"] .try").click()',
            '$ => $(".steer [data-step=\\"1\\"]").click()',
            '$ => $(".steer [data-step=\\"-1\\"]").click()'])
        rgb = "rgb({}, {}, {})".format(*(int(theme.colours["canvas"][i:i + 2], 16) for i in (1, 3, 5)))
        self.assertEqual(start["pressed"], 1)
        self.assertEqual((tried["on"], tried["get"], tried["back"], tried["url"]),
                         ("Ember", "themes/ember.theme", rgb, "?theme=ember"))
        self.assertRegex(tried["said"], r"\AEmber, dark, \d+ of 10\Z")
        order = start["seen"]
        self.assertEqual(following["on"], order[(order.index("Ember") + 1) % len(order)])
        self.assertEqual((home["on"], home["pressed"]), ("Ember", 1))

    def test_quick_steps_are_all_taken(self):
        # A change still on its way does not undo later ones (#1154, G8).
        start, last = self.run_page(calm=False, acts=["""$ => {
              const late = []; document.startViewTransition = change => { late.push(change); };
              $(".tile[data-file=apricot\\\\.theme] .try").click();
              for (let i = 0; i < 4; i++) $(".steer [data-step='1']").click();
              late.forEach(change => change());
            }"""])
        order = start["seen"]
        self.assertEqual(last["on"], order[(order.index("Apricot") + 4) % len(order)])

    def test_the_keyboard_follows_to_the_stage(self):
        _, end = self.run_page(acts=["""$ => {
              document.body.style.paddingBottom = "3000px"; scrollTo(0, 1500);
              const b = $(".tile:last-child .try"); b.focus({preventScroll: true}); b.click();
              $(".said").textContent = document.activeElement.className + " " + (scrollY < 200);
            }"""])
        self.assertEqual(end["said"], "name true")

    def test_the_menu_stays_when_the_page_scrolls(self):
        # #1188; focus in the menu does not move the page. In a window lower
        # than 30rem the menu scrolls away.
        act = """$ => {
              document.body.style.paddingBottom = "3000px"; scrollTo(0, 900);
              const y = scrollY; $("header.top nav a").focus();
              $(".said").textContent = [y, scrollY, $("header.top").getBoundingClientRect().top].join(" ");
            }"""
        _, end = self.run_page(acts=[act], window="1000,900")
        self.assertEqual(end["said"], "900 900 0")
        _, low = self.run_page(acts=[act.replace('$("header.top nav a").focus();', "")], window="1000,450")
        self.assertEqual(low["said"], "900 900 -900")

    def test_the_colours_spread(self):
        start, tried = self.run_page(calm=False, acts=[
            # Headless Chrome draws no transition; what the page asks of it is checked.
            """$ => {
              document.startViewTransition = change => { change(); $(".said").textContent += " " +
                ["--x", "--y", "--r"].every(v => parseFloat(document.documentElement.style.getPropertyValue(v)) >= 0); };
              $(".tile[data-file=ember\\\\.theme] .try").click();
            }"""])
        self.assertTrue(tried["said"].endswith(" of 10 true"), tried["said"])
        self.assertNotEqual(start["on"], "Ember")
        self.assertEqual((tried["on"], tried["url"]), ("Ember", "?theme=ember"))

    def test_a_link_to_a_theme(self):
        state, = self.run_page("?theme=apricot&show=light&sort=%3Cb%3E")
        self.assertEqual((state["on"], state["pressed"]), ("Apricot", 1))
        self.assertEqual(len(state["seen"]), sum(not t.dark for t in self.themes))
        # The theme on the stage is one of those shown.
        state, = self.run_page("?show=light")
        self.assertEqual(state["on"], state["seen"][0])
        state, = self.run_page("?theme=../x&show=none")
        self.assertEqual(len(state["seen"]), len(self.themes))


if __name__ == "__main__":
    unittest.main()
