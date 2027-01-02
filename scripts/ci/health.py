#!/usr/bin/env python3
"""How CI is doing (#1330): python3 scripts/ci/health.py [RUNS]

Over the newest RUNS (default 200) runs of CI and Package: how many passed,
failed and were cancelled, how long each job waits and runs, and every
failed job with its step. Reads GitHub through `gh`; changes nothing.
Exit status 1 when the newest finished CI or Package run on main failed.
"""

import collections
import concurrent.futures
import datetime
import json
import statistics
import subprocess
import sys

REPO = "repos/Zanttux/text3/actions"


def get(path):
    for _ in range(3):
        out = subprocess.run(["gh", "api", f"{REPO}/{path}"], capture_output=True, text=True)
        if out.returncode == 0:
            return json.loads(out.stdout)
    sys.exit(f"gh: {out.stderr.strip()}")


def minutes(a, b):
    a, b = (datetime.datetime.fromisoformat(t.replace("Z", "+00:00")) for t in (a, b))
    return (b - a).total_seconds() / 60


def report(runs, jobs):
    """The lines to print, and whether main is broken. `jobs`: run id to its jobs."""
    count = collections.Counter((r["name"], r["event"], r["conclusion"] or "running") for r in runs)
    lines = [f"{n:4}  {name}, {event}: {end}" for (name, event, end), n in sorted(count.items())]
    wait, work, failed = collections.defaultdict(list), collections.defaultdict(list), []
    for run in runs:
        for job in jobs.get(run["id"], []):
            if job["conclusion"] not in ("success", "failure"):
                continue
            name = f"{run['name']}: {job['name']}"
            wait[name].append(minutes(job["created_at"], job["started_at"]))
            work[name].append(minutes(job["started_at"], job["completed_at"]))
            if job["conclusion"] == "failure":
                step = next((s["name"] for s in job["steps"] if s["conclusion"] == "failure"), "?")
                failed.append(f"{run['created_at'][:16]}  {run['head_branch']}: {job['name']}: {step}  {job['html_url']}")
    lines += ["", "Slowest jobs, minutes: run (median, most), wait (median, most)"]
    for name in sorted(work, key=lambda n: -statistics.median(work[n]))[:10]:
        lines.append("  {:3.0f} {:3.0f}  {:3.0f} {:3.0f}  {}".format(
            statistics.median(work[name]), max(work[name]), statistics.median(wait[name]), max(wait[name]), name))
    lines += ["", f"Failed jobs: {len(failed)}", *failed]
    broken = []
    for name in ("CI", "Package"):
        done = [r for r in runs if r["name"] == name and r["event"] == "push" and r["head_branch"] == "main"
                and r["conclusion"] in ("success", "failure")]
        if done and max(done, key=lambda r: r["created_at"])["conclusion"] == "failure":
            broken.append(name)
    lines += ["", f"main: {' and '.join(broken)} FAILED, fix before anything else" if broken else "main: passes"]
    return lines, bool(broken)


def main():
    want, runs, page = int(sys.argv[1]) if len(sys.argv) > 1 else 200, [], 1
    while len(runs) < want:
        got = get(f"runs?per_page=100&page={page}")["workflow_runs"]
        if not got:
            break
        runs += [r for r in got if r["name"] in ("CI", "Package")]
        page += 1
    runs = runs[:want]
    done = [r["id"] for r in runs if r["conclusion"] in ("success", "failure")]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        jobs = dict(zip(done, pool.map(lambda i: get(f"runs/{i}/jobs?per_page=100")["jobs"], done)))
    lines, broken = report(runs, jobs)
    print("\n".join(lines))
    return broken


if __name__ == "__main__":
    sys.exit(main())
