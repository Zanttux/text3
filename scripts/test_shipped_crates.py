#!/usr/bin/env python3
"""The notices file and the SBOM list what the app links, not what another
workspace member uses (#1207), with the features it is built with (#1219).
`Features` runs cargo metadata on this workspace; the rest needs no cargo."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPTS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, SCRIPTS)
import package  # noqa: E402
from sbom import linked  # noqa: E402


def node(name, deps=(), dev=()):
    return {
        "id": name,
        "deps": [{"pkg": d, "dep_kinds": [{"kind": None}]} for d in deps]
        + [{"pkg": d, "dep_kinds": [{"kind": "dev"}]} for d in dev],
    }


META = {
    "packages": [{"id": n, "name": n} for n in ("text3-app", "text3-io", "text3-sandbox", "egui", "engine", "helper")],
    "workspace_members": ["text3-app", "text3-io", "text3-sandbox"],
    "resolve": {
        "nodes": [
            node("text3-app", ["text3-io"], dev=["helper"]),
            node("text3-io", ["egui"]),
            node("text3-sandbox", ["engine"]),
            node("egui"),
            node("engine"),
            node("helper"),
        ]
    },
}


class ShippedCrates(unittest.TestCase):
    def test_only_what_the_app_links(self):
        self.assertEqual(linked(META), {"text3-app", "text3-io", "egui"})

    def test_no_app_is_an_error_not_an_empty_list(self):
        meta = dict(META, packages=[p for p in META["packages"] if p["name"] != "text3-app"])
        with self.assertRaises(SystemExit):
            linked(meta)


# The extension-code engine (ADR 0007), as the two lists name its crates.
ENGINE = {"tinywasm", "tinywasm-parser", "tinywasm-types", "wasmparser"}


def script(name, *args):
    subprocess.run(
        [sys.executable, os.path.join(SCRIPTS, name), *args], check=True, capture_output=True
    )


class Features(unittest.TestCase):
    """The engine is listed exactly when the feature is built in."""

    def listed(self, *args):
        """The names in the SBOM and in the notices written with `args`."""
        with tempfile.TemporaryDirectory() as tmp:
            bom, notices = os.path.join(tmp, "a.cdx.json"), os.path.join(tmp, "N.md")
            script("sbom.py", bom, *args)
            script("third-party-notices.py", notices, *args)
            with open(bom, encoding="utf-8") as f:
                in_bom = {c["name"] for c in json.load(f)["components"]}
            with open(notices, encoding="utf-8") as f:
                # "## name version"; the license texts' headings come later.
                head = f.read().split("\n# License texts\n")[0]
            in_notices = {l.split()[1] for l in head.splitlines() if l.startswith("## ")}
        self.assertEqual(in_bom, in_notices)
        return in_bom

    def test_a_default_build_lists_no_engine(self):
        names = self.listed()
        self.assertIn("eframe", names)
        self.assertEqual(names & ENGINE, set())

    def test_a_build_with_the_feature_lists_it(self):
        self.assertEqual(self.listed("--features", "extension-code") & ENGINE, ENGINE)
        both = self.listed("--features", "store,extension-code")
        self.assertEqual(both & ENGINE, ENGINE)


class Package(unittest.TestCase):
    """package.py hands both scripts the features of the build."""

    def commands(self, env):
        with mock.patch.dict(os.environ, env), mock.patch.object(package, "run") as run:
            package.shipped_lists("N.md", "a.cdx.json", "a-host")
        return [list(c.args[1:]) for c in run.call_args_list]

    def test_the_features_of_the_build(self):
        with mock.patch.dict(os.environ):
            os.environ.pop("TEXT3_CARGO_FEATURES", None)
            default = self.commands({})
        self.assertEqual(
            default,
            [
                ["scripts/third-party-notices.py", "N.md"],
                ["scripts/sbom.py", "a.cdx.json", "--target", "a-host"],
            ],
        )
        for command in self.commands({"TEXT3_CARGO_FEATURES": "extension-code"}):
            self.assertEqual(command[-2:], ["--features", "extension-code"])


if __name__ == "__main__":
    unittest.main()
