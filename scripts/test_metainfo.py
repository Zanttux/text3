#!/usr/bin/env python3
"""Tests of the AppStream metainfo file (#378): it names the same app as
the desktop entry, is translated to every interface language, lists the
current release, and the .deb installs it. `appstreamcli` validates it
too where it is installed. Format: the AppStream specification 1.0,
"Desktop Applications" (freedesktop.org)."""

import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import package  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
APP_ID = "io.github.zanttux.text3"
METAINFO = ROOT / "packaging/linux" / f"{APP_ID}.metainfo.xml"
DESKTOP = ROOT / "packaging/linux" / f"{APP_ID}.desktop"
LANG = "{http://www.w3.org/XML/1998/namespace}lang"
# Languages whose region matters; the others use the language alone, so
# that de-AT finds the German text.
REGIONAL = {"pt-BR", "zh-CN", "zh-TW"}


def metainfo_languages():
    """xml:lang of every interface language but English, the untagged one."""
    names = {p.parent.name for p in ROOT.glob("locales/*/main.ftl")} - {"en-US"}
    return {n if n in REGIONAL else n.split("-")[0] for n in names}


class MetainfoTest(unittest.TestCase):
    def setUp(self):
        self.app = ET.parse(METAINFO).getroot()

    def test_same_app_as_the_desktop_entry(self):
        entry = dict(
            line.split("=", 1)
            for line in DESKTOP.read_text(encoding="utf-8").splitlines() if "=" in line
        )
        self.assertEqual(self.app.findtext("id"), entry["Icon"])
        self.assertEqual(self.app.findtext("launchable"), DESKTOP.name)
        self.assertEqual(self.app.findtext("name"), entry["Name"])
        self.assertEqual(self.app.findtext("provides/binary"), entry["Exec"].split()[0])

    def test_licence_matches_the_workspace(self):
        cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
        licence = re.search(r'^license = "([^"]+)"', cargo, re.M).group(1)
        self.assertEqual(self.app.findtext("project_license"), licence)

    def test_every_text_is_in_every_language(self):
        want = sorted(metainfo_languages())
        description = self.app.find("description")
        groups = [("summary", self.app), ("p", description)]
        groups += [("li", ul) for ul in description.findall("ul")]
        for tag, parent in groups:
            # An untagged (English) element, then its translations.
            texts = []
            for element in parent.findall(tag):
                self.assertTrue((element.text or "").strip())
                if element.get(LANG) is None:
                    texts.append([])
                else:
                    texts[-1].append(element.get(LANG))
            self.assertTrue(texts, tag)
            for found in texts:
                self.assertEqual(sorted(found), want, tag)

    def test_current_version_is_the_newest_release(self):
        # docs/RELEASE.md, release step 2.
        newest = self.app.find("releases/release")
        version = package.version()
        self.assertEqual(newest.get("version"), version)
        changelog = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
        date = re.search(rf"^## \[{re.escape(version)}\] — (\S+)", changelog, re.M)
        self.assertEqual(newest.get("date"), date.group(1))

    @unittest.skipUnless(shutil.which("appstreamcli"), "appstreamcli is not installed")
    def test_appstreamcli_accepts_it(self):
        done = subprocess.run(
            ["appstreamcli", "validate", "--no-net", str(METAINFO)],
            capture_output=True, text=True,
        )
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)


@unittest.skipIf(os.name == "nt", "the .deb is built on Linux")
class DebTest(unittest.TestCase):
    def test_deb_installs_metainfo_and_recommends_both_choosers(self):
        """linux_deb with a stand-in program and dpkg-deb."""
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp, "repo")
            (root / "target/release").mkdir(parents=True)
            (root / "target/release/text3").write_text("program")
            for name in ("packaging", "assets", "LICENSE"):
                (root / name).symlink_to(ROOT / name)
            installed = {}

            def dpkg_deb(*cmd):
                share = Path(cmd[-2], "usr/share")
                for path in share.rglob(f"{APP_ID}.*"):
                    installed[path.relative_to(share).as_posix()] = path.read_bytes()
                installed["control"] = Path(cmd[-2], "DEBIAN/control").read_text()

            with mock.patch.object(package, "ROOT", str(root)), \
                    mock.patch.object(package, "run", dpkg_deb), \
                    mock.patch.object(package.shutil, "which", return_value=None):
                package.linux_deb("1.2.3", "x86_64", tmp, str(ROOT / "LICENSE"))
        self.assertEqual(installed.get(f"metainfo/{METAINFO.name}"), METAINFO.read_bytes())
        self.assertIn(f"applications/{DESKTOP.name}", installed)
        recommends = re.search(r"^Recommends: (.+)$", installed["control"], re.M).group(1)
        self.assertIn("xdg-desktop-portal-gtk", recommends.split(", "))
        self.assertIn("zenity", recommends.split(", "))


if __name__ == "__main__":
    unittest.main()
