#!/usr/bin/env python3
"""Measure Text³ on large files (#206, docs/PERFORMANCE.md "Large files").

Runs the in-app workload driver (crates/text3-app/src/benchprobe.rs and
shell/bench.rs): each run starts the release binary with TEXT3_BENCH set,
the app opens the file after its first frame, runs the scenario through
the window's own code paths, appends one JSON line and exits. This script
generates the input files (fixed generator, no randomness), runs every
workload --runs times with a scratch profile (never the user's settings,
recovery folder or session) and reports median and p95 per metric plus
the peak resident memory of the process.

Workloads (full set; --quick is the smaller CI set):
  open-10mb, open-100mb  open a plain-text file in an editor tab
  open-300mb             above the 256 MB threshold: opens in the log viewer
  log-1gb                log viewer: index 1 GiB, then filter "ERROR"
                         (plain) and a regular expression
  find-100mb             find bar: count every "timeout", then a regex
  type-50mb              type 200 characters into the middle, one per frame
  scroll-50mb            move down one screen (40 lines) per frame, 200 times
  type-1mb, type-10mb, scroll-1mb, scroll-10mb   the same at smaller sizes
  pagedown-10mb          one Page Down per frame through 10 MB, 200 times
                         (--quick: 50)

Peak memory: macOS and Linux from the child's rusage (os.wait4), Windows
from GetProcessMemoryInfo (ctypes); null where neither works.

One uncounted warm-up launch of the first workload comes first (--warmup):
the first launch of a new build is a cold start. With --check, a workload
whose median is over a budget runs --confirm (4) more times and the median
of all its runs decides (#397, docs/TESTING.md).

Usage: scripts/bench/workloads.py [--quick] [--runs 5] [--only NAME ...]
       [--scratch DIR] [--no-build | --binary PATH] [--json out.json]
       [--check bench/budgets.json] [--warmup 1] [--confirm 4]
Exit status 1 when --check is given and a budget is exceeded.
"""

import argparse
import json
import math
import os
import platform
import shutil
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
EXE = "text3.exe" if os.name == "nt" else "text3"
DEFAULT_SCRATCH = Path(
    os.environ.get("TEXT3_WORKLOADS_SCRATCH")
    or (Path(os.environ.get("RUNNER_TEMP") or os.environ.get("TMPDIR") or "/tmp")
        / "text3-workloads")
)
MIB = 1 << 20
# Changing the generator changes the file names, so old files are not reused.
GENERATOR = "g1"

FIND_WORD = "timeout"
FIND_REGEX = r"time\w*out after \d+ ms"
LOG_QUERY = "ERROR"
LOG_REGEX = r"ERROR .*id=\d*7\b"


def workloads(quick):
    """name -> (scenario, file size in bytes, extra environment)."""
    if quick:
        return {
            "open-10mb": ("open", 10 * MIB, {}),
            "open-100mb": ("open", 100 * MIB, {}),
            "log-200mb": ("log", 200 * MIB, {"QUERY": LOG_QUERY, "REGEX": LOG_REGEX}),
            "find-50mb": ("find", 50 * MIB, {"QUERY": FIND_WORD, "REGEX": FIND_REGEX}),
            "type-50mb": ("type", 50 * MIB, {"STEPS": "100"}),
            "scroll-50mb": ("scroll", 50 * MIB, {"STEPS": "100"}),
            "pagedown-10mb": ("pagedown", 10 * MIB, {"STEPS": "50"}),
        }
    return {
        "open-10mb": ("open", 10 * MIB, {}),
        "open-100mb": ("open", 100 * MIB, {}),
        "open-300mb": ("open", 300 * MIB, {}),
        "log-1gb": ("log", 1024 * MIB, {"QUERY": LOG_QUERY, "REGEX": LOG_REGEX}),
        "find-100mb": ("find", 100 * MIB, {"QUERY": FIND_WORD, "REGEX": FIND_REGEX}),
        "type-50mb": ("type", 50 * MIB, {"STEPS": "200"}),
        "scroll-50mb": ("scroll", 50 * MIB, {"STEPS": "200"}),
        # Smaller sizes, for word wrap (--setting word_wrap=true).
        "type-1mb": ("type", 1 * MIB, {"STEPS": "200"}),
        "type-10mb": ("type", 10 * MIB, {"STEPS": "200"}),
        "scroll-1mb": ("scroll", 1 * MIB, {"STEPS": "200"}),
        "scroll-10mb": ("scroll", 10 * MIB, {"STEPS": "200"}),
        # Page Down, one per frame (editors.py measures the same from outside).
        "pagedown-10mb": ("pagedown", 10 * MIB, {"STEPS": "200"}),
    }


def line(n):
    """Line `n` of every generated file: an ASCII log line of about 90
    bytes. ERROR every 53rd line, WARN every 7th, "timeout" every 41st."""
    if n % 53 == 0:
        level = "ERROR"
    elif n % 7 == 0:
        level = "WARN "
    else:
        level = "INFO "
    if n % 41 == 0:
        msg = f"upstream timeout after {n % 5000} ms"
    else:
        msg = f"request id={n * 7919 % 100003:06} took {n % 977} ms ok"
    s = n % 86400
    return (f"{n:09} 2026-01-01T{s // 3600:02}:{s // 60 % 60:02}:{s % 60:02} "
            f"{level} worker-{n % 16:02} {msg}\n")


def dataset(data, size):
    """A file of whole generated lines, at most `size` bytes (cached)."""
    path = data / f"{GENERATOR}-{size // MIB}mib.txt"
    done = path.with_suffix(".done")
    if path.exists() and done.exists():
        return path
    data.mkdir(parents=True, exist_ok=True)
    print(f"generating {path.name} …", flush=True)
    written = n = 0
    with open(path, "w", encoding="ascii", newline="\n") as f:
        while True:
            block = [line(i) for i in range(n, n + 100_000)]
            chunk = "".join(block)
            if written + len(chunk) > size:
                for ln in block:
                    if written + len(ln) > size:
                        break
                    f.write(ln)
                    written += len(ln)
                break
            f.write(chunk)
            written += len(chunk)
            n += len(block)
    done.write_text(str(written))
    return path


# Extra settings lines for every run (--setting key=value), e.g.
# minimap=true to measure with the minimap on.
EXTRA_SETTINGS: list = []


def fresh_profile(path):
    shutil.rmtree(path, ignore_errors=True)
    (path / "config").mkdir(parents=True)
    (path / "data").mkdir(parents=True)
    # Settings format: crates/text3-app/src/settings.rs. No first-start
    # offer and no update check over the network.
    (path / "config" / "settings").write_text(
        "text3-settings 1\ncheck_updates=false\ndefault_apps_asked=true\nupdates_asked=true\n"
        + "".join(f"{kv}\n" for kv in EXTRA_SETTINGS)
    )


def env_for(profile, scenario, file, out, extra, timeout):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("TEXT3_", "SANAIN_"))}
    env.update({
        "TEXT3_CONFIG_DIR": str(profile / "config"),
        "TEXT3_RECOVERY_DIR": str(profile / "data" / "recovery"),
        "TEXT3_NO_SESSION": "1",
        "TEXT3_LOCALE": "en-US",
        "TEXT3_BENCH": scenario,
        "TEXT3_BENCH_FILE": str(file),
        "TEXT3_BENCH_OUT": str(out),
        "TEXT3_BENCH_TIMEOUT": str(int(timeout)),
    })
    if os.name == "nt":
        # The OpenGL renderer needs a GPU driver; CI runners have none, and
        # wgpu falls back to Direct3D's software adapter.
        env.setdefault("TEXT3_RENDERER", os.environ.get("TEXT3_RENDERER", "wgpu"))
    for k, v in extra.items():
        env[f"TEXT3_BENCH_{k}"] = v
    return env


def windows_peak(handle):
    """PeakWorkingSetSize of a process handle (bytes), or None."""
    try:
        import ctypes
        from ctypes import wintypes

        class Counters(ctypes.Structure):
            _fields_ = [
                ("cb", wintypes.DWORD),
                ("PageFaultCount", wintypes.DWORD),
                ("PeakWorkingSetSize", ctypes.c_size_t),
                ("WorkingSetSize", ctypes.c_size_t),
                ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                ("PagefileUsage", ctypes.c_size_t),
                ("PeakPagefileUsage", ctypes.c_size_t),
            ]

        c = Counters()
        c.cb = ctypes.sizeof(c)
        psapi = ctypes.WinDLL("psapi")
        psapi.GetProcessMemoryInfo.argtypes = [
            wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
        if psapi.GetProcessMemoryInfo(int(handle), ctypes.byref(c), c.cb):
            return c.PeakWorkingSetSize
    except (OSError, AttributeError, ValueError):
        pass
    return None


def run_once(binary, env, timeout):
    """Start the app, wait for it; returns (exit code, peak RSS bytes or None, stderr)."""
    proc = subprocess.Popen(
        [str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE
    )
    err = []
    reader = threading.Thread(target=lambda: err.append(proc.stderr.read()), daemon=True)
    reader.start()
    killer = threading.Timer(timeout, proc.kill)
    killer.start()
    try:
        if hasattr(os, "wait4"):
            _, status, usage = os.wait4(proc.pid, 0)
            proc.returncode = os.waitstatus_to_exitcode(status)
            # ru_maxrss: bytes on macOS, KiB on Linux.
            scale = 1 if sys.platform == "darwin" else 1024
            peak = usage.ru_maxrss * scale or None
        else:
            proc.wait()
            peak = windows_peak(proc._handle) if os.name == "nt" else None
    finally:
        killer.cancel()
    reader.join(5)
    stderr = (err[0] if err else b"").decode("utf-8", "replace")
    return proc.returncode, peak, stderr


def nearest_rank(values, q):
    s = sorted(values)
    return s[max(0, math.ceil(q * len(s)) - 1)]


def summarize(runs):
    """Per metric: median, p95, min, max over the runs."""
    out = {}
    keys = sorted({k for r in runs for k, v in r.items()
                   if isinstance(v, (int, float)) and not isinstance(v, bool)})
    for k in keys:
        vals = [r[k] for r in runs if isinstance(r.get(k), (int, float))]
        if not vals:
            continue
        out[k] = {
            "median": statistics.median(vals),
            "p95": nearest_rank(vals, 0.95),
            "min": min(vals),
            "max": max(vals),
        }
    for k in sorted({k for r in runs for k, v in r.items() if isinstance(v, (str, bool))}):
        vals = {r.get(k) for r in runs}
        out[k] = vals.pop() if len(vals) == 1 else sorted(map(str, vals))
    return out


def machine():
    info = {"os": platform.platform(), "machine": platform.machine(),
            "python": platform.python_version(), "cpus": os.cpu_count()}
    if sys.platform == "darwin":
        for key, cmd in {"cpu": ["sysctl", "-n", "machdep.cpu.brand_string"],
                         "ram_bytes": ["sysctl", "-n", "hw.memsize"]}.items():
            try:
                info[key] = subprocess.run(cmd, capture_output=True, text=True,
                                           check=True).stdout.strip()
            except (OSError, subprocess.CalledProcessError):
                pass
    try:
        info["commit"] = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"], cwd=REPO,
            capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        pass
    if hasattr(os, "getloadavg"):
        info["load_average_start"] = [round(x, 1) for x in os.getloadavg()]
    return info


def os_key():
    if os.name == "nt":
        return "windows"
    return "macos" if sys.platform == "darwin" else "linux"


def limits_table(budgets):
    """Workload -> {metric: limit}: the common limits with this platform's
    workloads_by_os entries laid over them metric by metric."""
    table = {k: dict(v) for k, v in budgets.get("workloads", {}).items()
             if isinstance(v, dict) and not k.startswith("_")}
    for name, limits in budgets.get("workloads_by_os", {}).get(os_key(), {}).items():
        if isinstance(limits, dict) and not name.startswith("_"):
            table.setdefault(name, {}).update(limits)
    return {name: {m: v for m, v in limits.items() if not m.startswith("_")}
            for name, limits in table.items()}


def check_workload(name, summary, limits, runs=None, quiet=False):
    """One workload against its limits. Returns (over, hard): `over` are
    median limits exceeded (timing noise can cause these, so main() may
    confirm them with more runs), `hard` everything else (no input reached
    the editor, a metric missing, a p95 limit exceeded)."""
    over, hard = [], []
    say = (lambda *_: None) if quiet else print
    # A run whose keys never reached the editor measured idle frames
    # (#311: a window without focus): fail instead of passing on them.
    moved = {"type": "inserted", "scroll": "lines_moved",
             "pagedown": "lines_moved"}.get(name.split("-")[0])
    if moved:
        v = summary.get(moved)
        least = v.get("min") if isinstance(v, dict) else None
        if not least:
            say(f"  OVER {name:13} {moved:24} {least}  (no input reached the editor)")
            hard.append(f"{name}: {moved} {least} (no input reached the editor)")
    note = f"  ({runs} runs)" if runs else ""
    for metric, limit in limits.items():
        # "<metric>" compares the median; "<metric>@p95" the p95.
        key, _, stat = metric.partition("@")
        stat = stat or "median"
        got = summary.get(key)
        value = got.get(stat) if isinstance(got, dict) else None
        if value is None:
            if key == "peak_rss_mib":
                say(f"  {name}: {key} not measured on this platform")
                continue
            hard.append(f"{name}: {metric} missing")
            continue
        mark = "ok" if value <= limit else "OVER"
        say(f"  {mark:4} {name:13} {metric:24} {value:10.1f}  budget {limit}{note}")
        if value > limit:
            (over if stat == "median" else hard).append(
                f"{name}: {metric} {value:.1f} > {limit}")
    return over, hard


def check(results, budgets):
    """Compare each workload's median against bench/budgets.json."""
    failed = []
    for name, limits in limits_table(budgets).items():
        w = results["workloads"].get(name)
        if not w:
            continue
        over, hard = check_workload(name, w["summary"], limits, len(w["runs"]))
        failed += hard + over
    return failed


def confirm(results, table, measure, count):
    """Measure again each workload whose median is over a budget (#397).

    GitHub's shared runners sometimes add a single ~1 s stall to one run
    (docs/TESTING.md), and a median of 3 fails when two runs of the same
    workload stall. Such a workload gets `count` more runs and its budget
    is then checked against the median of all of them: a real slowdown
    moves every run and still fails, while two stalls in the first three
    runs no longer do (it takes four of seven). `measure(name, count,
    label)` returns (records, error); returns the errors."""
    errors = []
    for name, w in results["workloads"].items():
        over, hard = check_workload(name, w["summary"], table.get(name, {}), quiet=True)
        if not over or hard:
            continue
        print(f"  {name}: median of {len(w['runs'])} runs over budget "
              f"({'; '.join(over)}), {count} more runs", flush=True)
        more, error = measure(name, count, "confirm")
        if error:
            errors.append(error)
        w["confirmed"] = {"runs_before": len(w["runs"]), "over_before": over,
                          "runs_added": len(more)}
        w["runs"] = w["runs"] + more
        w["summary"] = summarize(w["runs"])
    return errors


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--quick", action="store_true", help="smaller CI set")
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("--only", nargs="*", help="workload names to run")
    ap.add_argument("--scratch", type=Path, default=DEFAULT_SCRATCH)
    ap.add_argument("--no-build", action="store_true")
    ap.add_argument("--binary", type=Path, help="measure this build (implies --no-build)")
    ap.add_argument("--timeout", type=float, default=900, help="seconds per run")
    ap.add_argument("--json", type=Path, help="write the results here")
    ap.add_argument("--check", type=Path, help="fail when over these budgets")
    ap.add_argument("--warmup", type=int, default=1,
                    help="uncounted launches of the first workload before measuring")
    ap.add_argument("--confirm", type=int, default=4,
                    help="with --check: more runs of a workload whose median is over "
                         "budget; the median of all runs decides (0: fail at once)")
    ap.add_argument(
        "--setting",
        action="append",
        default=[],
        help="extra settings line for the scratch profile, e.g. minimap=true",
    )
    args = ap.parse_args()

    if not args.no_build and not args.binary:
        subprocess.run(["cargo", "build", "--release", "--locked", "-p", "text3-app"],
                       cwd=REPO, check=True)
    EXTRA_SETTINGS.extend(args.setting)
    binary = (args.binary or REPO / "target" / "release" / EXE).resolve()
    scratch = args.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=True)
    chosen = workloads(args.quick)
    if args.only:
        unknown = set(args.only) - set(chosen)
        if unknown:
            sys.exit(f"unknown workloads: {', '.join(sorted(unknown))}")
        chosen = {k: v for k, v in chosen.items() if k in args.only}

    results = {"kind": "workloads", "date": time.strftime("%Y-%m-%d"),
               "set": "quick" if args.quick else "full", "runs": args.runs,
               "method": "scripts/bench/workloads.py", "machine": machine(),
               "binary_bytes": binary.stat().st_size, "workloads": {}}
    print(f"machine: {json.dumps(results['machine'])}")
    print(f"binary: {binary}\nscratch: {scratch}")
    failed = []

    def measure(name, count, label="run"):
        """`count` launches of one workload; returns (records, error)."""
        scenario, size, extra = chosen[name]
        file = dataset(scratch / "data", size)
        runs = []
        for i in range(count):
            profile = scratch / "profile"
            fresh_profile(profile)
            out = scratch / "result.jsonl"
            out.unlink(missing_ok=True)
            env = env_for(profile, scenario, file, out, extra, args.timeout)
            code, peak, stderr = run_once(binary, env, args.timeout + 30)
            rec = {}
            if out.exists():
                lines = out.read_text(encoding="utf-8").strip().splitlines()
                if lines:
                    rec = json.loads(lines[-1])
            if code != 0 or "error" in rec or not rec:
                msg = rec.get("error") or f"exit {code}: {stderr.strip()[-1500:]}"
                print(f"  {name} {label} {i + 1}: FAILED ({msg})", flush=True)
                return runs, f"{name}: {msg}"
            rec["peak_rss_mib"] = peak / MIB if peak else None
            rec.pop("file", None)
            runs.append(rec)
            shown = ", ".join(
                f"{k}={v:.1f}" if isinstance(v, float) else f"{k}={v}"
                for k, v in rec.items()
                if k.endswith(("_ms", "_p50", "_p95", "_max", "_matches", "_mib"))
                and v is not None
            )
            if i == 0 and label == "run" and rec.get("renderer"):
                print(f"  {name} renderer: {rec['renderer']}", flush=True)
            print(f"  {name} {label} {i + 1}: {shown}", flush=True)
        return runs, None

    # The first launch of a freshly built binary in a job is a cold start
    # (#397: on GitHub's macOS runners open-10mb run 1 was about 1 s slower
    # in 148 of 236 jobs, runs 2 and 3 never; #350: Windows the same), so
    # it is measured and reported but not counted.
    if args.warmup and chosen:
        first = next(iter(chosen))
        warm, error = measure(first, args.warmup, "warm-up")
        results["warmup"] = {"workload": first, "runs": warm}
        if error:
            failed.append(error)
    for name in chosen if not failed else ():
        scenario, size, extra = chosen[name]
        runs, error = measure(name, args.runs)
        if error:
            failed.append(error)
        if runs:
            file = dataset(scratch / "data", size)
            results["workloads"][name] = {
                "scenario": scenario, "file_bytes": file.stat().st_size,
                "env": extra, "summary": summarize(runs), "runs": runs}

    budgets = json.loads(args.check.read_text(encoding="utf-8")) if args.check else None
    if budgets and args.confirm and not failed:
        failed += confirm(results, limits_table(budgets), measure, args.confirm)
    if hasattr(os, "getloadavg"):
        results["machine"]["load_average_end"] = [round(x, 1) for x in os.getloadavg()]

    print("\nsummary (median / p95):")
    for name, w in results["workloads"].items():
        print(f"  {name}")
        for k, s in w["summary"].items():
            if isinstance(s, dict) and (k.endswith(("_ms", "_p50", "_p95", "_max", "_mib"))):
                print(f"    {k:22} {s['median']:10.1f} / {s['p95']:10.1f}")
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")
        print(f"results: {args.json}")
    if budgets:
        print(f"\nbudgets ({args.check}):")
        over = check(results, budgets)
        failed += over
    if failed:
        sys.exit("failed:\n  " + "\n  ".join(failed))


if __name__ == "__main__":
    main()
