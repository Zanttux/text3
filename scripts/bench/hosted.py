#!/usr/bin/env python3
"""The weekly editor comparison on GitHub-hosted runners (#775).

The full comparison takes longer on one runner than a job is allowed, so
.github/workflows/editors.yml measures the workloads in groups, one runner
per group (every editor of a workload on the same machine, as before).
This script names the groups and puts a week's files together:

  hosted.py only <group>   the workloads of a group, for editors.py --only
  hosted.py collect <dir>  merge the editors.py JSON files under <dir>

collect keeps the raw files in bench/results/parts/<date>-hosted-<os>/ and
writes bench/results/hosted/<date>-editors-<os>.json with compose.py. That
folder is apart on purpose: hosted runners are not the machines of the
other results, so report.py shows them in their own section, named by
runner, and never in the scoreboard or beside a local row (G2, #734).
A system with a workload missing, or whose runners had different editors,
is not written at all (no dropped rows or editors).
"""

import json
import shutil
import sys
from pathlib import Path

import compose

GROUPS = {
    "main": ["start", "open-10mb", "open-100mb", "type", "type-10mb", "pagedown-10mb"],
    "long": ["open-long-line", "type-long-line-end", "scroll-long-line-end",
             "find-100mb", "idle-60s"],
}


def mismatch(parts):
    """Why these files of one system are not one comparison, or None."""
    for key in ("platform", "commit", "note", "cpus", "settle_s", "editors", "skipped"):
        if any(p.get(key) != parts[0].get(key) for p in parts):
            return f"the runners' {key} differ"
    have = {w for p in parts for w in p["workloads"]}
    missing = [w for names in GROUPS.values() for w in names if w not in have]
    if missing:
        return "not measured: " + ", ".join(missing)
    return None


def collect(downloads):
    """Write one result per complete system; return what was left out."""
    systems = {}
    for f in sorted(Path(downloads).rglob("*.json")):
        d = json.loads(f.read_text(encoding="utf-8"))
        if d.get("kind") == "editors" and d.get("platform") in ("linux", "windows"):
            systems.setdefault(d["platform"], []).append((f, d))
    if not systems:
        return [f"no editors.py results under {downloads}"]
    problems = []
    for plat, found in sorted(systems.items()):
        parts = [d for _, d in found]
        why = mismatch(parts)
        if why:
            problems.append(f"{plat}: {why}")
            continue
        date = max(p["date"] for p in parts)
        folder = compose.RESULTS / "parts" / f"{date}-hosted-{plat}"
        folder.mkdir(parents=True, exist_ok=True)
        names = []
        for f, _ in found:
            shutil.copyfile(f, folder / f.name)
            names.append(f.name)
        manifest = folder / "manifest.json"
        with open(manifest, "w", encoding="utf-8", newline="\n") as m:
            m.write(json.dumps({"out": f"hosted/{date}-editors-{plat}.json", "parts": names,
                                "host_load": None, "reading": None}, indent=1) + "\n")
        out, text = compose.compose(manifest)
        out.parent.mkdir(parents=True, exist_ok=True)
        with open(out, "w", encoding="utf-8", newline="\n") as o:
            o.write(text)
        print(f"wrote {out}")
    return problems


def main():
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "only" and args[1] in GROUPS:
        print(" ".join(GROUPS[args[1]]))
    elif len(args) == 2 and args[0] == "collect":
        problems = collect(args[1])
        for p in problems:
            print(p, file=sys.stderr)
        sys.exit(1 if problems else 0)
    else:
        print(f"usage: hosted.py only {'|'.join(GROUPS)} | collect <dir>", file=sys.stderr)
        sys.exit(2)


if __name__ == "__main__":
    main()
