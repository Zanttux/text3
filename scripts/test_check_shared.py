"""The automatic answer to a shared extension or theme (#1325)."""
import io
import os
import re
import unittest
import unittest.mock
import urllib.error
import warnings
import zipfile

import check_shared as shared
import extensions
import gallery

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LINK = "https://github.com/user-attachments/files/123/my-logs.zip"
GOOD = {
    "package.toml": "# licence: CC0-1.0\nformat = 1\nname = My logs\nversion = 1.0\ndescription = Colours\nauthor = A\n",
    "languages/my.language": "name = Mylog\nextensions = mylog\n",
}


def pack(files, top="my-logs/", **more):
    out = io.BytesIO()
    with warnings.catch_warnings(), zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        warnings.simplefilter("ignore")
        for path, text in [*files.items(), *more.get("extra", ())]:
            z.writestr(path if isinstance(path, zipfile.ZipInfo) else top + path, text)
    return out.getvalue()


def issue(files=f"[my-logs.zip]({LINK})"):
    return f"### Extension name\n\nMy logs\n\n### Author name, as shown on the website\n\nA\n\n### Files\n\n{files}\n\n### Your own work\n\n- [x] I made it"


class Packages(unittest.TestCase):
    def answer(self, data, body=None):
        asked = []
        text = shared.answer(body or issue(), lambda url: asked.append(url) or data)
        self.assertIn(asked, ([LINK], []))
        return text

    def refused(self, data, why):
        text = self.answer(data)
        self.assertIn("cannot be added yet", text)
        self.assertRegex(text, why)

    def test_a_good_package(self):
        for data in (pack(GOOD), pack(GOOD, top=""), pack({**GOOD, ".DS_Store": "x"})):
            text = self.answer(data)
            self.assertIn("My logs 1.0 by A, CC0-1.0", text)
            self.assertIn("Language: Mylog (*.mylog)", text)
            files = {k: v.encode() for k, v in GOOD.items()}
            self.assertIn("SHA-256: " + extensions.sha256(files), text)
            self.assertIn("A maintainer looks at it", text)

    def test_what_archivers_add_is_left_out(self):
        out = io.BytesIO(pack(GOOD))
        with zipfile.ZipFile(out, "a") as z:
            z.writestr("__MACOSX/my-logs/._package.toml", "x")
            z.writestr("my-logs/.DS_Store", "x")
            z.writestr("my-logs/languages/", "")
        self.assertIn("can be read", self.answer(out.getvalue()))

    def test_the_packages_of_the_page_pass_the_same_rules(self):
        for p in extensions.load()[0]:
            id, files = shared.read_zip(pack(p.files, p.id + "/"), "x.zip")
            self.assertEqual((id, extensions.check(id, files).info), (p.id, p.info))

    def test_what_is_refused(self):
        link = zipfile.ZipInfo("my-logs/languages/b.language")
        link.external_attr = 0o120777 << 16
        for data, why in (
            (b"not a zip", "cannot be read"), (pack(GOOD)[:-30], "cannot be read"), (b"", "cannot be read"),
            (b"x" * (shared.MAX_ZIP + 1), "larger than 2 MB"),
            (pack({}), "folder name|are needed"),
            (pack(GOOD, top="My Logs/"), "folder name"),
            (pack({**GOOD, "../../evil": "x"}), "does not belong"),
            (pack({**GOOD, "languages/../x.language": "x"}), "a file here is named"),
            (pack({**GOOD, "run.sh": "x"}), "does not belong"),
            (pack({**GOOD, "code/commands.wasm": "x"}), "cannot be shared"),
            (pack({**GOOD, "languages/big.language": "#" * 10_000_000}), "larger than 64 KB"),
            (pack({**GOOD, **{f"languages/x{n}.language": f"name = X{n}" for n in range(64)}}), "more than 64 files"),
            (pack({**GOOD, **{f"languages/x{n}.language": "" for n in range(400)}}), "more than 64 files"),
            (pack(GOOD, extra=[("package.toml", "x")]), "twice"),
            (pack(GOOD, extra=[(link, "/etc/passwd")]), "not a plain file"),
            (pack({**GOOD, "package.toml": GOOD["package.toml"].replace("CC0-1.0", "GPL")}), "licence"),
            (pack({**GOOD, "package.toml": GOOD["package.toml"].replace("My logs", "Log files")}), "already on the page"),
        ):
            with self.subTest(why=why):
                self.refused(data, why)

    def test_only_the_packing_the_app_reads(self):
        # Python does not limit how much these unpack to.
        for kind in (zipfile.ZIP_BZIP2, zipfile.ZIP_LZMA):
            out = io.BytesIO()
            with zipfile.ZipFile(out, "w", kind) as z:
                z.writestr("my-logs/package.toml", "#" * 1_000_000)
            with unittest.mock.patch("zipfile.ZipFile.open", side_effect=AssertionError("unpacked")):
                self.refused(out.getvalue(), "does not read")

    def test_a_file_that_is_gone(self):
        def gone(url):
            raise urllib.error.HTTPError(url, 404, "Not Found", None, None)
        self.assertIn("attach it again", shared.answer(issue(), gone))

    def test_only_what_github_stores_is_fetched(self):
        for link in ("https://a.example/x.zip", LINK.replace("github.com", "github.com.a.example"), LINK + "/../../x",
                     LINK.replace("https", "http"), LINK.replace("/files/123/", "/files/../"), "none"):
            with self.subTest(link=link):
                self.assertIn("nothing to check", shared.answer(issue(link), self.fail))
        self.assertIn("More than one", shared.answer(issue(LINK + " " + LINK.replace("123", "4")), self.fail))

    def test_words_of_a_stranger_stay_in_a_code_block(self):
        bad = "``` @Zanttux ![x](https://a.example/x.png) <img src=x>"
        for files in ({**GOOD, bad: "x"}, {**GOOD, "package.toml": GOOD["package.toml"].replace("Colours", bad)}):
            text = self.answer(pack(files))
            self.assertEqual(text.count("```"), 2)
            outside = re.sub(r"```text\n.*?\n```", "", text, flags=re.S)
            self.assertIn("Zanttux", text)
            for part in ("Zanttux", "a.example", "<img"):
                self.assertNotIn(part, outside)


class Themes(unittest.TestCase):
    def body(self, text):
        return f"### Theme name\n\nX\n\n### Theme file\n\n```ini\n{text}\n```\n\n### Your own work\n\n- [x] I"

    def test_themes(self):
        with open(os.path.join(gallery.THEMES, "ember.theme"), encoding="utf-8") as f:
            text = f.read()
        self.assertIn("already used", shared.answer(self.body(text)))
        own = re.sub(r"(?m)^name = .*$", "name = My Ünique Theme", text)
        self.assertIn("My Ünique Theme (", shared.answer(self.body(own)))
        self.assertIn("can be read", shared.answer(self.body(own).replace("\n", "\r\n")))
        self.assertIn("can be read", shared.answer(self.body(re.sub(r"(?m)^name = .*$", "name = 夜", text))))
        # A comment in the file is no heading of the form, a file name that
        # Windows keeps is not the sender's fault.
        self.assertIn("can be read", shared.answer(self.body("### Colours\n" + own)))
        self.assertIn("can be read", shared.answer(self.body(re.sub(r"(?m)^name = .*$", "name = Aux", text))))
        names = shared.taken_names()
        self.assertGreater(len(names), 4 + len(gallery.load()[0]) + 2)
        for name in ("Dark", "High Contrast", "Ledger Light"):
            self.assertIn("already used in Text³", shared.answer(self.body(re.sub(r"(?m)^name = .*$", "name = " + name, text))))
        self.assertIn("cannot be added yet", shared.answer(self.body("canvas = red")))
        self.assertIn("cannot be added yet", shared.answer(self.body("")))


class Posting(unittest.TestCase):
    def test_other_issues_get_no_answer(self):
        for body in ("", "It crashes", "### Files\n\nx", "### Extension name\n\nx"):
            self.assertIsNone(shared.answer(body, self.fail))

    def test_one_comment_however_often_it_is_edited(self):
        calls, there = [], []

        def api(path, data=None, method=None):
            calls.append((method, path))
            return there
        shared.post(7, "a", api)
        self.assertEqual(calls[-1], ("POST", "/issues/7/comments"))
        # Somebody else's comment with our mark is not ours to change.
        there.append({"id": 1, "user": {"login": "x"}, "body": shared.MARK})
        shared.post(7, "a", api)
        self.assertEqual(calls[-1][0], "POST")
        there.append({"id": 2, "user": {"login": "github-actions[bot]"}, "body": shared.MARK + "\na"})
        calls.clear()
        shared.post(7, "a", api)
        self.assertEqual([m for m, _ in calls], [None])
        shared.post(7, "b", api)
        self.assertEqual(calls[-1], ("PATCH", "/issues/comments/2"))

    def test_the_workflow_can_do_little(self):
        with open(os.path.join(ROOT, ".github", "workflows", "check-shared.yml"), encoding="utf-8") as f:
            text = f.read()
        self.assertEqual(re.findall(r"^ +(\S+: write)$", text, re.M), ["issues: write"])
        self.assertIn("\npermissions: {}\n", text)
        self.assertNotIn("secrets.", text)
        self.assertEqual(re.findall(r"run: (.*)", text), ["python3 scripts/check_shared.py"])
        for form, titles in (("share-extension.yml", ("Extension name", "Files")), ("share-theme.yml", ("Theme name", "Theme file"))):
            with open(os.path.join(ROOT, ".github", "ISSUE_TEMPLATE", form), encoding="utf-8") as f:
                labels = re.findall(r"^      label: (.*)$", f.read(), re.M)
            for title in titles:
                self.assertIn(title, labels)


if __name__ == "__main__":
    unittest.main()
