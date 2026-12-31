#!/usr/bin/env python3
"""Tests and measurements on a Linux machine over SSH (#1215,
docs/TESTING.md "Linux machine").

    python3 scripts/bench/linux_machine.py STEP [options]

STEP: info, check, test, package, measure, summary, or all (each in that
order; stops after check when a package the tests need is missing). Every
step can be run again alone. Results go to target/linux-machine/; its
publish/ folder, written by summary, has no host or user names and is the
one to copy back. The script never installs anything and never uses sudo.
"""

import argparse
import contextlib
import fcntl
import getpass
import glob
import hashlib
import ipaddress
import json
import os
import platform
import re
import shutil
import socket
import subprocess
import sys
import tarfile
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
BENCH = REPO / "scripts" / "bench"
STEPS = ["info", "check", "test", "package", "measure"]
SIZES = "1280x900x24"
# docs/BENCHMARKS.md "when a run counts": start below, set aside at or above.
LOAD_START, LOAD_END = 5.0, 10.0
AB_WORKLOADS = ["start", "open-10mb", "open-100mb", "type", "type-10mb", "pagedown-10mb"]
RELEASES = "https://github.com/Zanttux/text3/releases/download"

# What the steps need from Ubuntu's archive (the lists of ci.yml,
# package.yml and editors.yml, and what a server image lacks).
BASE = """build-essential pkg-config cmake git curl xz-utils dpkg-dev tmux python3-xlib
 xvfb xauth openbox dbus dbus-x11 xdotool x11-apps x11-utils x11-xkb-utils
 imagemagick mesa-vulkan-drivers mesa-utils libegl1 libgl1 libgl1-mesa-dri libx11-6
 libx11-xcb1 libxcursor1 libxi6 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0
 libwayland-cursor0 libwayland-egl1 libfontconfig1 weston mutter poppler-utils
 fonts-droid-fallback fonts-dejavu-core appstream pciutils""".split()
EDITORS = "gedit gnome-text-editor mousepad geany kate".split()
GPU_PACKAGES = "xserver-xorg xinit".split()
# Not in Ubuntu's archive: the vendors' own packages (editors.yml).
VENDOR = {"sublime-text": "https://www.sublimetext.com/docs/linux_repositories.html",
          "code": "https://code.visualstudio.com/download (the .deb)"}

CI_STEPS = ["example extension code", "X11 window test (Xvfb)",
            "outside quit keeps unsaved text (Xvfb)", "per-crate clippy",
            "disk-full drill (4 MiB tmpfs)", "print to PDF (GTK 3, Xvfb)",
            "Wayland window export and hide (headless weston and mutter)",
            "damage-limited frames (Linux, Xvfb, llvmpipe)"]

GPU_DRIVERS = {"i915", "xe", "amdgpu", "radeon", "nouveau", "nvidia", "panfrost", "panthor",
               "msm", "v3d", "vc4", "lima", "tegra", "asahi"}


# ------------------------------------------------------------------ parsing


def os_release(text):
    out = {}
    for line in text.splitlines():
        key, eq, value = line.partition("=")
        if eq:
            out[key] = value.strip().strip('"')
    return out


def support(release, machine):
    """(supported by our release packages, why). They are built on Ubuntu
    22.04 for x86-64 and ARM64 (package.yml)."""
    if machine not in ("x86_64", "aarch64"):
        return False, f"no package for {machine} (x86_64 and aarch64 only)"
    if release.get("ID") != "ubuntu":
        return False, f"{release.get('ID', 'unknown system')} is not tested; packages are built for Ubuntu"
    version = release.get("VERSION_ID", "0")
    if tuple(int(x) for x in version.split(".")[:2]) < (22, 4):
        return False, f"Ubuntu {version} is older than 22.04: our packages need glibc 2.35"
    return True, f"Ubuntu {version} {machine}"


def graphics(lspci, drm):
    """(graphics lines, whether there is a GPU) from `lspci -nnk` output and
    the DRM drivers of /sys/class/drm (ARM boards have no PCI GPU). Server
    management chips (ASPEED, Matrox) and virtual adapters are not GPUs."""
    lines, show = [], False
    for line in lspci.splitlines():
        if not line.startswith(("\t", " ")):
            show = bool(re.search(r"VGA compatible|3D controller|Display controller", line))
            if show:
                lines.append(line.split(" ", 1)[1])
        elif show and "Kernel driver in use:" in line:
            lines.append("  driver: " + line.split(":", 1)[1].strip())
    drivers = set(drm) | {x.split("driver: ")[1] for x in lines if "driver: " in x}
    return lines + [f"DRM driver: {d}" for d in sorted(set(drm))], bool(drivers & GPU_DRIVERS)


def gl_renderer(glxinfo):
    m = re.search(r"^OpenGL renderer string:\s*(.+)$", glxinfo, re.M)
    return m.group(1).strip() if m else None


def software_renderer(name):
    return not name or bool(re.search(r"llvmpipe|softpipe|swrast|software", name, re.I))


def installed(dpkg):
    """Package names from `dpkg-query -W -f='${Package} ${Status}\\n'`."""
    return {line.split()[0].split(":")[0] for line in dpkg.splitlines()
            if line.endswith(" ok installed")}


def wanted(version, gpu):
    """(apt packages for tests and measurements, comparison editors)."""
    new = tuple(int(x) for x in version.split(".")[:2]) >= (24, 4)
    # 22.04 has no dbus-daemon package: dbus holds the program there.
    need = BASE + (["libgtk-3-0t64", "dbus-daemon"] if new else ["libgtk-3-0"]) + (GPU_PACKAGES if gpu else [])
    return need, EDITORS


def missing_packages(have, version, gpu, have_rustup):
    """(needed and missing, missing editors, missing vendor editors,
    the apt line or None, notes)."""
    need, editors = wanted(version, gpu)
    need = [p for p in need if p not in have]
    editors = [p for p in editors if p not in have]
    vendor = [p for p in VENDOR if p not in have]
    notes, extra = [], []
    if not have_rustup:
        if tuple(int(x) for x in version.split(".")[:2]) >= (24, 4):
            extra = ["rustup"]
        else:
            notes.append("rustup is not in this Ubuntu's archive: install it from https://rustup.rs")
    everything = need + extra + editors
    line = "sudo apt-get install -y --no-install-recommends " + " ".join(everything) \
        if everything else None
    return need + extra, editors, vendor, line, notes


def ci_step(workflow, name):
    """(script, working directory) of the step `name` in ci.yml, without its
    apt-get lines: the commands stay CI's, not a copy."""
    lines = workflow.splitlines()
    start = next((i for i, x in enumerate(lines) if x.strip() == f"- name: {name}"), None)
    if start is None:
        raise KeyError(name)
    indent = len(lines[start]) - len(lines[start].lstrip())
    cwd, script, block = ".", [], None
    for line in lines[start + 1:]:
        depth = len(line) - len(line.lstrip())
        if line.strip() and depth <= indent:
            break
        if block is not None:
            if line.strip() and depth <= block:
                block = None
            else:
                script.append(line[block + 2:])
                continue
        key, _, value = line.strip().partition(":")
        if key == "working-directory":
            cwd = value.strip()
        elif key == "run":
            if value.strip() == "|":
                block = depth
            else:
                script.append(value.strip())
    text = "\n".join(script)
    text = re.sub(r"^sudo apt-get (?:.*\\\n)*.*$\n?", "", text, flags=re.M)
    return text.strip() + "\n", cwd


def scrub(text, host, user, home):
    """Remove what identifies the machine or its owner. Results are
    published in the repository."""
    generic = {"text3", "ubuntu", "root", "user", "linux", "server", "localhost"}
    if home and home != "/":
        text = text.replace(home, "~")
    for name, label in ((host, "<host>"), (user, "<user>")):
        if name and len(name) > 2 and name.lower() not in generic:
            text = re.sub(rf"(?<![\w-]){re.escape(name)}(?![\w-])", label, text, flags=re.I)
    text = re.sub(r"\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b", "<mac>", text, flags=re.I)
    text = re.sub(r"\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\b", "<uuid>", text, flags=re.I)

    def address(m):
        word = m.group(0)
        try:
            ipaddress.ip_address(word.split("%")[0])
        except ValueError:
            return word
        return "<address>" if any(c.isdigit() for c in word) else word

    text = re.sub(r"(?<![\w.])(?:\d{1,3}\.){3}\d{1,3}(?![\w.])", address, text)
    text = re.sub(r"(?<![\w:])(?=[0-9a-f]*:[0-9a-f]*:)[0-9a-f:]{3,}(?:%\w+)?(?![\w:])",
                  address, text, flags=re.I)
    return re.sub(r"(?im)^(\s*serial[^:\n]*:).*$", r"\1 <removed>", text)


def summarize(status, runs):
    """The summary text. `status`: step -> list of items (None: not run);
    `runs`: measurement lines. Nothing but "passed" reads as passed."""
    count = {"passed": 0, "failed": 0, "skipped": 0, "not run": 0, "did not finish": 0}
    lines = ["# Linux machine run", ""]
    for step in STEPS:
        lines.append(f"## {step}")
        items = status.get(step)
        if not items:
            count["not run"] += 1
            lines += ["- NOT RUN", ""]
            continue
        for item in items:
            state = "did not finish" if item["status"] == "running" else item["status"]
            count[state] += 1
            why = f": {item['reason']}" if item.get("reason") else ""
            log = f" [{item['log']}]" if item.get("log") else ""
            lines.append(f"- {state.upper()} {item['name']}{why}{log}")
        lines.append("")
    if runs:
        lines += ["## measurement files", *[f"- {x}" for x in runs], ""]
    lines.append(", ".join(f"{v} {k}" for k, v in count.items() if v))
    return "\n".join(lines) + "\n"


def load_verdict(result, workload):
    """None when the workload's run counts under the load rule, else why not."""
    load = (result.get("load") or {}).get(workload) or {}
    if workload not in result.get("workloads", {}):
        return "no result for the workload"
    if not load.get("after") or not load.get("before"):
        return "no load recorded"
    if load["after"][0] >= LOAD_END:
        return f"load {load['after'][0]} at the end (limit {LOAD_END:g})"
    return None


def failures(result):
    """Text³ runs that failed, and the other editors' as a note."""
    ours, others = [], []
    for wl, data in result.get("workloads", {}).items():
        for app, x in data.items():
            n = x["summary"].get("failed")
            if n:
                (ours if app.startswith("Text³") else others).append(
                    f"{wl} {app} {n}/{x['summary']['runs']}")
    return ours, others


# ------------------------------------------------------------------ running


def out_of(cmd, **kw):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=60, **kw).stdout
    except (OSError, subprocess.SubprocessError):
        return ""


def read(path):
    try:
        return Path(path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


class Step:
    """The items of one step, written after each change, so that a dropped or
    killed run shows as unfinished and never as passed."""

    def __init__(self, out, name):
        self.out, self.name, self.items = out, name, []
        (out / "status").mkdir(parents=True, exist_ok=True)
        (out / "logs").mkdir(exist_ok=True)
        self.save()

    def save(self):
        (self.out / "status" / f"{self.name}.json").write_text(
            json.dumps(self.items, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    def add(self, name, status, reason="", log=None):
        item = {"name": name, "status": status, "reason": reason, "log": log}
        self.items.append(item)
        self.save()
        print(f"{status.upper():7} {name}" + (f": {reason}" if reason else ""), flush=True)
        return item

    def log_of(self, name):
        slug = re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")
        return self.out / "logs" / f"{self.name}-{slug}.log"

    def run(self, name, cmd, env=None, cwd=REPO, timeout=None):
        log = self.log_of(name)
        item = self.add(name, "running", log=str(log))
        with log.open("wb") as f:
            try:
                code = subprocess.run(cmd, cwd=cwd, env={**os.environ, **(env or {})}, stdout=f,
                                      stderr=subprocess.STDOUT, timeout=timeout).returncode
                reason = "" if code == 0 else f"exit {code}"
            except (OSError, subprocess.TimeoutExpired) as exc:
                code, reason = 1, str(exc)
        item.update(status="passed" if code == 0 else "failed", reason=reason)
        self.save()
        print(f"{item['status'].upper():7} {name}" + (f": {reason} (log {log})" if reason else ""),
              flush=True)
        return code == 0

    def failed(self):
        return any(x["status"] == "failed" for x in self.items)


@contextlib.contextmanager
def exclusive(out):
    """Tests, builds and measurements never overlap."""
    out.mkdir(parents=True, exist_ok=True)
    with (out / "lock").open("w") as f:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit("another step of this script is running on this machine")
        yield


def facts():
    release = os_release(read("/etc/os-release"))
    drm = sorted({os.path.basename(os.path.realpath(p))
                  for p in glob.glob("/sys/class/drm/card*/device/driver")})
    gfx, gpu = graphics(out_of(["lspci", "-nnk"]), drm)
    return release, platform.machine(), gfx, gpu


def info(out, a):
    step = Step(out, "info")
    release, machine, gfx, gpu = facts()
    ok, why = support(release, machine)
    cpu = out_of(["lscpu"], env={**os.environ, "LANG": "C"})
    cpu = [x for x in cpu.splitlines() if re.match(
        r"(Architecture|CPU\(s\)|Model name|Thread|Core|CPU max|Hypervisor|Virtualization)", x)]
    governors = sorted({read(p).strip() for p in
                        glob.glob("/sys/devices/system/cpu/cpu*/cpufreq/scaling_governor")})
    disk = shutil.disk_usage(REPO)
    display = os.environ.get("DISPLAY")
    data = {
        "ubuntu": release.get("PRETTY_NAME"), "packages_support": why,
        "kernel": platform.release(), "machine": machine, "cpu": cpu,
        "memory": [x for x in read("/proc/meminfo").splitlines()
                   if x.startswith(("MemTotal", "MemAvailable", "SwapTotal"))],
        "disks": out_of(["lsblk", "-d", "-o", "NAME,ROTA,SIZE,MODEL"]).splitlines(),
        "free_gb": round(disk.free / 1e9, 1), "graphics": gfx, "gpu": gpu,
        "cpu_governor": governors or ["not reported"],
        "display": {"DISPLAY": display, "WAYLAND_DISPLAY": os.environ.get("WAYLAND_DISPLAY"),
                    "session": os.environ.get("XDG_SESSION_TYPE"),
                    "x_sockets": sorted(os.path.basename(p) for p in glob.glob("/tmp/.X11-unix/*")),
                    "renderer": gl_renderer(out_of(["glxinfo", "-B"])) if display else None},
        "load": list(os.getloadavg()),
    }
    text = "\n".join(f"{k}: " + ("\n  " + "\n  ".join(map(str, v)) if isinstance(v, list)
                                 else str(v)) for k, v in data.items())
    clean = lambda s: scrub(s, socket.gethostname(), getpass.getuser(), str(Path.home()))
    (out / "info.json").write_text(clean(json.dumps(data, indent=1)) + "\n", encoding="utf-8")
    (out / "info.txt").write_text(clean(text) + "\n", encoding="utf-8")
    print(clean(text))
    # What else runs is the owner's business: kept here, never published.
    busy = "\n".join(out_of(["ps", "-eo", "comm,pcpu,rss", "--sort=-pcpu"]).splitlines()[:16])
    (out / "processes.txt").write_text(busy + "\n", encoding="utf-8")
    print("\nbusiest programs (processes.txt, not published):\n" + busy)
    step.add("machine written", "passed", log=str(out / "info.txt"))
    if not ok:
        step.add("release packages for this system", "skipped", why)
    return step


def check(out, a):
    step = Step(out, "check")
    release, machine, _, gpu = facts()
    ok, why = support(release, machine)
    if not ok:
        step.add("release packages for this system", "skipped", why)
    have = installed(out_of(["dpkg-query", "-W", "-f=${Package} ${Status}\n"]))
    if not have:
        step.add("package list", "failed", "dpkg-query gave nothing: not a Debian or Ubuntu system")
        return step
    need, editors, vendor, line, notes = missing_packages(
        have, release.get("VERSION_ID", "0"), gpu, shutil.which("rustup") is not None)
    step.add("packages the tests and measurements need", "failed" if need else "passed",
             "missing: " + " ".join(need) if need else "")
    if not shutil.which("rustup") and not any("rustup" == x for x in need):
        step.add("rustup", "failed", "; ".join(notes))
    for name in editors + vendor:
        step.add(f"editor {name}", "skipped", "not installed; measure leaves it out"
                 + (f"; get it from {VENDOR[name]}" if name in VENDOR else ""))
    if not shutil.which("cargo-deny"):
        step.add("cargo-deny", "skipped", "not installed (check.sh skips it): "
                 "cargo install cargo-deny --version 0.22.1 --locked")
    if line:
        print("\nTo add what is missing:\n" + line)
        (out / "apt.txt").write_text(line + "\n", encoding="utf-8")
    return step


def has_feature(name):
    text = read(REPO / "crates" / "text3-app" / "Cargo.toml")
    features = re.search(r"^\[features\]\n(.*?)(?=^\[|\Z)", text, re.M | re.S)
    return bool(features and re.search(rf"^{re.escape(name)}\s*=", features.group(1), re.M))


NO_FEATURE = "this source has no extension-code feature (#1214 not merged)"


def test(out, a):
    step = Step(out, "test")
    if not (REPO / ".git").exists() and shutil.which("git"):
        # A git archive copy: some script tests list the tracked files.
        step.run("index of the source copy", ["sh", "-c", "git init -q && git add -A"])
    step.run("toolchain", ["rustup", "toolchain", "install"])
    step.run("workspace tests", ["cargo", "test", "--workspace", "--locked"])
    step.run("check.sh --full", ["scripts/check.sh", "--full"])
    for line in read(step.log_of("check.sh --full")).splitlines():
        if line.startswith("SKIP "):
            step.add(f"check.sh: {line[5:]}", "skipped", "skipped by check.sh")
    step.run("script tests", [sys.executable, "-m", "unittest", "discover", "-s", "scripts",
                              "-p", "test_*.py"])
    if has_feature("extension-code"):
        step.run("text3-app with extension-code",
                 ["cargo", "test", "-p", "text3-app", "--locked", "--features", "extension-code"])
    else:
        step.add("text3-app with extension-code", "skipped", NO_FEATURE)
    workflow = read(REPO / ".github" / "workflows" / "ci.yml")
    step.run("release build", ["cargo", "build", "--release", "--locked", "-p", "text3-app"])
    with tempfile.TemporaryDirectory() as temp:
        for name in CI_STEPS:
            try:
                script, cwd = ci_step(workflow, name)
            except KeyError:
                step.add(f"CI: {name}", "failed", "no such step in ci.yml any more")
                continue
            if re.search(r"\bsudo\b", script):
                step.add(f"CI: {name}", "skipped", "needs root")
                continue
            run_dir = Path(temp) / str(len(step.items))
            run_dir.mkdir()
            step.run(f"CI: {name}", ["bash", "-eo", "pipefail", "-c", script], cwd=REPO / cwd,
                     env={"RUNNER_TEMP": str(run_dir)}, timeout=1800)
    return step


def package(out, a):
    step = Step(out, "package")
    ok, why = support(*facts()[:2])
    if not ok:
        step.add("support", "skipped", f"{why}; packages built here are not ones we ship")
    dist = REPO / "target" / "dist"
    shutil.rmtree(dist, ignore_errors=True)
    if not step.run("build packages", [sys.executable, "scripts/package.py"]):
        return step
    step.run("size budget", [sys.executable, "scripts/bench/size-check.py"])
    step.add("AppImage", "skipped", "Text³ ships no AppImage (Linux: portable .tar.xz and .deb)")
    with tempfile.TemporaryDirectory() as temp:
        for kind, pattern in (("tar.xz", "*-portable.tar.xz"), ("deb", "*.deb")):
            found = sorted(dist.glob(pattern))
            if not found:
                step.add(f"{kind} package", "failed", "not built")
                continue
            root = Path(temp) / kind
            root.mkdir()
            unpack = ["tar", "xf", str(found[0]), "-C", str(root)] if kind == "tar.xz" \
                else ["dpkg-deb", "-x", str(found[0]), str(root)]
            if not step.run(f"unpack the {kind}", unpack):
                continue
            exe = next((p for p in root.rglob("text3") if p.is_file()), None)
            if exe is None:
                step.add(f"{kind} binary", "failed", "no text3 in the package")
                continue
            step.run(f"{kind} binary --version", [str(exe), "--version"], timeout=60)
            step.run(f"{kind} binary opens, types, saves, quits (Xvfb)",
                     ["sh", "scripts/smoke/linux.sh"], timeout=180,
                     env={"TEXT3_BIN": str(exe), "TEXT3_SRC": str(REPO)})
    debs = sorted(dist.glob("*.deb"))
    step.add("install and remove", "skipped", "needs root; by hand: sudo apt-get install "
             f"./target/dist/{debs[0].name} && sudo apt-get remove text3" if debs
             else "needs root")
    return step


# --------------------------------------------------------------- measurement


def release_binary(spec, folder, machine):
    """(path, label) of the release to compare with: a text3 binary, or a
    tag whose portable archive is fetched and checked against its .sha256."""
    if Path(spec).is_file():
        digest = hashlib.sha256(Path(spec).read_bytes()).hexdigest()[:8]
        target = folder / "release" / "text3"
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(spec, target)
        return target, f"file-{digest}"
    if not re.fullmatch(r"v\d+\.\d+\.\d+", spec):
        raise ValueError(f"{spec} is neither a file nor a tag like v0.2.7")
    name = f"text3-{spec[1:]}-linux-{machine}-portable"
    with urllib.request.urlopen(f"{RELEASES}/{spec}/{name}.tar.xz", timeout=120) as r:
        archive = r.read()
    with urllib.request.urlopen(f"{RELEASES}/{spec}/{name}.tar.xz.sha256", timeout=60) as r:
        want = r.read().decode().split()[0]
    if hashlib.sha256(archive).hexdigest() != want:
        raise ValueError(f"{name}.tar.xz does not match its .sha256")
    folder = folder / "release"
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "package.tar.xz").write_bytes(archive)
    # The program alone, as the main build: no portable marker next to it.
    with tarfile.open(folder / "package.tar.xz") as tf:
        (folder / "text3").write_bytes(tf.extractfile(f"{name}/text3").read())
    (folder / "text3").chmod(0o755)
    return folder / "text3", spec


def x_env(display):
    env = {"DISPLAY": display}
    authority = os.environ.get("XAUTHORITY") or str(Path.home() / ".Xauthority")
    if Path(authority).is_file():
        env["XAUTHORITY"] = authority  # editors.py replaces HOME
    return env


def gpu_display(display):
    """(renderer, None) of a usable GPU X display, or (None, why not)."""
    env = {**os.environ, **x_env(display)}
    name = gl_renderer(out_of(["glxinfo", "-B"], env=env))
    if name is None:
        return None, f"no X server answers on {display}"
    if software_renderer(name):
        return None, f"{display} draws in software ({name})"
    if "XWAYLAND" in out_of(["xdpyinfo", "-queryExtensions"], env=env):
        return None, f"{display} is Xwayland: the screen cannot be read back; use an Xorg session"
    return name, None


def on_display(display, cmd):
    """`cmd` on the GPU display, or on an Xvfb with openbox of its own."""
    if display:
        return cmd, x_env(display)
    return (["xvfb-run", "-a", "-s", f"-screen 0 {SIZES}", "sh", "-c",
             'openbox >/dev/null 2>&1 & sleep 1; exec "$@"', "sh", *cmd],
            {"LIBGL_ALWAYS_SOFTWARE": "1"})


def wait_for_load(timeout=1800):
    end = time.time() + timeout
    while os.getloadavg()[0] >= LOAD_START:
        if time.time() > end:
            return False
        time.sleep(30)
    return True


@contextlib.contextmanager
def load_log(path):
    """The 1, 5 and 15 minute load every 30 s, in compose.py's format."""
    stop = threading.Event()

    def sample():
        with path.open("a") as f:
            while True:
                f.write("%d { %.2f %.2f %.2f }\n" % (time.time(), *os.getloadavg()))
                f.flush()
                if stop.wait(30):
                    return

    thread = threading.Thread(target=sample)
    thread.start()
    try:
        yield
    finally:
        stop.set()
        thread.join()


def series(step, folder, mode, display, name, workloads, args, a):
    """One editors.py call per workload, so each has its own load gate and a
    failed or set-aside one can be run again without the others."""
    folder.mkdir(parents=True, exist_ok=True)
    for workload in workloads:
        label = f"{mode} {name} {workload}"
        result = folder / f"{workload}.json"
        if result.exists():
            ours, others = failures(json.loads(result.read_text(encoding="utf-8")))
            step.add(label, "failed" if ours else "passed",
                     "; ".join(["measured in an earlier call, not repeated", *ours, *others]),
                     str(result))
            continue
        if not wait_for_load():
            step.add(label, "skipped", f"load stayed at {LOAD_START:g} or more for 30 minutes")
            continue
        partial = folder / f"{workload}.partial.json"
        cmd = [sys.executable, str(BENCH / "editors.py"), "--only", workload, *args,
               "--json", str(partial), "--md", str(folder / f"{workload}.md")]
        if a.runs:
            cmd += ["--runs", str(a.runs)]
        cmd, env = on_display(display, cmd)
        ok = step.run(label, cmd, env=env, timeout=4 * 3600)
        item = step.items[-1]
        data = json.loads(partial.read_text(encoding="utf-8")) if partial.exists() else {}
        why = load_verdict(data, workload) if ok else item["reason"]
        if why:
            aside = folder / "set-aside"
            aside.mkdir(exist_ok=True)
            if partial.exists():
                partial.rename(aside / f"{workload}-{int(time.time())}.json")
            item.update(status="failed", reason=f"{why}; set aside, run measure again")
        else:
            partial.rename(result)
            ours, others = failures(data)
            if ours:
                item.update(status="failed", reason="Text³ runs failed: " + ", ".join(ours))
            elif others:
                item["reason"] = "other editors' runs failed: " + ", ".join(others)
        step.save()


def differ(step, plain, other):
    sizes = f"{plain.stat().st_size} and {other.stat().st_size} bytes"
    same = plain.read_bytes() == other.read_bytes()
    step.add("the builds with and without extension-code differ", "failed" if same else "passed",
             "the same program twice" if same else sizes)
    return not same


def measure(out, a):
    step = Step(out, "measure")
    release, machine, _, gpu = facts()
    commit = a.commit or read(REPO / ".source-commit").strip() \
        or out_of(["git", "rev-parse", "--short", "HEAD"], cwd=REPO).strip()
    if not commit:
        step.add("commit of the source", "failed", "unknown: give --commit")
        return step
    bins = out / "bin"
    bins.mkdir(parents=True, exist_ok=True)
    build = ["cargo", "build", "--release", "--locked", "-p", "text3-app"]
    built = REPO / "target" / "release" / "text3"
    extension = has_feature("extension-code")
    if extension:
        if step.run("build with extension-code", [*build, "--features", "extension-code"]):
            shutil.copy2(built, bins / "text3-extension-code")
        else:
            extension = False
    # Built last, so target/release/text3 is the plain build again.
    if not step.run("build", build):
        return step
    main = bins / "text3"
    shutil.copy2(built, main)
    if extension:
        # Cargo may reuse an earlier build; a program against itself is no A/B.
        extension = differ(step, main, bins / "text3-extension-code")

    old, old_label = None, "none"
    if not a.release:
        step.add("main against the latest release", "skipped", "no --release given")
    elif not support(release, machine)[0]:
        step.add("main against the latest release", "skipped", support(release, machine)[1])
    else:
        try:
            old, old_label = release_binary(a.release, bins, machine)
        except (OSError, ValueError, KeyError) as exc:
            step.add("main against the latest release", "failed", str(exc))

    modes = [("software", None)]
    display = a.gpu_display or os.environ.get("DISPLAY") or ":0"
    renderer, why = gpu_display(display)
    if renderer:
        modes.append(("gpu", display))
    elif gpu:
        step.add("GPU drawing", "skipped", f"there is a GPU, but {why}")
    else:
        step.add("GPU drawing", "skipped", "no GPU found: software drawing only")

    folder = out / "measure" / f"{commit}-{old_label}" \
        / (f"runs-{a.runs}" if a.runs else "runs-default")
    cpu = next((x.split(":", 1)[1].strip() for x in out_of(["lscpu"]).splitlines()
                if x.startswith("Model name")), machine)
    for mode, shown in modes:
        base = folder / mode
        base.mkdir(parents=True, exist_ok=True)
        drawing = f"GPU ({renderer}) on an Xorg display" if shown \
            else f"Xvfb {SIZES} with openbox, Mesa software rendering"
        note = (f"{release.get('PRETTY_NAME')} {machine}, {cpu}, {os.cpu_count()} CPUs; {drawing}")
        common = ["--commit", commit, "--note", note]
        # Which renderer Text³ really drew with: one uncounted-rank run of
        # the in-app workload.
        probe, env = on_display(shown, [sys.executable, str(BENCH / "workloads.py"), "--quick",
                                        "--only", "open-10mb", "--runs", "1", "--no-build",
                                        "--binary", str(main), "--json", str(base / "renderer.json")])
        if step.run(f"{mode} renderer of Text³", probe, env=env, timeout=600):
            found = re.search(r"renderer: (.+)", read(step.log_of(f"{mode} renderer of Text³")))
            step.items[-1]["reason"] = f"{found.group(1) if found else 'not reported'}; {drawing}"
            step.save()
        with load_log(base / "host-load.log"):
            only = a.only or None
            sys.path.insert(0, str(BENCH))
            import editors
            series(step, base / "comparison", mode, shown, "comparison",
                   only or list(editors.WORKLOADS), ["--text3", str(main), *common], a)
            ab = only or AB_WORKLOADS
            if old:
                # Text³ in these files is the release, the candidate is main.
                series(step, base / "release-ab", mode, shown, f"main against {old_label}", ab,
                       ["--text3", str(old), "--candidate", str(main), "--editors", "none",
                        "--commit", commit, "--note",
                        f"{note}; 'Text³' is the release {old_label} as published, "
                        "'Text³ candidate' is main built on this machine"], a)
            if extension:
                series(step, base / "extension-ab", mode, shown, "extension-code on against off",
                       ab, ["--text3", str(main), "--candidate",
                            str(bins / "text3-extension-code"), "--editors", "none",
                            "--commit", commit, "--note",
                            f"{note}; 'Text³ candidate' is built with extension-code"], a)
            elif mode == "software":
                step.add("extension-code on against off", "skipped",
                         NO_FEATURE if not has_feature("extension-code") else "no build of its own")
        for name in not_installed(base / "comparison"):
            step.add(f"{mode} comparison with {name}", "skipped", "not installed")
        manifest(base, mode)
    return step


def results_in(folder):
    return sorted(p for p in folder.glob("*.json")
                  if p.name != "manifest.json" and not p.name.endswith(".partial.json"))


def not_installed(folder):
    """The editors the comparison's results left out."""
    return sorted({name for p in results_in(folder)
                   for name in json.loads(p.read_text(encoding="utf-8")).get("skipped", [])})


def manifest(base, mode):
    """compose.py's manifest for the comparison, when it has results."""
    parts = [p.name for p in results_in(base / "comparison")]
    if parts:
        shutil.copy2(base / "host-load.log", base / "comparison" / "host-load.log")
        day = time.strftime("%Y-%m-%d")
        (base / "comparison" / "manifest.json").write_text(json.dumps(
            {"out": f"{day}-editors-linux-machine-{mode}.json", "parts": parts,
             "host_load": "host-load.log", "reading": None}, indent=1) + "\n")


def summary(out, a):
    status = {}
    for name in STEPS:
        try:
            status[name] = json.loads((out / "status" / f"{name}.json").read_text(encoding="utf-8"))
        except (OSError, ValueError):
            status[name] = None
    files = sorted(p for p in (out / "measure").rglob("*")
                   if p.is_file() and p.suffix in (".json", ".md", ".log"))
    text = summarize(status, [str(p.relative_to(out)) for p in files])
    publish = out / "publish"
    shutil.rmtree(publish, ignore_errors=True)
    publish.mkdir(parents=True)
    clean = lambda s: scrub(s, socket.gethostname(), getpass.getuser(), str(Path.home()))
    changed = []
    for path in [out / "info.txt", out / "info.json", *files]:
        if path.is_file():
            target = publish / path.relative_to(out)
            target.parent.mkdir(parents=True, exist_ok=True)
            original = read(path)
            target.write_text(clean(original), encoding="utf-8")
            if path in files and clean(original) != original:
                changed.append(str(path.relative_to(out)))
    # A result is never altered silently.
    if changed:
        text += "\nMeasurement files in publish/ changed by the name filter (compare " \
            "with the originals): " + ", ".join(changed) + "\n"
    (publish / "summary.md").write_text(clean(text), encoding="utf-8")
    print("\n" + text)
    print(f"logs: {out / 'logs'}\nto copy back: {publish}")
    return any(x["status"] != "passed" and x["status"] != "skipped"
               for items in status.values() if items for x in items)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("step", choices=[*STEPS, "summary", "all"])
    ap.add_argument("--out", type=Path, default=REPO / "target" / "linux-machine")
    ap.add_argument("--release", help="measure: a release tag (v0.2.7) or a text3 binary")
    ap.add_argument("--runs", type=int, help="measure: runs per workload (default: editors.py's)")
    ap.add_argument("--only", nargs="+", help="measure: these workloads only")
    ap.add_argument("--gpu-display", help="measure: the Xorg display on the GPU (default :0)")
    ap.add_argument("--commit", help="commit of this source (default: .source-commit)")
    a = ap.parse_args(argv)
    if sys.platform != "linux":
        sys.exit("this script runs on the Linux machine only")
    os.environ["PATH"] = f"{Path.home() / '.cargo' / 'bin'}:{os.environ.get('PATH', '')}"
    out = a.out.resolve()
    if a.step == "summary":
        return int(summary(out, a))
    functions = {"info": info, "check": check, "test": test, "package": package,
                 "measure": measure}
    failed = False
    with exclusive(out):
        if a.step == "all":
            # Statuses of an earlier run would read as this one's.
            shutil.rmtree(out / "status", ignore_errors=True)
        for name in STEPS if a.step == "all" else [a.step]:
            step = functions[name](out, a)
            failed |= step.failed()
            if a.step == "all" and name == "check" and step.failed():
                print("\nstopping: add what is missing (above), then run again")
                break
        if a.step == "all":
            failed |= summary(out, a)
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
