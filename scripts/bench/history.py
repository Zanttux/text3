#!/usr/bin/env python3
"""Collect the CI workload results of recent main commits (#179).

Every CI run on main measures the quick large-file workloads on Linux,
Windows, Windows Arm and macOS (`workloads` job, artifact
`workloads-<os>`). This script downloads those artifacts with the GitHub
CLI, keeps the median of each tracked number per commit and OS in
bench/results/history.json (merged with what is already there, so the
history outlives the 90-day artifact retention), and scripts/bench/report.py
draws them in docs/PERFORMANCE.md ("Over time"). Hosted runners are shared
and paint in software, so single points are noisy; the trend is what
counts.

Usage: scripts/bench/history.py [--limit 30]   (needs `gh` signed in)
"""
import argparse
import json
import statistics
import subprocess
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
HISTORY = REPO / "bench" / "results" / "history.json"
SYSTEMS = ["ubuntu-latest", "windows-latest", "windows-11-arm", "macos-latest"]
# (key, workload, run field, label, unit)
METRICS = [
    ("open_100mb_ms", "open-100mb", "shown_ms", "Open 100 MB", "ms"),
    ("log_200mb_indexed_ms", "log-200mb", "indexed_ms", "Index a 200 MB log", "ms"),
    ("find_50mb_ms", "find-50mb", "find_ms", "Find in 50 MB", "ms"),
    ("type_50mb_ui_p95_ms", "type-50mb", "ui_ms_p95", "Typing in 50 MB, app time p95", "ms"),
    ("open_100mb_rss_mib", "open-100mb", "peak_rss_mib", "Peak memory, open 100 MB", "MiB"),
]


def gh(*args):
    return subprocess.run(["gh", *args], check=True, capture_output=True, text=True).stdout


def medians(path):
    data = json.loads(path.read_text(encoding="utf-8"))
    out = {}
    for key, workload, field, _, _ in METRICS:
        runs = data.get("workloads", {}).get(workload, {}).get("runs") or []
        values = [r[field] for r in runs if isinstance(r.get(field), (int, float))]
        if values:
            out[key] = round(statistics.median(values), 3)
    if data.get("binary_bytes"):
        out["binary_bytes"] = data["binary_bytes"]
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--limit", type=int, default=30)
    args = ap.parse_args()
    history = json.loads(HISTORY.read_text(encoding="utf-8")) if HISTORY.exists() else {}
    runs = json.loads(gh(
        "run", "list", "--workflow", "CI", "--branch", "main", "--event", "push",
        "--status", "success", "--limit", str(args.limit),
        "--json", "databaseId,headSha,createdAt",
    ))
    for run in runs:
        sha = run["headSha"][:12]
        entry = history.setdefault(sha, {"date": run["createdAt"], "systems": {}})
        for system in SYSTEMS:
            if system in entry["systems"]:
                continue
            with tempfile.TemporaryDirectory() as tmp:
                try:
                    gh("run", "download", str(run["databaseId"]), "-n",
                       f"workloads-{system}", "-D", tmp)
                except subprocess.CalledProcessError:
                    continue  # expired, or that runner did not report
                found = Path(tmp) / "workloads.json"
                if found.exists():
                    entry["systems"][system] = medians(found)
        if not entry["systems"]:
            del history[sha]
    ordered = dict(sorted(history.items(), key=lambda kv: kv[1]["date"]))
    HISTORY.write_text(json.dumps(ordered, indent=1) + "\n", encoding="utf-8")
    print(f"{HISTORY.relative_to(REPO)}: {len(ordered)} commits")


if __name__ == "__main__":
    main()
