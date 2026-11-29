#!/usr/bin/env python3
"""Compare Text³ with other editors on Linux/X11 (docs/BENCHMARKS.md, #179).

The Linux counterpart of compare.py. Every app is measured the same way,
Text³ included:
  window_ms   from spawning the process with a file to the first viewable
              top-level window whose title names the file, found by polling
              the X server every millisecond (python3-xlib; no in-app probe)
  idle_rss    resident memory of the editor's processes (its session, and the
              session of the process that owns the window), summed,
              after the window has been idle for --settle seconds
  size        Text³: the binary; others: the package's own Installed-Size
              from dpkg (its libraries and other dependencies not included)

Each launch gets a fresh scratch HOME and XDG folders (nothing of the
user's is read or changed) and its own D-Bus session, so single-instance
editors start a new process every time. One discarded warm-up launch per
app; rounds alternate the order of the apps. Apps that are not installed
are skipped and listed as such.

Usage (inside an X session, e.g. the Linux test VM under Xvfb):
  scripts/bench/compare-linux.py [--runs 10] [--settle 5]
      [--text3 target/release/text3] [--out bench/results/x.json]
It opens and closes windows on the display while it runs.
"""

import argparse
import datetime
import json
import os
import platform
import shutil
import signal
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

from Xlib import X, display  # python3-xlib

REPO = Path(__file__).resolve().parents[2]

# (name, command, Debian package for size and version)
EDITORS = [
    ("Text³", None, None),
    ("gedit", ["gedit", "--new-window"], "gedit"),
    ("GNOME Text Editor", ["gnome-text-editor", "--standalone"], "gnome-text-editor"),
    ("Mousepad", ["mousepad"], "mousepad"),
    ("Geany", ["geany", "--new-instance"], "geany"),
    ("Kate", ["kate", "--new"], "kate"),
]


def dpkg(pkg, field):
    r = subprocess.run(
        ["dpkg-query", "-W", f"-f=${{{field}}}", pkg], capture_output=True, text=True
    )
    return r.stdout.strip() if r.returncode == 0 else None


def window_titles(d):
    """Titles of viewable windows (any depth: reparenting window managers)."""
    return [t for t, _ in windows(d)]


def windows(d):
    """(title, _NET_WM_PID or None) of viewable windows."""
    out = []
    stack = [d.screen().root]
    while stack:
        w = stack.pop()
        try:
            attrs = w.get_attributes()
            if attrs.map_state == X.IsViewable:
                name = w.get_full_property(d.intern_atom("_NET_WM_NAME"), 0)
                title = name.value.decode("utf-8", "replace") if name else w.get_wm_name()
                if title:
                    pid = w.get_full_property(d.intern_atom("_NET_WM_PID"), X.AnyPropertyType)
                    out.append((
                        title if isinstance(title, str) else title.decode(),
                        int(pid.value[0]) if pid else None,
                    ))
            stack.extend(w.query_tree().children)
        except Exception:
            continue
    return out


def session_pids(sid):
    """Processes in session `sid` (the launch starts a new session, so
    editors that fork into the background are still counted)."""
    out = set()
    for p in os.listdir("/proc"):
        if not p.isdigit():
            continue
        try:
            with open(f"/proc/{p}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
        except OSError:
            continue
        if int(fields[3]) == sid:
            out.add(int(p))
    return out


def sid_of(pid):
    try:
        with open(f"/proc/{pid}/stat") as f:
            return int(f.read().rsplit(")", 1)[1].split()[3])
    except OSError:
        return None


def wait_gone(d, name, timeout=10):
    """Wait until no window names `name` (the last app's has closed)."""
    end = time.perf_counter() + timeout
    while time.perf_counter() < end:
        if not any(name in t for t in window_titles(d)):
            return True
        time.sleep(0.02)
    return False


def comm(pid):
    try:
        with open(f"/proc/{pid}/comm") as f:
            return f.read().strip()
    except OSError:
        return ""


def rss_kib(pids):
    """Summed VmRSS, leaving out the D-Bus session daemon we started."""
    total = 0
    for p in pids:
        if comm(p) == "dbus-daemon":
            continue
        try:
            with open(f"/proc/{p}/status") as f:
                for line in f:
                    if line.startswith("VmRSS:"):
                        total += int(line.split()[1])
        except OSError:
            pass
    return total


def launch(cmd, file, settle, d):
    home = Path(tempfile.mkdtemp(prefix="cmp-home-"))
    env = dict(os.environ)
    env.update(
        HOME=str(home),
        XDG_CONFIG_HOME=str(home / ".config"),
        XDG_DATA_HOME=str(home / ".local/share"),
        XDG_CACHE_HOME=str(home / ".cache"),
        XDG_STATE_HOME=str(home / ".local/state"),
        TEXT3_CONFIG_DIR=str(home / "t3c"),
        TEXT3_RECOVERY_DIR=str(home / "t3r"),
        TEXT3_NO_SESSION="1",
        TEXT3_LOCALE="en-US",
        LANG="en_US.UTF-8",
    )
    (home / "t3c").mkdir()
    # Text³'s first-start offer would be a second window: answered already.
    (home / "t3c" / "settings").write_text("default_apps_asked=true\n")
    full = ["dbus-run-session", "--", *cmd, str(file)]
    if not wait_gone(d, file.name):
        raise SystemExit(f"a window naming {file.name} is still open")
    t0 = time.perf_counter()
    proc = subprocess.Popen(
        full, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        start_new_session=True,
    )
    window_ms = None
    sessions = {proc.pid}
    deadline = t0 + 30
    while time.perf_counter() < deadline:
        found = [pid for t, pid in windows(d) if file.name in t]
        if found:
            window_ms = (time.perf_counter() - t0) * 1000
            # Editors that detach (Kate) run in a session of their own.
            sessions |= {sid_of(p) for p in found if p and sid_of(p)}
            break
        time.sleep(0.001)
    rss = None
    if window_ms is not None:
        time.sleep(settle)
        pids = set().union(*(session_pids(s) for s in sessions)) - {proc.pid}
        rss = rss_kib(pids) / 1024
    try:
        os.killpg(proc.pid, signal.SIGTERM)
        proc.wait(5)
    except Exception:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        proc.wait()
    for p in set().union(*(session_pids(s) for s in sessions)):  # survivors
        try:
            os.kill(p, signal.SIGKILL)
        except ProcessLookupError:
            pass
    wait_gone(d, file.name)
    shutil.rmtree(home, ignore_errors=True)
    time.sleep(0.5)
    return window_ms, rss


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=10)
    ap.add_argument("--settle", type=float, default=5)
    ap.add_argument("--text3", default=str(REPO / "target/release/text3"))
    ap.add_argument("--out")
    a = ap.parse_args()

    d = display.Display()
    work = Path(tempfile.mkdtemp(prefix="cmp-"))
    file = work / "compare-sample.txt"
    file.write_text("".join(f"line {i}: the quick brown fox\n" for i in range(2000)))

    apps, skipped = [], []
    for name, cmd, pkg in EDITORS:
        if cmd is None:
            if Path(a.text3).exists():
                apps.append((name, [a.text3], None))
            else:
                skipped.append(name)
        elif shutil.which(cmd[0]):
            apps.append((name, cmd, pkg))
        else:
            skipped.append(name)

    results = {n: {"window_ms": [], "idle_rss_mib": []} for n, _, _ in apps}
    for n, cmd, _ in apps:  # warm-up, discarded
        launch(cmd, file, 1, d)
    for r in range(a.runs):
        order = apps if r % 2 == 0 else list(reversed(apps))
        for n, cmd, _ in order:
            w, rss = launch(cmd, file, a.settle, d)
            if w is not None:
                results[n]["window_ms"].append(round(w, 1))
                results[n]["idle_rss_mib"].append(round(rss, 1))
            print(f"run {r + 1} {n}: window {w and round(w)} ms, rss {rss and round(rss)} MiB",
                  flush=True)

    summary = []
    for n, cmd, pkg in apps:
        ws, rs = results[n]["window_ms"], results[n]["idle_rss_mib"]
        if pkg:
            size_kib = int(dpkg(pkg, "Installed-Size") or 0)
            version = dpkg(pkg, "Version")
        else:
            size_kib = Path(a.text3).stat().st_size // 1024
            version = subprocess.run([a.text3, "--version"], capture_output=True,
                                     text=True).stdout.strip() or None
        summary.append({
            "app": n,
            "version": version,
            "runs": len(ws),
            "window_ms_median": round(statistics.median(ws), 1) if ws else None,
            "window_ms_p95": sorted(ws)[max(0, round(len(ws) * 0.95) - 1)] if ws else None,
            "idle_rss_mib_median": round(statistics.median(rs), 1) if rs else None,
            "size_mib": round(size_kib / 1024, 1),
            "raw": results[n],
        })
    out = {
        "date": datetime.date.today().isoformat(),
        "os": platform.platform(),
        "machine": platform.machine(),
        "cpus": os.cpu_count(),
        "display": os.environ.get("DISPLAY"),
        "runs": a.runs,
        "settle_s": a.settle,
        "skipped": skipped,
        "results": summary,
    }
    print("\n| App | Version | Window median / p95 | Idle RSS | Size |")
    print("|---|---|---|---|---|")
    for s in summary:
        print(f"| {s['app']} | {s['version']} | {s['window_ms_median']} / "
              f"{s['window_ms_p95']} ms | {s['idle_rss_mib_median']} MiB | {s['size_mib']} MiB |")
    if a.out:
        Path(a.out).parent.mkdir(parents=True, exist_ok=True)
        Path(a.out).write_text(json.dumps(out, indent=2) + "\n")
    shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
