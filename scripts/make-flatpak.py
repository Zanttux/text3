#!/usr/bin/env python3
"""Write the Flatpak manifest of Text³ (#782, docs/RELEASE.md "Flatpak").

packaging/linux/flatpak.json says how to build and what the app may
reach; this adds the sources: Text³ itself (this folder, or a release tag
for Flathub) and every crate of Cargo.lock with its checksum, because
Flathub builds without a network.

Usage: scripts/make-flatpak.py OUTDIR [--tag vX.Y.Z]
Writes OUTDIR/io.github.zanttux.text3.json and OUTDIR/cargo-sources.json.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APP_ID = "io.github.zanttux.text3"
REPO = "https://github.com/Zanttux/text3.git"
CRATES_IO = "registry+https://github.com/rust-lang/crates.io-index"
VENDOR = "cargo/vendor"
CARGO_CONFIG = f"""[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "/run/build/text3/{VENDOR}"
"""


def packages(lock):
    """The packages of a Cargo.lock as dicts of their one-line strings."""
    out = []
    for block in lock.split("[[package]]")[1:]:
        out.append(dict(re.findall(r'^(\w+) = "([^"]*)"$', block, re.M)))
    return out


def cargo_sources(lock):
    """flatpak-builder sources that make a `cargo vendor` folder."""
    out = []
    for p in packages(lock):
        source = p.get("source")
        if source is None:
            continue  # In the repository.
        if source != CRATES_IO or "checksum" not in p:
            raise ValueError(f"{p['name']} {p['version']} is not from crates.io: {source}")
        crate = f"{p['name']}-{p['version']}"
        dest = f"{VENDOR}/{crate}"
        out.append({
            "type": "archive",
            "archive-type": "tar-gzip",
            "url": f"https://static.crates.io/crates/{p['name']}/{crate}.crate",
            "sha256": p["checksum"],
            "dest": dest,
        })
        out.append({
            "type": "inline",
            "contents": json.dumps({"package": p["checksum"], "files": {}}),
            "dest": dest,
            "dest-filename": ".cargo-checksum.json",
        })
    out.append({
        "type": "inline",
        "contents": CARGO_CONFIG,
        "dest": "cargo",
        "dest-filename": "config.toml",
    })
    return out


def git(*args):
    r = subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True)
    return r.stdout


def manifest(source):
    m = json.loads((ROOT / "packaging/linux/flatpak.json").read_text(encoding="utf-8"))
    m["modules"][0]["sources"] = [source, "cargo-sources.json"]
    return m


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("outdir", type=Path)
    ap.add_argument("--tag", help="build this release tag from GitHub, not this folder")
    args = ap.parse_args()
    if args.tag:
        commit = git("rev-parse", f"{args.tag}^{{commit}}").strip()
        lock = git("show", f"{commit}:Cargo.lock")
        source = {"type": "git", "url": REPO, "tag": args.tag, "commit": commit}
    else:
        lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
        source = {"type": "dir", "path": str(ROOT), "skip": ["target", ".git"]}
    args.outdir.mkdir(parents=True, exist_ok=True)
    for name, content in (
        (f"{APP_ID}.json", manifest(source)),
        ("cargo-sources.json", cargo_sources(lock)),
    ):
        text = json.dumps(content, indent=2, ensure_ascii=False) + "\n"
        (args.outdir / name).write_text(text, encoding="utf-8")
        print(args.outdir / name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
