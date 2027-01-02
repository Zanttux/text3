"""The script of the extensions page (#1325) in a real browser. Skipped
without Chrome."""
import html
import json
import os
import re
import shutil
import subprocess
import tempfile
import unittest

from test_website_gallery_browser import CHROME, ROOT, build
import extensions

PROBE = """<script>addEventListener("load", () => {
const $ = (s, from = document) => from.querySelector(s);
const state = () => ({on: $(".stage .name").textContent, get: $(".stage .get-it").getAttribute("href"),
  tab: $(".stage .pv-tabs .now").textContent, own: $(".stage").style.cssText !== "", said: $(".said").textContent,
  open: $(".stage details").open, pressed: [...document.querySelectorAll(".try[aria-pressed=true]")].map(b => b.closest(".tile").dataset.id),
  buttons: document.querySelectorAll(".try:not([hidden])").length});
const out = [state()];
for (const act of ACTS) { act($); out.push(state()); }
document.documentElement.dataset.out = JSON.stringify(out);
});</script>"""


@unittest.skipUnless(CHROME, "needs Chrome or Chromium")
class Browser(unittest.TestCase):
    def run_page(self, acts):
        packages, _ = extensions.load()
        page = build.extensions_page(build.T["en"], packages, {p.id: 1 for p in packages}, "v1.2.3")
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as t:
            for name in ("extensions.js", "style.css"):
                shutil.copy(os.path.join(ROOT, "website", name), t)
            path = os.path.join(t, "extensions.html")
            with open(path, "w", encoding="utf-8") as f:
                f.write(page.replace("</body>", PROBE.replace("ACTS", "[" + ",".join(acts) + "]") + "</body>"))
            dom = subprocess.run(
                [CHROME, "--headless=new", "--disable-gpu", "--no-sandbox", f"--user-data-dir={t}/profile",
                 "--virtual-time-budget=3000", "--dump-dom", "file://" + path],
                capture_output=True, timeout=60, check=True).stdout.decode()
        found = re.search(r'data-out="([^"]*)"', dom)
        self.assertTrue(found, "the page's script stopped")
        return json.loads(html.unescape(found[1])), len(packages)

    def test_a_package_on_the_stage(self):
        def pick(id):
            return f'$ => $(".tile[data-id={id}] .try").click()'
        (start, opened, lists, themes, back, around), count = self.run_page([
            '$ => { $(".stage details").open = true; }', pick("list-tools"), pick("ledger-themes"), pick("server-config"),
            """$ => $(".steer [data-step='-1']").click()"""])
        self.assertEqual((start["on"], start["pressed"], start["buttons"]), ("Server configuration", ["server-config"], count))
        self.assertTrue(opened["open"])
        self.assertEqual((lists["on"], lists["get"], lists["tab"], lists["pressed"], lists["open"]),
                         ("List tools", "extensions/list-tools.zip", "Recipe: Clean list", ["list-tools"], False))
        self.assertRegex(lists["said"], rf"\AList tools, \d of {count}\Z")
        # A theme's colours come with it, and go with it.
        self.assertEqual((start["own"], themes["own"], back["own"]), (False, True, False))
        # Before the first comes the last.
        self.assertTrue(around["said"].endswith(f", {count} of {count}"))


if __name__ == "__main__":
    unittest.main()
