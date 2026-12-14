#!/usr/bin/env python3
"""Build one editor-comparison result from several editors.py runs (#733).

A comparison measured in parts (macOS: one workload per run while the
owner is away; a workload repeated under the load rule in
docs/BENCHMARKS.md) is kept as the raw editors.py files plus a manifest
in bench/results/parts/<run>/. This script writes the result
docs/PERFORMANCE.md reads from them; no value is changed:

- top-level fields from the first part; each later part's workloads and
  loads replace the earlier ones of the same name (a repeated workload);
- `sources`: the raw file each workload came from;
- `host` per workload (a VM's host): median and highest 1-minute load of
  the samples in the host-load log between the workload's start and 30 s
  after its end (log lines: `<epoch seconds> { <1 min> <5 min> <15 min> }`,
  `sysctl -n vm.loadavg` every 30 s);
- `reading`: the text of the manifest's reading file.

manifest.json: {"out": "<file in bench/results>", "parts": ["a.json", ...],
"host_load": "<log, relative to the manifest>" or null, "reading": "reading.txt"}

Usage: scripts/bench/compose.py bench/results/parts/<run>/manifest.json [--check]
(--check: fail if the committed result differs from what would be written;
the bench tests run it for every manifest in CI)
"""

import json
import statistics
import sys
from pathlib import Path

RESULTS = Path(__file__).resolve().parents[2] / "bench" / "results"


def host_samples(path):
    out = []
    for line in path.read_text(encoding="utf-8").splitlines():
        p = line.replace("{", " ").replace("}", " ").split()
        if p:
            out.append((int(p[0]), float(p[1])))
    return out


def compose(manifest):
    m = json.loads(manifest.read_text(encoding="utf-8"))
    base = manifest.parent
    res = None
    dates = []
    for name in m["parts"]:
        d = json.loads((base / name).read_text(encoding="utf-8"))
        if res is None:
            res = json.loads(json.dumps(d))
            res["workloads"], res["load"], res["sources"] = {}, {}, {}
        else:
            for k in ("platform", "commit", "note"):
                if d.get(k) != res.get(k):
                    raise SystemExit(f"{name}: {k} differs from the first part")
        res["workloads"].update(d["workloads"])
        res["load"].update(d.get("load", {}))
        rel = (base / name).resolve().relative_to(RESULTS)
        res["sources"].update({wl: rel.as_posix() for wl in d["workloads"]})
        dates.append(d["date"])
    res["date"] = max(dates)
    # One screen comparison for every key run of a result (#750).
    methods = {("masked" in r, r.get("top"), r.get("limit_rule"), r.get("rounding"))
               for wl in ("type", "type-10mb", "pagedown-10mb", "type-long-line-end", "scroll-long-line-end")
               for app in res["workloads"].get(wl, {}).values() for r in app.get("raw", [])
               # failed runs kept in raw carry no method
               if "latency_ms" in r and ("masked" in r or "error" not in r)}
    if len(methods) > 1:
        raise SystemExit(f"{manifest}: key runs mix screen comparisons {sorted(methods, key=str)}")
    if m.get("host_load"):
        samples = host_samples(base / m["host_load"])
        for x in res["load"].values():
            if "start" not in x:
                continue
            v = [load for t, load in samples if x["start"] <= t <= x["end"] + 30]
            if v:
                x["host"] = {"median": round(statistics.median(v), 2), "max": max(v),
                             "samples": len(v)}
    if m.get("reading"):
        res["reading"] = (base / m["reading"]).read_text(encoding="utf-8").strip()
    return RESULTS / m["out"], json.dumps(res, indent=1, ensure_ascii=False) + "\n"


def main():
    import argparse
    ap = argparse.ArgumentParser(
        description="Write an editor-comparison result from its parts (bench/results/parts/).")
    ap.add_argument("manifest", type=Path, help="bench/results/parts/<run>/manifest.json")
    ap.add_argument("--check", action="store_true",
                    help="write nothing; fail if the committed result differs")
    a = ap.parse_args()
    out, text = compose(a.manifest)
    if a.check:
        if not out.is_file() or out.read_text(encoding="utf-8") != text:
            print(f"{out.name} is not what compose.py writes from {a.manifest}")
            sys.exit(1)
        print(f"{out.name} matches its parts")
        return
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)
    print(f"wrote {out}")


if __name__ == "__main__":
    main()
