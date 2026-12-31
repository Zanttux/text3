#!/usr/bin/env python3
"""The notices file and the SBOM list what the app links, not what another
workspace member uses (#1207). No cargo, no network."""

import unittest

from sbom import linked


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


if __name__ == "__main__":
    unittest.main()
