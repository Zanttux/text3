#!/usr/bin/env python3
"""Write a CycloneDX 1.5 software bill of materials (SBOM) for a release.

Lists every crate linked into Text³ (normal dependencies of the app,
text3-app, for the given target or all platforms) with its version, license
expression, Package URL and the Cargo.lock checksum. Name the app's Cargo
features the binary is built with: an optional crate is listed only then.
Uses only `cargo metadata` and Cargo.lock; no network access, no extra
tools.

Usage: scripts/sbom.py OUTPUT [--target TRIPLE] [--features LIST]
"""

import json
import os
import subprocess
import sys
import re
import uuid
from datetime import datetime, timezone

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def metadata(target, features=""):
    """`features`: the app's, as given to `cargo build -p text3-app`."""
    cmd = ["cargo", "metadata", "--format-version", "1", "--locked"]
    names = features.replace(",", " ").split()
    if names:
        cmd += ["--features", ",".join(f"text3-app/{n}" for n in names)]
    if target:
        cmd += ["--filter-platform", target]
    out = subprocess.run(cmd, check=True, capture_output=True, text=True, cwd=ROOT)
    return json.loads(out.stdout)


def linked(meta):
    """Package ids reachable through normal dependencies from the app. Another
    workspace member ships only when the app depends on it."""
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, stack = set(), [p["id"] for p in meta["packages"] if p["name"] == "text3-app"]
    if not stack:
        sys.exit("no package text3-app: the list would be empty")
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    return seen


def checksums():
    """(name, version) → checksum from Cargo.lock. Parsed by hand: the
    Ubuntu 22.04 runner's Python 3.10 has no tomllib."""
    with open(os.path.join(ROOT, "Cargo.lock"), encoding="utf-8") as f:
        text = f.read()
    sums = {}
    for block in text.split("[[package]]")[1:]:
        fields = dict(re.findall(r'^(name|version|checksum) = "([^"]*)"', block, re.M))
        if "checksum" in fields:
            sums[(fields["name"], fields["version"])] = fields["checksum"]
    return sums


def component(p, sums):
    c = {
        "type": "library",
        "bom-ref": f"pkg:cargo/{p['name']}@{p['version']}",
        "name": p["name"],
        "version": p["version"],
        "purl": f"pkg:cargo/{p['name']}@{p['version']}",
    }
    if p.get("license"):
        c["licenses"] = [{"expression": p["license"]}]
    if p.get("repository"):
        c["externalReferences"] = [{"type": "vcs", "url": p["repository"]}]
    s = sums.get((p["name"], p["version"]))
    if s:
        c["hashes"] = [{"alg": "SHA-256", "content": s}]
    return c


def main() -> int:
    args = sys.argv[1:]
    if not args or args[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    out_path = args[0]
    target = args[args.index("--target") + 1] if "--target" in args else None
    features = args[args.index("--features") + 1] if "--features" in args else ""
    meta = metadata(target, features)
    packages = {p["id"]: p for p in meta["packages"]}
    members = set(meta["workspace_members"])
    ids = linked(meta)
    app = next(packages[m] for m in members if packages[m]["name"] == "text3-app")
    sums = checksums()
    deps = sorted(
        (packages[i] for i in ids - members), key=lambda p: (p["name"], p["version"])
    )
    bom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": f"urn:uuid:{uuid.uuid4()}",
        "version": 1,
        "metadata": {
            "timestamp": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "tools": {"components": [{"type": "application", "name": "scripts/sbom.py"}]},
            "component": {
                "type": "application",
                "bom-ref": "text3",
                "name": "Text³",
                "version": app["version"],
                "licenses": [{"expression": app.get("license") or "NOASSERTION"}],
                "purl": f"pkg:github/Zanttux/text3@{app['version']}",
            },
        },
        "components": [component(p, sums) for p in deps],
    }
    if target:
        bom["metadata"]["properties"] = [{"name": "cargo:target", "value": target}]
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(bom, f, indent=2, ensure_ascii=False)
        f.write("\n")
    print(f"{out_path}: {len(deps)} components", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
