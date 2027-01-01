#!/usr/bin/env python3
"""Compare Text³ with other editors on Linux (X11), Windows and macOS (#290).

Editors: Linux, Sublime Text, Visual Studio Code, gedit, GNOME Text
Editor, Mousepad, Geany and Kate; Windows, Notepad++, Sublime Text, Visual
Studio Code and Notepad; macOS, TextEdit, CotEditor, Sublime Text and
Visual Studio Code; each when installed. Every editor, Text³ included,
is driven and measured from outside, the same way, with no in-app probe:

  start          a 2000-line file: time to the first window naming the
                 file; memory after --settle seconds idle (default 5;
                 D45 reads macOS idle footprint with --settle 30)
  open-10mb      a generated 10 MB / 100 MB log file: time to the window,
  open-100mb     and time until the editor has finished: the last moment
                 its processes were busy (over 30 % of one CPU in 0.1 s)
                 before a whole second under 5 % (loading, layout and
                 first paint are done); memory one second later
  type           typing latency, Typometer's method: a key ("m") is sent
  type-10mb      as synthetic input (XTEST / SendInput / CGEvent) and the
                 screen is read back until the editor's window changes
                 (macOS: ScreenCaptureKit frames, scripts/bench/
                 mac-helper.swift, with their display times); 40 keys per
                 run at the start of the 2000-line and the 10 MB file
  pagedown-10mb  the same with Page Down, 30 presses through the 10 MB file
  open-long-line / type-long-line-end / scroll-long-line-end
                 5 MiB single-line JSON: open, 40 keys at end, 30 Page Up
                 keys from end (default wrapping; missed keys retained)
  find-100mb     find "timeout": CPU-quiet activity proxy; first-match and
                 count-completion timings explicitly unavailable
  idle-60s       60 s after opening 10 MiB and settling: endpoint CPU seconds,
                 macOS interrupt wakeups; unavailable elsewhere

--dry-run prints a plan without discovering editors or touching the display.
Extended methods and limitations: docs/BENCHMARKS.md (#783).

Typing and Page Down run in a 1000 × 700 window, focused, the caret moved
to the start with Ctrl+Home. Before the first key the window is watched
until it shows at most two images for 0.7 s (the caret on and off, any
animation over): their difference is the noise floor, and only a larger
change counts as the response. Before
each key the window must be still for 30 ms; keys are 120–190 ms apart.
Since #750 only the window's content area is compared, by the same rule
for every editor on a platform (docs/BENCHMARKS.md): without the title
bar (Linux and Windows grab the client area, which still has bars an
editor draws itself; macOS leaves out the rows of a titled window's
title bar, NSWindow.frameRect, 32 pt on macOS 27) and without every byte
that changed while the window was idle for IDLE_S after it settled. The
limit is noise + max(48, noise/2), noise being the largest idle change of
the content area (unmasked); a key counts at the first frame whose
content change is over the limit (Typometer's first change). The frames
are recorded until the window settles (SETTLE_S without a new frame) for
diagnostics: the settled change, its time, timeouts, and the first frame
with at least half of the settled change (half_latency_ms, not ranked).
A run fails if more than MASK_LIMIT of its content area was left out.
The comparison before #750 (whole grab, largest idle change in 0.7 s as
the noise floor) is recorded on the same frames (full_*), for comparison
only.

Every launch gets a fresh scratch profile (Linux: HOME and XDG folders,
its own D-Bus session; Windows: Text³'s TEXT3_* folders, Notepad++
-multiInst -nosession; macOS: `open -n`, Text³'s TEXT3_* folders, VS
Code's --user-data-dir, saved windows ignored, and each file opened from
a clone in the profile, since TextEdit saves typed text in place), so nothing of the user's is read or changed and
single-instance editors start a new process. One discarded warm-up launch
per editor; rounds alternate the order of the editors. Editors that are
not installed are skipped and listed.

Memory: Linux and macOS, resident memory of the editor's processes summed
(macOS also the physical footprint); Windows, working set and private
bytes of the editor's processes.

Usage (Linux inside an X session, e.g. xvfb-run with openbox; Windows in
the interactive desktop session; macOS from a process with the Screen
Recording and Accessibility permissions):
  scripts/bench/editors.py [--only start type ...] [--runs N]
      [--text3 PATH] [--npp PATH] [--json out.json] [--md out.md]
It opens, types into and closes windows on the display while it runs.
"""

import argparse
import datetime
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from workloads import MIB, dataset  # noqa: E402  (same folder)

REPO = Path(__file__).resolve().parents[2]
WINDOWS = os.name == "nt"
MACOS = sys.platform == "darwin"

# name -> (file, kind, runs, extra)
WORKLOADS = {
    "start": ("small", "start", 10, {}),
    "open-10mb": (10 * MIB, "open", 5, {}),
    "open-100mb": (100 * MIB, "open", 5, {}),
    "type": ("small", "keys", 3, {"key": "m", "count": 40}),
    "type-10mb": (10 * MIB, "keys", 3, {"key": "m", "count": 40}),
    "pagedown-10mb": (10 * MIB, "keys", 3, {"key": "pagedown", "count": 30}),
    "open-long-line": ("json", "open", 5, {}),
    "type-long-line-end": ("json", "keys", 3, {"key": "m", "count": 40, "end": True}),
    "scroll-long-line-end": ("json", "keys", 3, {"key": "pageup", "count": 30, "end": True}),
    "find-100mb": (100 * MIB, "find", 3, {}),
    "idle-60s": (10 * MIB, "idle", 3, {}),
}

QUIET_S = 1.0  # idle for this long = finished
QUIET_CPU = 0.05  # share of one CPU allowed while "idle"
BUSY_WINDOW_S = 0.1
BUSY_CPU = 0.3  # more than this share of one CPU over BUSY_WINDOW_S = working
SAMPLE_S = 0.02
OPEN_TIMEOUT_S = 180
KEY_TIMEOUT_S = 2.0
WIN_W, WIN_H = 1000, 700


def long_line_dataset(data, size=5 * MIB):
    """Our own deterministic minified JSON fixture: one line, exactly size bytes."""
    data.mkdir(parents=True, exist_ok=True)
    path = data / f"long-json-v1-{size}.json"
    prefix, suffix = b'{"payload":"', b'"}'
    if size < len(prefix) + len(suffix):
        raise ValueError("JSON size too small")
    # Rewrite: never trust a stale or edited cache as benchmark input.
    with path.open("wb") as f:
        f.write(prefix)
        remaining = size - len(prefix) - len(suffix)
        block = b"abcdefghijklmnopqrstuvwxyz0123456789" * 1024
        while remaining:
            part = block[:remaining]
            f.write(part)
            remaining -= len(part)
        f.write(suffix)
    return path


def idle_measurement(be, run, seconds=60):
    """Endpoint CPU counter delta; reject process churn or failed counter reads.

    Processes which start and exit between endpoints cannot be observed. This
    is an endpoint estimate, not lifetime accounting of short-lived children.
    """
    out = {"idle_cpu_s": None, "idle_interrupt_wakeups": None,
           "unavailable": {"idle_interrupt_wakeups": "no comparable wakeup counter in these backends"},
           "idle_cpu_scope": "same editor processes at both endpoints; transient children excluded"}
    try:
        if hasattr(be, "focused") and not be.focused():
            raise ValueError("editor lost focus before idle observation")
        before = be.cpu_snapshot(run)
        wake_before = getattr(be, "interrupt_wakeups", None)
        began = now()
        remaining = seconds
        while remaining > 0:
            interval = min(1.0, remaining)
            time.sleep(interval)
            remaining -= interval
            if hasattr(be, "focused") and not be.focused():
                raise ValueError("editor lost focus during idle observation")
        after = be.cpu_snapshot(run)
        wake_after = getattr(be, "interrupt_wakeups", None)
        out["idle_elapsed_s"] = now() - began
        if hasattr(be, "focused") and not be.focused():
            raise ValueError("editor lost focus during idle observation")
        if not before or before.keys() != after.keys():
            raise ValueError("editor process set changed or empty")
        deltas = [after[p] - value for p, value in before.items()]
        if any(d < 0 for d in deltas):
            raise ValueError("CPU counter decreased")
        out["idle_cpu_s"] = sum(deltas)
        if wake_before is not None and wake_after is not None:
            delta = wake_after - wake_before
            if delta < 0:
                out["unavailable"]["idle_interrupt_wakeups"] = "wakeup counter decreased"
            else:
                out["idle_interrupt_wakeups"] = delta
                del out["unavailable"]["idle_interrupt_wakeups"]
    except (OSError, ValueError, KeyError) as exc:
        out["unavailable"]["idle_cpu_s"] = str(exc)
    return out


def find_measurement(be, run):
    """Drive the find bar; CPU quiet is only an activity proxy, not a result."""
    began = now()
    be.ctrl_f()
    time.sleep(0.3)
    be.ctrl_a()
    for key in "timeout":
        be.key(key)
    be.key("enter")
    query_run = {**run, "t0": now()}
    out = {"find_query": "timeout", "find_first_match_ms": None,
           "find_count_ms": None, "find_quiet_ms": None,
           "unavailable": {"find_first_match_ms": "no semantic match observer",
                           "find_count_ms": "no semantic count-completion observer"}}
    try:
        initial = be.cpu_snapshot(run)
        if not initial:
            raise ValueError("editor process set empty")

        def strict_cpu(_run):
            if not be.focused():
                raise FocusLost
            sample = be.cpu_snapshot(run)
            if sample.keys() != initial.keys() or any(sample[p] < initial[p] for p in initial):
                raise ValueError("editor process set changed or CPU counter decreased")
            return sum(sample.values())

        from types import SimpleNamespace
        quiet = wait_quiet(SimpleNamespace(cpu_s=strict_cpu), query_run, OPEN_TIMEOUT_S)
    except (OSError, ValueError, KeyError) as exc:
        out["error"] = "find CPU observation failed: " + str(exc)
        return out
    if quiet is None:
        out["error"] = "find CPU quiet timeout"
    else:
        out["find_quiet_ms"] = (now() - began) * 1000
    return out


def now():
    return time.perf_counter()


def load_average():
    """1, 5 and 15 minute load averages (None on Windows): recorded with
    each workload so a busy machine shows in the results (#733)."""
    try:
        return [round(x, 2) for x in os.getloadavg()]
    except (AttributeError, OSError):
        return None


def diff_bytes(a, b):
    """Number of differing bytes between two equal-length images."""
    if a == b:
        return 0
    x = (int.from_bytes(a, "little") ^ int.from_bytes(b, "little")).to_bytes(len(a), "little")
    return len(x) - x.count(0)


# Fresh profiles for VS Code and Sublime Text: no telemetry, update checks,
# welcome pages or restored sessions (hot exit would bring typed text back
# in the next run).
VSCODE_SETTINGS = json.dumps({
    "workbench.startupEditor": "none", "telemetry.telemetryLevel": "off",
    "update.mode": "none", "extensions.autoCheckUpdates": False,
    "extensions.autoUpdate": False, "security.workspace.trust.enabled": False,
    "workbench.enableExperiments": False, "workbench.tips.enabled": False,
    "chat.disableAIFeatures": True, "files.hotExit": "off",
    "window.restoreWindows": "none",
}, indent=1)
VSCODE_ARGS = ["--new-window", "--skip-welcome",
               "--skip-release-notes", "--disable-workspace-trust",
               "--user-data-dir", "{profile}/vscode", "--extensions-dir", "{profile}/vscode-ext"]
VSCODE_SETUP = [("{profile}/vscode/User/settings.json", VSCODE_SETTINGS)]
SUBLIME_PREFS = json.dumps({"hot_exit": "disabled", "remember_open_files": False,
                            "update_check": False}, indent=1)


def expand(x, profile):
    return x.replace("{profile}", str(profile))


def setup_files(ed, profile):
    for path, content in ed.get("setup", []):
        f = Path(expand(path, profile))
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text(content, encoding="utf-8")


def require_text3(path, macos=None):
    """The Text³ to measure, or a SystemExit with the path that is expected.

    A run without Text³ is never a result (#807): other editors may be
    skipped when not installed, Text³ may not. On macOS the path is the
    `Text³.app` bundle; the `text3` binary inside a bundle
    (`Text³.app/Contents/MacOS/text3`) is accepted and means its bundle.
    """
    macos = MACOS if macos is None else macos
    p = Path(path)
    if not macos:
        if not p.is_file():
            raise SystemExit(f"error: Text³ not found at {p} (--text3 must be the text3 "
                             "executable, for example target/release/text3); not measuring without it")
        return str(p)
    if p.is_file() and p.parent.name == "MacOS" and p.parent.parent.name == "Contents" \
            and p.parents[2].suffix == ".app":
        p = p.parents[2]
    if not (p.is_dir() and p.suffix == ".app"):
        raise SystemExit(f"error: Text³ not found at {p}. On macOS --text3 must be the Text³.app "
                         "bundle (or the text3 binary inside it), built with "
                         "scripts/macos-bundle.sh release (target/release/Text³.app); a bare "
                         "target/release/text3 is not accepted; not measuring without it")
    return str(p)


def text3_version(exe):
    try:
        out = subprocess.run([str(exe), "--version"], capture_output=True, text=True,
                             encoding="utf-8", timeout=20).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        out = ""
    return out.split()[-1] if out else None


# --------------------------------------------------------------- Linux / X11


class X11:
    def __init__(self):
        from Xlib import X, XK, display  # python3-xlib
        from Xlib.ext import xtest

        self.X, self.XK, self.xtest = X, XK, xtest
        self.d = display.Display()
        self.root = self.d.screen().root
        self.sw = self.d.screen().width_in_pixels
        self.sh = self.d.screen().height_in_pixels
        self.tck = os.sysconf("SC_CLK_TCK")

    # (name, command, Debian package for size and version, profile files)
    EDITORS = [
        ("Sublime Text", ["subl", "--new-window"], "sublime-text",
         [("{profile}/.config/sublime-text/Packages/User/Preferences.sublime-settings",
           SUBLIME_PREFS)]),
        # The Electron binary itself: the `code` script starts it detached
        # and exits, which would end the D-Bus session it runs in.
        ("Visual Studio Code", ["/usr/share/code/code", *VSCODE_ARGS], "code", VSCODE_SETUP),
        ("gedit", ["gedit", "--new-window"], "gedit", []),
        ("GNOME Text Editor", ["gnome-text-editor", "--standalone"], "gnome-text-editor", []),
        ("Mousepad", ["mousepad"], "mousepad", []),
        ("Geany", ["geany", "--new-instance"], "geany", []),
        ("Kate", ["kate", "--new"], "kate", []),
    ]

    def dpkg(self, pkg, field):
        r = subprocess.run(["dpkg-query", "-W", f"-f=${{{field}}}", pkg],
                           capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else None

    def editors(self, a):
        found, skipped = [], []
        t3 = Path(a.text3)
        if t3.exists():
            found.append({"app": "Text³", "cmd": [str(t3)], "version": text3_version(t3),
                          "size_mib": round(t3.stat().st_size / MIB, 1),
                          "size_note": "binary"})
        for name, cmd, pkg, setup in self.EDITORS:
            if not shutil.which(cmd[0]):
                skipped.append(name)
                continue
            found.append({"app": name, "cmd": cmd, "setup": setup,
                          "version": self.dpkg(pkg, "Version"),
                          "size_mib": round(int(self.dpkg(pkg, "Installed-Size") or 0) / 1024, 1),
                          "size_note": "package, without shared system libraries"})
        return found, skipped

    def windows(self):
        """(window, title, _NET_WM_PID or None) of viewable windows."""
        X, d = self.X, self.d
        out, stack = [], [self.root]
        net_name, net_pid = d.intern_atom("_NET_WM_NAME"), d.intern_atom("_NET_WM_PID")
        while stack:
            w = stack.pop()
            try:
                if w.get_attributes().map_state == X.IsViewable:
                    name = w.get_full_property(net_name, 0)
                    title = name.value.decode("utf-8", "replace") if name else w.get_wm_name()
                    if title:
                        pid = w.get_full_property(net_pid, X.AnyPropertyType)
                        out.append((w, title if isinstance(title, str) else title.decode(),
                                    int(pid.value[0]) if pid else None))
                stack.extend(w.query_tree().children)
            except Exception:
                continue
        return out

    def find(self, run, name):
        for w, title, pid in self.windows():
            if name in title:
                if pid:  # editors that detach (Kate) run in a session of their own
                    s = self.sid_of(pid)
                    if s:
                        run["sessions"].add(s)
                return w
        return None

    def gone(self, name):
        return not any(name in t for _, t, _ in self.windows())

    @staticmethod
    def sid_of(pid):
        try:
            with open(f"/proc/{pid}/stat") as f:
                return int(f.read().rsplit(")", 1)[1].split()[3])
        except OSError:
            return None

    @staticmethod
    def comm(pid):
        try:
            with open(f"/proc/{pid}/comm") as f:
                return f.read().strip()
        except OSError:
            return ""

    def pids(self, run):
        """The editor's processes: its sessions, without our D-Bus daemon."""
        out = set()
        for p in os.listdir("/proc"):
            if not p.isdigit():
                continue
            try:
                with open(f"/proc/{p}/stat") as f:
                    fields = f.read().rsplit(")", 1)[1].split()
            except OSError:
                continue
            if int(fields[3]) in run["sessions"] and self.comm(int(p)) != "dbus-daemon":
                out.add(int(p))
        return out

    def cpu_snapshot(self, run):
        out = {}
        for pid in self.pids(run):
            fields = Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()
            out[(pid, fields[19])] = (int(fields[11]) + int(fields[12])) / self.tck
        return out

    def cpu_s(self, run):
        total = 0
        for p in self.pids(run):
            try:
                with open(f"/proc/{p}/stat") as f:
                    fields = f.read().rsplit(")", 1)[1].split()
                total += int(fields[11]) + int(fields[12])
            except OSError:
                pass
        return total / self.tck

    def memory(self, run):
        kib = 0
        for p in self.pids(run):
            try:
                with open(f"/proc/{p}/status") as f:
                    for ln in f:
                        if ln.startswith("VmRSS:"):
                            kib += int(ln.split()[1])
            except OSError:
                pass
        return {"rss_mib": round(kib / 1024, 1)}

    def launch(self, ed, file, profile):
        home = Path(profile)
        env = dict(os.environ)
        env.update(
            HOME=str(home), XDG_CONFIG_HOME=str(home / ".config"),
            XDG_DATA_HOME=str(home / ".local/share"), XDG_CACHE_HOME=str(home / ".cache"),
            XDG_STATE_HOME=str(home / ".local/state"),
            TEXT3_CONFIG_DIR=str(home / "t3c"), TEXT3_RECOVERY_DIR=str(home / "t3r"),
            TEXT3_NO_SESSION="1", TEXT3_LOCALE="en-US", LANG="en_US.UTF-8",
            TEXT3_MEASURE_STARTUP=str(home / PROBE),
        )
        setup_files(ed, profile)
        cmd = [expand(x, profile) for x in ed["cmd"]]
        t0 = now()
        proc = subprocess.Popen(["dbus-run-session", "--", *cmd, str(file)], env=env,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                start_new_session=True)
        return {"t0": t0, "proc": proc, "sessions": {proc.pid}}

    def stop(self, run):
        import signal

        proc = run["proc"]
        try:
            os.killpg(proc.pid, signal.SIGTERM)
            proc.wait(5)
        except Exception:
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.wait()
        for p in self.pids(run):
            try:
                os.kill(p, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                # Gone, or a helper of the system's that runs as root
                # (fusermount3): that one ends with the editor.
                pass

    def prepare(self, win):
        """Resize to WIN_W × WIN_H, raise and focus; returns the grab rect."""
        win.configure(width=WIN_W, height=WIN_H)
        win.raise_window()
        self.d.sync()
        time.sleep(0.3)
        self._focus_win = win.id
        win.set_input_focus(self.X.RevertToParent, self.X.CurrentTime)
        self.d.sync()
        time.sleep(0.2)
        g = win.get_geometry()
        c = self.root.translate_coords(win, 0, 0)
        x, y = max(0, c.x), max(0, c.y)
        return (x, y, min(g.width, self.sw - x), min(g.height, self.sh - y))

    def grab(self, rect):
        x, y, w, h = rect
        return self.root.get_image(x, y, w, h, self.X.ZPixmap, 0xFFFFFFFF).data

    def _code(self, keysym):
        return self.d.keysym_to_keycode(self.XK.string_to_keysym(keysym))

    def focused(self):
        try:
            win = self.d.get_input_focus().focus
            for _ in range(32):
                if win.id == self._focus_win:
                    return True
                if win.id == self.root.id:
                    break
                win = win.query_tree().parent
        except Exception:
            return False
        return False

    def key(self, key):
        if not self.focused():
            raise FocusLost
        sym = {"pagedown": "Next", "pageup": "Prior", "enter": "Return"}.get(key, key)
        code = self._code(sym)
        self.xtest.fake_input(self.d, self.X.KeyPress, code)
        self.xtest.fake_input(self.d, self.X.KeyRelease, code)
        self.d.sync()

    def ctrl_home(self):
        self._ctrl("Home")

    def ctrl_end(self):
        self._ctrl("End")

    def ctrl_f(self):
        self._ctrl("f")

    def ctrl_a(self):
        self._ctrl("a")

    def _ctrl(self, key):
        if not self.focused():
            raise FocusLost
        ctrl, home = self._code("Control_L"), self._code(key)
        for kind, code in ((self.X.KeyPress, ctrl), (self.X.KeyPress, home),
                           (self.X.KeyRelease, home), (self.X.KeyRelease, ctrl)):
            self.xtest.fake_input(self.d, kind, code)
        self.d.sync()

    def describe(self):
        return {"display": os.environ.get("DISPLAY"),
                "screen": f"{self.sw}x{self.sh}"}


# ------------------------------------------------------------------- Windows


class Win32:
    def __init__(self):
        import ctypes
        from ctypes import wintypes as wt

        self.c, self.wt = ctypes, wt
        self.u = ctypes.WinDLL("user32", use_last_error=True)
        self.g = ctypes.WinDLL("gdi32")
        self.k = ctypes.WinDLL("kernel32", use_last_error=True)
        self.psapi = ctypes.WinDLL("psapi")
        try:
            ctypes.WinDLL("shcore").SetProcessDpiAwareness(2)
        except Exception:
            self.u.SetProcessDPIAware()
        self.u.GetWindowTextW.argtypes = [wt.HWND, wt.LPWSTR, ctypes.c_int]
        self.u.GetWindowThreadProcessId.argtypes = [wt.HWND, ctypes.POINTER(wt.DWORD)]
        self.k.OpenProcess.restype = wt.HANDLE
        self.u.GetDC.restype = wt.HDC
        self.u.GetDC.argtypes = [wt.HWND]
        self.g.CreateCompatibleDC.restype = wt.HDC
        self.g.CreateCompatibleDC.argtypes = [wt.HDC]
        self.g.CreateCompatibleBitmap.restype = wt.HBITMAP
        self.g.CreateCompatibleBitmap.argtypes = [wt.HDC, ctypes.c_int, ctypes.c_int]
        self.u.MoveWindow.argtypes = [wt.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int,
                                      ctypes.c_int, wt.BOOL]
        self.u.SetForegroundWindow.argtypes = [wt.HWND]
        self.u.BringWindowToTop.argtypes = [wt.HWND]
        self.u.AttachThreadInput.argtypes = [wt.DWORD, wt.DWORD, wt.BOOL]
        self.u.SwitchToThisWindow.argtypes = [wt.HWND, wt.BOOL]
        self.u.GetForegroundWindow.restype = wt.HWND
        self.u.ShowWindow.argtypes = [wt.HWND, ctypes.c_int]
        self.u.GetClientRect.argtypes = [wt.HWND, ctypes.POINTER(wt.RECT)]
        self.u.ClientToScreen.argtypes = [wt.HWND, ctypes.POINTER(wt.POINT)]
        self.k.GetProcessTimes.argtypes = [wt.HANDLE] + [ctypes.POINTER(wt.FILETIME)] * 4
        self.k.GetExitCodeProcess.argtypes = [wt.HANDLE, ctypes.POINTER(wt.DWORD)]
        self.k.CloseHandle.argtypes = [wt.HANDLE]
        self.k.CreateToolhelp32Snapshot.restype = wt.HANDLE
        self.k.CreateToolhelp32Snapshot.argtypes = [wt.DWORD, wt.DWORD]
        self.k.Process32FirstW.argtypes = [wt.HANDLE, ctypes.c_void_p]
        self.k.Process32NextW.argtypes = [wt.HANDLE, ctypes.c_void_p]
        self.psapi.GetProcessMemoryInfo.argtypes = [wt.HANDLE, ctypes.c_void_p, wt.DWORD]
        self.g.SelectObject.restype = wt.HGDIOBJ
        self.g.SelectObject.argtypes = [wt.HDC, wt.HGDIOBJ]
        self.g.BitBlt.argtypes = [wt.HDC, ctypes.c_int, ctypes.c_int, ctypes.c_int,
                                  ctypes.c_int, wt.HDC, ctypes.c_int, ctypes.c_int, wt.DWORD]
        self.g.GetDIBits.argtypes = [wt.HDC, wt.HBITMAP, wt.UINT, wt.UINT, ctypes.c_void_p,
                                     ctypes.c_void_p, wt.UINT]
        self._grab = None
        self._win = None

    IMAGES = ["text3.exe", "notepad++.exe", "Notepad.exe", "sublime_text.exe", "Code.exe"]

    def ps(self, script):
        r = subprocess.run(["powershell", "-NoProfile", "-Command", script],
                           capture_output=True, text=True)
        return r.stdout.strip() or None

    def folder_mib(self, path):
        p = Path(path)
        if p.is_file():
            return round(p.stat().st_size / MIB, 1)
        try:
            return round(sum(f.stat().st_size for f in p.rglob("*") if f.is_file()) / MIB, 1)
        except OSError:
            return None

    def editors(self, a):
        found, skipped = [], []
        t3 = Path(a.text3)
        if t3.exists():
            found.append({"app": "Text³", "cmd": [str(t3.resolve())],
                          "version": text3_version(t3),
                          "size_mib": self.folder_mib(t3), "size_note": "executable"})
            if a.text3_wgpu:
                # The renderer a Windows PC without OpenGL falls back to.
                found.append({**found[-1], "app": "Text³ (wgpu)",
                              "env": {"TEXT3_RENDERER": "wgpu"}})
        npp = Path(a.npp)
        if npp.exists():
            found.append({"app": "Notepad++", "cmd": [str(npp), "-multiInst", "-nosession"],
                          "version": self.ps(f"(Get-Item '{npp}').VersionInfo.ProductVersion"),
                          "size_mib": self.folder_mib(npp.parent), "size_note": "portable folder"})
        else:
            skipped.append("Notepad++")
        subl = Path(a.subl)
        if subl.exists():
            data = subl.parent / "Data"  # portable: settings and session here
            found.append({"app": "Sublime Text", "cmd": [str(subl)],
                          "setup": [(str(data / "Packages/User/Preferences.sublime-settings"),
                                     SUBLIME_PREFS)],
                          "cleanup": [str(data / "Local")],
                          "version": self.ps(f"(Get-Item '{subl}').VersionInfo.ProductVersion"),
                          "size_mib": self.folder_mib(subl.parent), "size_note": "portable folder"})
        else:
            skipped.append("Sublime Text")
        code = Path(a.code)
        if code.exists():
            found.append({"app": "Visual Studio Code", "cmd": [str(code), *VSCODE_ARGS],
                          "setup": VSCODE_SETUP,
                          "version": self.ps(f"(Get-Item '{code}').VersionInfo.ProductVersion"),
                          "size_mib": self.folder_mib(code.parent), "size_note": "zip folder"})
        else:
            skipped.append("Visual Studio Code")
        info = self.ps("$p = Get-AppxPackage Microsoft.WindowsNotepad; "
                       "if ($p) { \"$($p.Version)|$($p.InstallLocation)\" }")
        if info:
            ver, loc = info.split("|", 1)
            found.append({"app": "Notepad", "cmd": ["notepad.exe"], "version": ver,
                          "size_mib": self.folder_mib(loc), "size_note": "package folder"})
        elif Path(os.environ.get("WINDIR", "C:/Windows"), "notepad.exe").exists():
            exe = Path(os.environ.get("WINDIR", "C:/Windows"), "notepad.exe")
            found.append({"app": "Notepad", "cmd": [str(exe)],
                          "version": self.ps(f"(Get-Item '{exe}').VersionInfo.ProductVersion"),
                          "size_mib": self.folder_mib(exe), "size_note": "executable"})
        else:
            skipped.append("Notepad")
        return found, skipped

    def windows(self):
        c, wt, u = self.c, self.wt, self.u
        out = []
        buf = c.create_unicode_buffer(512)

        @c.WINFUNCTYPE(wt.BOOL, wt.HWND, wt.LPARAM)
        def cb(h, _):
            if u.IsWindowVisible(h):
                n = u.GetWindowTextW(h, buf, 512)
                if n:
                    pid = wt.DWORD()
                    u.GetWindowThreadProcessId(h, c.byref(pid))
                    out.append((h, buf.value, pid.value))
            return True

        u.EnumWindows(cb, 0)
        return out

    def find(self, run, name):
        for h, title, pid in self.windows():
            if name.lower() in title.lower():
                run["pids"].add(pid)
                return h
        return None

    def gone(self, name):
        return not any(name.lower() in t.lower() for _, t, _ in self.windows())

    def _open(self, pid):
        # PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ
        return self.k.OpenProcess(0x1000 | 0x0010, False, pid)

    def tree(self, run):
        """The started processes, the windows' processes and all their
        descendants (VS Code runs many; Text³ may restart itself)."""
        c, wt = self.c, self.wt

        class PE(c.Structure):
            _fields_ = [("dwSize", wt.DWORD), ("cntUsage", wt.DWORD),
                        ("th32ProcessID", wt.DWORD), ("th32DefaultHeapID", c.c_void_p),
                        ("th32ModuleID", wt.DWORD), ("cntThreads", wt.DWORD),
                        ("th32ParentProcessID", wt.DWORD), ("pcPriClassBase", c.c_long),
                        ("dwFlags", wt.DWORD), ("szExeFile", c.c_wchar * 260)]

        snap = self.k.CreateToolhelp32Snapshot(0x2, 0)
        parents = {}
        e = PE()
        e.dwSize = c.sizeof(PE)
        ok = self.k.Process32FirstW(snap, c.byref(e))
        # Only editor executables count: a parent PID may have been reused.
        names = {n.lower() for n in (*self.IMAGES, Path(run["ed"]["cmd"][0]).name)}
        while ok:
            exe = e.szExeFile.lower()
            if exe in names or exe.startswith("plugin_host"):
                parents[e.th32ProcessID] = e.th32ParentProcessID
            ok = self.k.Process32NextW(snap, c.byref(e))
        self.k.CloseHandle(snap)
        out = {p for p in run["pids"] if p in parents}
        grew = True
        while grew:
            grew = False
            for pid, parent in parents.items():
                if parent in out and pid not in out:
                    out.add(pid)
                    grew = True
        run["pids"] |= out
        return out

    def cpu_snapshot(self, run):
        out = {}
        for pid in self.tree(run):
            handle = self._open(pid)
            if not handle:
                raise OSError("cannot read editor CPU counter")
            try:
                ft = [self.wt.FILETIME() for _ in range(4)]
                if not self.k.GetProcessTimes(handle, *[self.c.byref(f) for f in ft]):
                    raise OSError("cannot read editor CPU counter")
                values = [(f.dwHighDateTime << 32) | f.dwLowDateTime for f in ft]
                out[(pid, values[0])] = sum(values[2:]) / 1e7
            finally:
                self.k.CloseHandle(handle)
        return out

    def cpu_s(self, run):
        c, wt = self.c, self.wt
        total = 0
        for pid in self.tree(run):
            h = self._open(pid)
            if not h:
                continue
            ft = [wt.FILETIME() for _ in range(4)]
            if self.k.GetProcessTimes(h, *[c.byref(f) for f in ft]):
                for f in ft[2:]:
                    total += (f.dwHighDateTime << 32 | f.dwLowDateTime) / 1e7
            self.k.CloseHandle(h)
        return total

    def memory(self, run):
        c, wt = self.c, self.wt

        class PMC(c.Structure):
            _fields_ = [("cb", wt.DWORD), ("PageFaultCount", wt.DWORD),
                        ("PeakWorkingSetSize", c.c_size_t), ("WorkingSetSize", c.c_size_t),
                        ("QuotaPeakPagedPoolUsage", c.c_size_t),
                        ("QuotaPagedPoolUsage", c.c_size_t),
                        ("QuotaPeakNonPagedPoolUsage", c.c_size_t),
                        ("QuotaNonPagedPoolUsage", c.c_size_t),
                        ("PagefileUsage", c.c_size_t), ("PeakPagefileUsage", c.c_size_t),
                        ("PrivateUsage", c.c_size_t)]

        ws = priv = 0
        for pid in self.tree(run):
            h = self._open(pid)
            if not h:
                continue
            m = PMC()
            m.cb = c.sizeof(PMC)
            alive = wt.DWORD()
            self.k.GetExitCodeProcess(h, c.byref(alive))
            if alive.value == 259 and self.psapi.GetProcessMemoryInfo(h, c.byref(m), m.cb):
                ws += m.WorkingSetSize
                priv += m.PrivateUsage
            self.k.CloseHandle(h)
        return {"ws_mib": round(ws / MIB, 1), "private_mib": round(priv / MIB, 1)}

    def launch(self, ed, file, profile):
        env = dict(os.environ)
        env.update(TEXT3_CONFIG_DIR=str(Path(profile) / "t3c"),
                   TEXT3_RECOVERY_DIR=str(Path(profile) / "t3r"),
                   TEXT3_NO_SESSION="1", TEXT3_LOCALE="en-US",
                   TEXT3_MEASURE_STARTUP=str(Path(profile) / PROBE), **ed.get("env", {}))
        setup_files(ed, profile)
        cmd = [expand(x, profile) for x in ed["cmd"]]
        t0 = now()
        proc = subprocess.Popen([*cmd, str(file)], env=env)
        return {"t0": t0, "proc": proc, "pids": {proc.pid}, "ed": ed}

    def stop(self, run):
        # By image name, never by PID: Windows reuses the PID of a process
        # that has exited (Notepad's launcher exits at once), and killing a
        # reused PID's tree once took the CI runner's own processes with it.
        for image in {*self.IMAGES, Path(run["ed"]["cmd"][0]).name}:
            subprocess.run(["taskkill", "/F", "/IM", image], capture_output=True)
        try:
            run["proc"].wait(5)
        except Exception:
            pass
        for d in run["ed"].get("cleanup", []):
            time.sleep(0.3)
            shutil.rmtree(d, ignore_errors=True)
        # Notepad reopens the last session's tabs, typed text included.
        tabs = Path(os.environ.get("LOCALAPPDATA", ""),
                    "Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState")
        if tabs.is_dir():
            time.sleep(0.3)
            shutil.rmtree(tabs, ignore_errors=True)

    def prepare(self, win):
        u, c, wt = self.u, self.c, self.wt
        u.ShowWindow(win, 9)  # SW_RESTORE
        u.MoveWindow(win, 0, 0, WIN_W, WIN_H, True)
        # No Alt-key trick: it would open the editor's menu bar. The editor
        # was started by this process, so it may take the foreground.
        for _ in range(3):
            if u.GetForegroundWindow() == win:
                break
            u.SwitchToThisWindow(win, True)
            u.SetForegroundWindow(win)
            time.sleep(0.2)
        if u.GetForegroundWindow() != win:
            # Started from a terminal, this process may not take the
            # foreground (Windows' foreground lock): join the input queue
            # of the window that has it, which lifts the lock.
            fg = u.GetForegroundWindow()
            me = self.k.GetCurrentThreadId()
            them = u.GetWindowThreadProcessId(fg, None)
            u.AttachThreadInput(me, them, True)
            u.BringWindowToTop(win)
            u.SetForegroundWindow(win)
            u.AttachThreadInput(me, them, False)
        self._win = win
        time.sleep(0.4)
        rc = wt.RECT()
        u.GetClientRect(win, c.byref(rc))
        pt = wt.POINT(0, 0)
        u.ClientToScreen(win, c.byref(pt))
        return (pt.x, pt.y, rc.right, rc.bottom)

    def grab(self, rect):
        c, g, u = self.c, self.g, self.u
        x, y, w, h = rect
        if self._grab is None or self._grab[0] != (w, h):
            screen = u.GetDC(0)
            mem = g.CreateCompatibleDC(screen)
            bmp = g.CreateCompatibleBitmap(screen, w, h)
            g.SelectObject(mem, bmp)

            class BIH(c.Structure):
                _fields_ = [("biSize", c.c_uint32), ("biWidth", c.c_int32),
                            ("biHeight", c.c_int32), ("biPlanes", c.c_uint16),
                            ("biBitCount", c.c_uint16), ("biCompression", c.c_uint32),
                            ("biSizeImage", c.c_uint32), ("biXPelsPerMeter", c.c_int32),
                            ("biYPelsPerMeter", c.c_int32), ("biClrUsed", c.c_uint32),
                            ("biClrImportant", c.c_uint32)]

            bih = BIH()
            bih.biSize, bih.biWidth, bih.biHeight = c.sizeof(BIH), w, -h
            bih.biPlanes, bih.biBitCount = 1, 32
            self._grab = ((w, h), screen, mem, bmp, bih, c.create_string_buffer(w * h * 4))
        _, screen, mem, bmp, bih, buf = self._grab
        g.BitBlt(mem, 0, 0, w, h, screen, x, y, 0x00CC0020)  # SRCCOPY
        g.GetDIBits(mem, bmp, 0, h, buf, c.byref(bih), 0)
        return buf.raw

    def _tap(self, vk):
        self.u.keybd_event(vk, 0, 0, 0)
        self.u.keybd_event(vk, 0, 2, 0)

    def focused(self):
        return self.u.GetForegroundWindow() == self._win

    def key(self, key):
        # Keys go to whichever window has the foreground: never type into
        # another one, and never count its silence as a missed key.
        if not self.focused():
            raise FocusLost
        self._tap({"pagedown": 0x22, "pageup": 0x21, "enter": 0x0D}.get(key, ord(key.upper()) if len(key) == 1 else 0))

    def ctrl_home(self):
        self._ctrl(0x24)

    def ctrl_end(self):
        self._ctrl(0x23)

    def ctrl_f(self):
        self._ctrl(0x46)

    def ctrl_a(self):
        self._ctrl(0x41)

    def _ctrl(self, key):
        if not self.focused():
            raise FocusLost
        self.u.keybd_event(0x11, 0, 0, 0)
        self._tap(key)
        self.u.keybd_event(0x11, 0, 2, 0)

    def describe(self):
        w, h = self.u.GetSystemMetrics(0), self.u.GetSystemMetrics(1)
        return {"screen": f"{w}x{h}"}


# -------------------------------------------------------------------- macOS


class Mac:
    """Windows, processes, keys and frames through mac-helper.swift."""

    def __init__(self):
        self.tmp = Path(tempfile.mkdtemp(prefix="mac-helper-"))
        helper = self.tmp / "mac-helper"
        subprocess.run(["swiftc", "-O", "-o", str(helper),
                        str(Path(__file__).with_name("mac-helper.swift"))], check=True)
        self.h = subprocess.Popen([str(helper)], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True, bufsize=1)
        # Title bar rows left out of the comparison (#750).
        self.top = round(self.call("titlebar")["pt"])
        self.extra = {}

    def call(self, line):
        self.h.stdin.write(line + "\n")
        self.h.stdin.flush()
        return json.loads(self.h.stdout.readline())

    @staticmethod
    def plist(app, key):
        import plistlib
        try:
            with open(Path(app) / "Contents" / "Info.plist", "rb") as f:
                return plistlib.load(f).get(key)
        except (OSError, ValueError):
            return None

    @staticmethod
    def folder_mib(path):
        out = subprocess.run(["du", "-sk", str(path)], capture_output=True, text=True).stdout
        return round(int(out.split()[0]) / 1024, 1) if out else None

    def editors(self, a):
        apps = [
            ("Text³", a.text3, ["--env", "TEXT3_CONFIG_DIR={profile}/t3c",
                                "--env", "TEXT3_RECOVERY_DIR={profile}/t3r",
                                "--env", "TEXT3_NO_SESSION=1", "--env", "TEXT3_LOCALE=en-US",
                                "--env", "TEXT3_MEASURE_STARTUP={profile}/" + PROBE], []),
            ("TextEdit", "/System/Applications/TextEdit.app", [],
             ["-ApplePersistenceIgnoreState", "YES"]),
            ("CotEditor", "/Applications/CotEditor.app", [],
             ["-ApplePersistenceIgnoreState", "YES"]),
            ("Sublime Text", "/Applications/Sublime Text.app", [], []),
            ("Visual Studio Code", "/Applications/Visual Studio Code.app", [], VSCODE_ARGS),
        ]
        found, skipped = [], []
        for name, path, env, args in apps:
            if not Path(path).is_dir():
                skipped.append(name)
                continue
            ed = {"app": name, "bundle": str(Path(path).resolve()), "env": env, "args": args,
                  "cmd": [str(Path(path).resolve())],
                  "version": self.plist(path, "CFBundleShortVersionString"),
                  "size_mib": self.folder_mib(path), "size_note": "app bundle"}
            if name == "Visual Studio Code":
                ed["setup"] = VSCODE_SETUP
                ed["file_arg"] = True
            if name == "Sublime Text":
                ed["skip"] = True  # no separate profile: would touch the user's settings
            found.append(ed)
        for ed in [e for e in found if e.get("skip")]:
            found.remove(ed)
            skipped.append(ed["app"] + " (shares the user's profile)")
        return found, skipped

    def windows(self):
        return self.call("windows")

    def pids(self, run):
        now_pids = set(self.call("procs " + run["ed"]["bundle"] + "/"))
        run["pids"] = now_pids - run["base"]
        return run["pids"]

    def find(self, run, name):
        pids = self.pids(run)
        for w in self.windows():
            if w["pid"] in pids and name in w["name"] and w["w"] > 100:
                return w
        return None

    def gone(self, name):
        return not any(name in w["name"] for w in self.windows())

    def cpu_s(self, run):
        pids = self.pids(run)
        return self.call("usage " + " ".join(map(str, pids)))["cpu_s"] if pids else 0.0

    def memory(self, run):
        u = self.call("usage " + " ".join(map(str, self.pids(run))))
        return {"rss_mib": round(u["rss"] / MIB, 1), "footprint_mib": round(u["footprint"] / MIB, 1)}

    def launch(self, ed, file, profile):
        setup_files(ed, profile)
        # A clone (no copy of the data) in the profile: TextEdit saves typed
        # text into the file it opened.
        clone = Path(profile) / file.name
        subprocess.run(["cp", "-c", str(file), str(clone)], check=True)
        base = set(self.call("procs " + ed["bundle"] + "/"))
        cmd = ["open", "-n", "-a", ed["bundle"], *[expand(x, profile) for x in ed["env"]]]
        if ed.get("file_arg"):
            # VS Code ignores an open-document event sent while its new
            # instance is still starting: the file goes in its arguments.
            cmd += ["--args", *[expand(x, profile) for x in ed["args"]], str(clone)]
        else:
            cmd.append(str(clone))
            if ed["args"]:
                cmd += ["--args", *[expand(x, profile) for x in ed["args"]]]
        t0 = now()
        proc = subprocess.Popen(cmd)
        return {"t0": t0, "proc": proc, "pids": set(), "base": base, "ed": ed}

    def stop(self, run):
        import signal
        for _ in range(3):
            pids = self.pids(run)
            if not pids:
                break
            for p in pids:
                try:
                    os.kill(p, signal.SIGKILL)
                except OSError:
                    pass
            time.sleep(0.3)
        try:
            run["proc"].wait(5)
        except Exception:
            pass

    def prepare(self, win):
        self._focus_pid = win["pid"]
        w = self.call(f"prepare {win['pid']} {win['name']}")
        if "error" in w:
            w = win
        return (w["x"], w["y"], w["w"], w["h"], w["id"])

    def latencies(self, rect, key, count):
        r = self.call(f"keys {rect[4]} {key} {count} {self.top}")
        if r.get("error") == "focus lost":
            raise FocusLost
        if "error" in r:
            self.extra = {}
            return [], count, 0
        self.extra = {k: r[k] for k in ("top", "masked", "content_bytes", "hit_bytes",
                                        "final_bytes", "settled_ms", "timeouts", "limit",
                                        "half_latency_ms", "limit_rule", "mask_skipped", "rounding",
                                        "full_latency_ms", "full_missed", "full_late",
                                        "full_noise")}
        return r["latency_ms"], r["missed"], r["noise"]

    def ctrl_home(self):
        self.key("cmdup")

    def ctrl_end(self):
        self.key("cmddown")

    def ctrl_f(self):
        self.key("cmdf")

    def ctrl_a(self):
        self.key("cmda")

    def focused(self):
        return self.call("frontpid") == self._focus_pid

    def front_app(self):
        """Name of the app in front, or None (#807, #833)."""
        try:
            return self.call("front").get("name") or None
        except (OSError, ValueError, AttributeError):
            return None

    def key(self, key):
        if not self.focused():
            raise FocusLost
        self.call("key " + key)

    def cpu_snapshot(self, run):
        out = {}
        self.interrupt_wakeups = 0
        for pid in self.pids(run):
            usage = self.call(f"usage {pid}")
            if usage.get("read_count") != 1:
                raise OSError("cannot read editor CPU counter")
            out[(pid, usage["start_ticks"])] = usage["cpu_s"]
            self.interrupt_wakeups += usage["interrupt_wakeups"]
        return out

    def describe(self):
        out = subprocess.run(["system_profiler", "SPDisplaysDataType"], capture_output=True,
                             text=True).stdout
        res = [x.split(":", 1)[1].strip() for x in out.splitlines() if "Resolution" in x]
        return {"screen": res[0] if res else None}


# ------------------------------------------------------------ measurement


class FocusLost(Exception):
    """The editor lost the keyboard to another window mid-measurement."""


def wait_window(be, run, name, timeout):
    while now() - run["t0"] < timeout:
        w = be.find(run, name)
        if w:
            return w, (now() - run["t0"]) * 1000
        time.sleep(0.001)
    return None, None


def wait_quiet(be, run, timeout):
    """Time (ms from launch) when the editor's work ended, once it has then
    stayed idle (under QUIET_CPU of one CPU) for QUIET_S. The work ended at
    the last sample where the preceding BUSY_WINDOW_S used more than
    BUSY_CPU of one CPU, so a blinking caret does not count as work."""
    samples = [(now(), be.cpu_s(run))]
    busy_until = samples[0][0]
    j = 0
    while now() - run["t0"] < timeout:
        time.sleep(SAMPLE_S)
        t = now()
        samples.append((t, be.cpu_s(run)))
        while samples[j + 1][0] <= t - BUSY_WINDOW_S:
            j += 1
        tj, cj = samples[j]
        if t - tj >= BUSY_WINDOW_S and samples[-1][1] - cj > BUSY_CPU * (t - tj):
            busy_until = t
        start = [s for s in samples if s[0] <= t - QUIET_S]
        if start and samples[-1][1] - start[-1][1] <= QUIET_CPU * (t - start[-1][0]):
            return (busy_until - run["t0"]) * 1000
    return None


IDLE_S = 2.0  # idle observation for the content-area mask (#750)
MASK_LIMIT = 0.01  # a key run fails if more of its content area changed while idle
NONZERO = bytes([0] + [255] * 255)  # bytes.translate: changed byte -> 0xFF


def settle_screen(be, rect, timeout=6.0):
    """Wait until the window shows at most two images over 0.7 s (the caret
    on and off; animations such as fading scroll bars have ended). Returns
    the difference between those two images (the noise floor before #750)
    and the images."""
    end = now() + timeout
    while True:
        imgs = []
        stop = now() + 0.7
        while now() < stop:
            img = be.grab(rect)
            if img not in imgs:
                imgs.append(img)
            time.sleep(0.02)
        if len(imgs) <= 2 or now() > end:
            return max((diff_bytes(imgs[0], b) for b in imgs[1:]), default=0), imgs


def changed(a, b):
    """0xFF for each byte that differs between two equal-length images, as
    an int (bit masks over whole windows are fast as Python ints)."""
    x = (int.from_bytes(a, "little") ^ int.from_bytes(b, "little")).to_bytes(len(a), "little")
    return int.from_bytes(x.translate(NONZERO), "little")


def idle_mask(be, rect, imgs, seconds=IDLE_S):
    """Every byte that changed while the window was idle (#750), and the
    largest idle change of the content area (the noise floor)."""
    first, mask, most = imgs[0], 0, 0
    for img in imgs[1:]:
        mask |= changed(first, img)
        most = max(most, diff_bytes(first, img))
    end = now() + seconds
    while now() < end:
        img = be.grab(rect)
        mask |= changed(first, img)
        if len(img) == len(first):
            most = max(most, diff_bytes(first, img))
        time.sleep(0.02)
    return mask, most


def masked_diff(a, b, keep):
    """Differing bytes outside the idle mask (`keep` = its complement)."""
    if a == b:
        return 0
    if len(a) != len(b):
        return len(a)
    x = (changed(a, b) & keep).to_bytes(len(a), "little")
    return len(x) - x.count(0)


def wait_still(be, rect, timeout=1.0):
    img = be.grab(rect)
    end = now() + timeout
    while now() < end:
        time.sleep(0.03)
        nxt = be.grab(rect)
        if nxt == img:
            return img
        img = nxt
    return img


SETTLE_S = 0.15  # settled: no new image for this long after a change over the limit


def response(seen, limit, full_limit):
    """The response to one key from the images after it (#750, docs/
    BENCHMARKS.md): seen = [(time, content change, whole-grab change)].
    Returns (time of the first image whose content change is over `limit`
    (Typometer's first change; this is what is ranked), its bytes, the
    settled (last) image's change, the settled time, the first image over
    `limit` with at least half of the settled change (a diagnostic, not
    ranked), the first whole-grab image over full_limit (the method before
    #750))."""
    final = seen[-1][1] if seen else 0
    first = next((x for x in seen if x[1] > limit), None)
    half = next((x[0] for x in seen if x[1] > limit and 2 * x[1] >= final), None)
    full = next((x[0] for x in seen if x[2] > full_limit), None)
    return ((first[0] if first else None), (first[1] if first else 0), final,
            (seen[-1][0] if seen else None), half, full)


WATCH_BATCH = 32  # images held before they are compared and dropped (memory)


def watch_key(be, rect, base, t0, keep, threshold):
    """Images after a key until the window settles: changed by more than
    the threshold, then the same image for SETTLE_S (at most
    KEY_TIMEOUT_S). Only (time, image) is kept while waiting, so every
    grab takes the same time; at most WATCH_BATCH images are held, then
    they are compared and dropped (a window that animates for 2 s would
    otherwise hold hundreds of grabs). Returns ([(time, content change,
    whole-grab change)], settled?, mask skips)."""
    pending, last, last_change, seen, skipped = [], base, t0, [], 0

    def compare():
        nonlocal skipped
        for ti, im in pending:
            if len(im) != len(base):
                skipped += 1
            seen.append((ti, masked_diff(im, base, keep), diff_bytes(im, base)))
        pending.clear()

    while now() - t0 <= KEY_TIMEOUT_S:
        img = be.grab(rect)
        t = now()
        if img != last:
            pending.append((t, img))
            last, last_change = img, t
            if len(pending) >= WATCH_BATCH:
                compare()
        elif (pending or seen) and t - last_change >= SETTLE_S:
            compare()
            if any(x[1] > threshold for x in seen):
                return seen, True, skipped
            last_change = t  # only small changes so far: keep waiting
        time.sleep(0.0005)
    compare()
    return seen, False, skipped


def key_latencies(be, rect, key, count):
    """Content area (#750) and, for comparison, the method before it, on
    the same keys: (latencies, missed, noise, extra)."""
    full_noise, imgs = settle_screen(be, rect)
    full_threshold = full_noise + max(48, full_noise // 2)
    mask, noise = idle_mask(be, rect, imgs)
    keep = ((1 << (8 * len(imgs[0]))) - 1) ^ mask
    threshold = noise + max(48, noise // 2)
    lat, missed, hit_bytes, final_bytes, half_lat, settled_lat = [], 0, [], [], [], []
    timeouts, skipped = 0, 0
    full_lat, full_missed, full_late = [], 0, 0
    for i in range(count):
        time.sleep(0.12 + (i % 5) * 0.017)
        base = wait_still(be, rect)
        t0 = now()
        be.key(key)
        seen, settled, skips = watch_key(be, rect, base, t0, keep, threshold)
        skipped += skips
        timeouts += not settled
        hit, nbytes, final, last, half, full = response(seen, threshold, full_threshold)
        ms = lambda t: round((t - t0) * 1000, 2)
        if hit is None:
            missed += 1
        else:
            lat.append(ms(hit))
            hit_bytes.append(nbytes)
            final_bytes.append(final)
            half_lat.append(ms(half) if half is not None else None)
            settled_lat.append(ms(last))
        if full is not None and (hit is None or full <= hit):
            full_lat.append(ms(full))
        elif hit is not None:
            full_late += 1
        else:
            full_missed += 1
    extra = {"top": 0, "masked": bin(mask).count("1") // 8, "content_bytes": len(imgs[0]),
             "hit_bytes": hit_bytes, "final_bytes": final_bytes, "settled_ms": settled_lat,
             "timeouts": timeouts, "limit": threshold, "half_latency_ms": half_lat, "limit_rule": "idle-content",
             "mask_skipped": skipped, "full_latency_ms": full_lat, "full_missed": full_missed,
             "full_late": full_late, "full_noise": full_noise}
    return lat, missed, noise, extra


def measure(be, ed, file, kind, extra, settle, profile_seed):
    profile = Path(tempfile.mkdtemp(prefix="ed-"))
    (profile / "t3c").mkdir()
    # Text³'s first-start offer would be a second window: answered already.
    (profile / "t3c" / "settings").write_text(
        "text3-settings 1\ncheck_updates=false\ndefault_apps_asked=true\nupdates_asked=true\nsupport_note_off=true\n")
    if profile_seed:  # remembered renderer choice, as on a user's second start
        (profile / "t3c" / "renderer").write_text(profile_seed)
    name = file.name
    end = now() + 10
    while not be.gone(name) and now() < end:
        time.sleep(0.02)
    run = be.launch(ed, file, profile)
    out = {}
    try:
        win, out["window_ms"] = wait_window(be, run, name, 60)
        if win is None:
            out["error"] = "no window"
            return out, profile
        if kind == "start":
            time.sleep(settle)
            out.update(be.memory(run))
            marks = start_marks(profile / PROBE)
            if marks:
                out["marks_ms"] = marks
            return out, profile
        out["ready_ms"] = wait_quiet(be, run, OPEN_TIMEOUT_S)
        if out["ready_ms"] is None:
            out["error"] = "not idle"
            return out, profile
        if kind == "open":
            time.sleep(1)
            out.update(be.memory(run))
            marks = start_marks(profile / PROBE)
            if marks:
                out["marks_ms"] = marks
            return out, profile
        if kind == "idle":
            be.prepare(win)
            time.sleep(settle)
            out.update(idle_measurement(be, run))
            return out, profile
        be.find(run, name)
        rect = be.prepare(win)
        try:
            be.ctrl_end() if extra.get("end") else be.ctrl_home()
            time.sleep(0.3)
            wait_quiet_after(be, run)
            if kind == "find":
                out.update(find_measurement(be, run))
                return out, profile
            if hasattr(be, "latencies"):
                lat, missed, noise = be.latencies(rect, extra["key"], extra["count"])
                more = be.extra
            else:
                lat, missed, noise, more = key_latencies(be, rect, extra["key"], extra["count"])
        except FocusLost:
            out["error"] = "another window took the keyboard"
            # Name the app in front, so a run disturbed by someone using the
            # machine says so instead of leaving it to a guess (#807).
            owner = getattr(be, "front_app", lambda: None)()
            if isinstance(owner, str) and owner:
                out["focus_taken_by"] = owner
                out["error"] += f" ({owner})"
            return out, profile
        out.update(latency_ms=lat, missed=missed, noise=noise, rect=list(rect))
        out.update(more)
        if more.get("content_bytes") and more["masked"] > MASK_LIMIT * more["content_bytes"]:
            # More than a little of the window kept changing while idle: the
            # content area is not a fair comparison (docs/BENCHMARKS.md).
            out["error"] = "idle changes over 1 % of the content area"
        if missed * 2 > extra["count"]:
            # Most keys changed nothing on screen: the measurement failed
            # (keys went elsewhere, or the grab saw something else), and
            # the few hits are noise, not latency.
            out["error"] = "most keys not seen on screen"
        if SHOTS and hasattr(be, "grab"):
            save_ppm(be.grab(rect), rect, SHOTS / f"{ed['app']}-{name}-{extra['key']}.ppm")
        return out, profile
    finally:
        be.stop(run)


def save_ppm(img, rect, path):
    """The window as a PPM image (--shots: check what the keys did)."""
    w, h = rect[2], rect[3]
    rgb = bytearray(w * h * 3)
    rgb[0::3], rgb[1::3], rgb[2::3] = img[2::4], img[1::4], img[0::4]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(f"P6 {w} {h} 255\n".encode() + bytes(rgb))


SHOTS = None

# Text³'s own start-up timings (crates/text3-app/src/startprobe.rs): where
# its start time goes, next to the window time measured from outside.
PROBE = "startprobe.txt"


def start_marks(path):
    """The in-process marks of the first start-up line in `path`, in ms."""
    try:
        line = path.read_text().splitlines()[0]
    except (OSError, IndexError):
        return None
    marks = {}
    for part in line.split():
        k, _, v = part.partition("=")
        if k.endswith("_ms"):
            try:
                marks[k[:-3]] = float(v)
            except ValueError:
                pass
    return marks or None


def wait_quiet_after(be, run, limit=20):
    t = {"t0": now(), **{k: v for k, v in run.items() if k != "t0"}}
    wait_quiet(be, t, limit)


def nearest_rank(xs, q):
    s = sorted(xs)
    return s[max(0, round(len(s) * q) - 1)] if s else None


def med(xs):
    xs = [x for x in xs if x is not None]
    return round(statistics.median(xs), 1) if xs else None


def summarize(kind, runs):
    ok = [r for r in runs if "error" not in r]
    s = {"runs": len(runs), "failed": len(runs) - len(ok)}
    errors = sorted({r["error"] for r in runs if "error" in r})
    if errors:
        s["errors"] = errors
    unavailable = {}
    for r in runs:
        for key, reason in r.get("unavailable", {}).items():
            unavailable.setdefault(key, set()).add(reason)
    if unavailable:
        s["unavailable"] = {key: "; ".join(sorted(reasons)) for key, reasons in unavailable.items()}
    if not ok:
        return s
    s["window_ms_median"] = med([r["window_ms"] for r in ok])
    s["window_ms_p95"] = nearest_rank([r["window_ms"] for r in ok], 0.95)
    if kind in ("open", "idle", "find"):
        s["ready_ms_median"] = med([r["ready_ms"] for r in ok])
        s["ready_ms_p95"] = nearest_rank([r["ready_ms"] for r in ok], 0.95)
    for key in ("idle_cpu_s", "idle_elapsed_s", "idle_interrupt_wakeups", "find_quiet_ms",
                "find_first_match_ms", "find_count_ms"):
        if any(key in r for r in ok):
            values = [r[key] for r in ok if r.get(key) is not None]
            s[key + "_median"] = statistics.median(values) if values else None
            s[key + "_p95"] = nearest_rank(values, 0.95)
    if kind == "keys":
        lat = [x for r in ok for x in r["latency_ms"]]
        s["latency_ms_median"] = med(lat)
        s["latency_ms_p95"] = nearest_rank(lat, 0.95)
        s["keys"] = len(lat)
        s["missed"] = sum(r["missed"] for r in ok)
        s["timeouts"] = sum(r.get("timeouts", 0) for r in ok)
        if any("limit" in r for r in ok):  # per run: the noise and the limit it gave
            s["noise_runs"] = [r.get("noise") for r in ok]
            s["limit_runs"] = [r.get("limit") for r in ok]
        full = [x for r in ok for x in r.get("full_latency_ms", [])]
        if full:  # the whole-window comparison (before #750), for comparison only
            s["full_latency_ms_median"] = med(full)
            s["full_latency_ms_p95"] = nearest_rank(full, 0.95)
            s["full_missed"] = sum(r.get("full_missed", 0) for r in ok)
            s["full_late"] = sum(r.get("full_late", 0) for r in ok)
    for k in ("rss_mib", "footprint_mib", "ws_mib", "private_mib"):
        if any(k in r for r in ok):
            s[k + "_median"] = med([r.get(k) for r in ok])
    marks = [r["marks_ms"] for r in ok if "marks_ms" in r]
    if marks:
        # Every mark any run has (some depend on timing or a warm-up), in
        # the order they were reached.
        medians = {k: med([m.get(k) for m in marks]) for k in {k: 0 for m in marks for k in m}}
        s["marks_ms_median"] = dict(sorted(medians.items(), key=lambda kv: kv[1]))
    return s


# ------------------------------------------------------------------ report

MEM_COLS = [("rss_mib_median", "Memory (RSS)")]
WIN_MEM_COLS = [("ws_mib_median", "Working set"), ("private_mib_median", "Private")]


def fmt(v, unit=""):
    return "—" if v is None else f"{v:,.0f}{unit}" if v >= 100 else f"{v:,.1f}{unit}"


def markdown(result):
    mem_cols = WIN_MEM_COLS if result["platform"] == "windows" else MEM_COLS
    lines = [f"Editors on {result['os']} ({result['machine']}, {result['cpus']} CPUs), "
             f"{result['date']}. Method: scripts/bench/editors.py.", ""]
    apps = [e["app"] for e in result["editors"]]
    titles = {
        "open-long-line": "Open 5 MiB single-line JSON",
        "type-long-line-end": "Typing at end of 5 MiB single-line JSON",
        "scroll-long-line-end": "Page Up from end of 5 MiB single-line JSON",
        "start": "Start with a 2000-line file",
        "open-10mb": "Open a 10 MB file",
        "open-100mb": "Open a 100 MB file",
        "type": "Typing latency, 2000-line file",
        "type-10mb": "Typing latency, 10 MB file",
        "pagedown-10mb": "Page Down latency, 10 MB file",
    }
    for wl, data in result["workloads"].items():
        kind = WORKLOADS[wl][1]
        title = titles.get(wl, wl)
        if kind == "start" and "settle_s" in result:
            title += f", memory {result['settle_s']:g} s after the window"
        if kind in ("idle", "find"):
            continue  # Render these together once, with their method limitations below.
        lines += [f"### {title}", ""]
        if kind == "start":
            head = ["Editor", "Window, median / p95"] + [t for _, t in mem_cols]
        elif kind == "open":
            head = ["Editor", "Window", "Ready, median / p95"] + [t for _, t in mem_cols]
        else:
            head = ["Editor", "Key to screen, median / p95", "Keys", "Missed"]
        lines += ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
        for app in apps:
            s = data.get(app, {}).get("summary")
            if not s:
                continue
            if "window_ms_median" not in s:
                row = [app] + ["failed: " + ", ".join(s.get("errors", []))] + \
                    [""] * (len(head) - 2)
            elif kind == "start":
                row = [app, f"{fmt(s['window_ms_median'])} / {fmt(s['window_ms_p95'])} ms"] + \
                    [fmt(s.get(k), " MiB") for k, _ in mem_cols]
            elif kind == "open":
                row = [app, fmt(s["window_ms_median"], " ms"),
                       f"{fmt(s['ready_ms_median'])} / {fmt(s['ready_ms_p95'])} ms"] + \
                    [fmt(s.get(k), " MiB") for k, _ in mem_cols]
            else:
                row = [app, f"{fmt(s['latency_ms_median'])} / {fmt(s['latency_ms_p95'])} ms",
                       str(s["keys"]), str(s["missed"])]
            if s.get("failed") and "window_ms_median" in s:
                row[0] += f" ({s['failed']} of {s['runs']} runs failed)"
            lines.append("| " + " | ".join(row) + " |")
        lines.append("")
        for app in apps:
            marks = data.get(app, {}).get("summary", {}).get("marks_ms_median")
            if marks:
                lines += [f"{app} inside, median ms since its main(): " + ", ".join(
                    f"{k} {fmt(v)}" for k, v in marks.items()) + ".", ""]
    from report import extended_editors_section
    extended = {wl: data for wl, data in result["workloads"].items()
                if WORKLOADS[wl][1] in ("idle", "find")}
    lines += extended_editors_section({**result, "workloads": extended})
    lines += ["| Editor | Version | Size |", "|---|---|---|"]
    for e in result["editors"]:
        lines.append(f"| {e['app']} | {e['version']} | {fmt(e['size_mib'], ' MiB')} "
                     f"({e['size_note']}) |")
    if result["skipped"]:
        lines += ["", "Not installed, skipped: " + ", ".join(result["skipped"]) + "."]
    return "\n".join(lines) + "\n"


# -------------------------------------------------------------------- main


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--only", nargs="*", choices=list(WORKLOADS), help="workloads to run")
    ap.add_argument("--runs", type=int, help="runs per workload (default: per workload)")
    ap.add_argument("--settle", type=float, default=5, help="idle seconds before 'start' memory")
    exe = "text3.exe" if WINDOWS else "Text³.app" if MACOS else "text3"
    ap.add_argument("--text3", default=str(REPO / "target" / "release" / exe))
    ap.add_argument("--npp", default=r"C:\npp\notepad++.exe", help="Notepad++ (Windows)")
    ap.add_argument("--subl", default=r"C:\subl\sublime_text.exe",
                    help="Sublime Text, portable (Windows)")
    ap.add_argument("--code", default=r"C:\vscode\Code.exe", help="VS Code, zip (Windows)")
    ap.add_argument("--text3-wgpu", action="store_true",
                    help="Windows: also measure Text³ with wgpu (Direct3D) instead of OpenGL")
    ap.add_argument("--candidate", help="also measure this Text³ build (before/after)")
    ap.add_argument("--editors", nargs="*",
                    help="measure only these other editors (names); Text³ always runs")
    ap.add_argument("--data", type=Path, default=Path(tempfile.gettempdir()) / "text3-editors")
    ap.add_argument("--json", type=Path)
    ap.add_argument("--md", type=Path)
    ap.add_argument("--note", help="describe the machine (docs/PERFORMANCE.md)")
    ap.add_argument("--commit", help="Text³ commit measured")
    ap.add_argument("--shots", type=Path, help="save the window after each key run here")
    ap.add_argument("--dry-run", action="store_true", help="print plan without GUI or editor discovery")
    a = ap.parse_args()
    if a.runs is not None and a.runs < 1:
        ap.error("--runs must be positive")
    if a.settle < 0:
        ap.error("--settle must be nonnegative")
    if a.dry_run:
        print(json.dumps({"kind": "editors-plan", "measured": False,
                          "workloads": {name: WORKLOADS[name] for name in a.only or WORKLOADS}}, indent=2))
        return
    global SHOTS
    SHOTS = a.shots

    a.text3 = require_text3(a.text3)
    be = Win32() if WINDOWS else Mac() if MACOS else X11()
    editors, skipped = be.editors(a)
    if a.candidate:  # another Text³ build, measured in the same rounds
        cand = Path(a.candidate).resolve()
        if MACOS:
            t3 = next(e for e in editors if e["app"] == "Text³")
            editors.insert(1, {**t3, "app": "Text³ candidate", "bundle": str(cand),
                               "cmd": [str(cand)], "size_mib": Mac.folder_mib(cand)})
        else:
            editors.insert(1, {"app": "Text³ candidate", "cmd": [str(cand)],
                               "version": text3_version(cand),
                               "size_mib": round(cand.stat().st_size / MIB, 1),
                               "size_note": "binary"})
    if a.editors:
        # Text³ (and a candidate build) are always measured: the subject.
        editors = [e for e in editors if e["app"] in a.editors or e["app"].startswith("Text³")]
    names = a.only or list(WORKLOADS)
    work = Path(tempfile.mkdtemp(prefix="editors-"))
    small = work / "editors-sample.txt"
    small.write_text("".join(f"line {i}: the quick brown fox\n" for i in range(2000)))

    seeds = {}
    for ed in editors:  # warm-up, discarded; keeps Text³'s remembered renderer
        out, profile = measure(be, ed, small, "start", {}, 1, None)
        seed = profile / "t3c" / "renderer"
        if seed.exists():
            seeds[ed["app"]] = seed.read_text()
        shutil.rmtree(profile, ignore_errors=True)
        print(f"warm-up {ed['app']}: {out}", flush=True)

    result = {
        "kind": "editors", "tool": "scripts/bench/editors.py", "format": 1,
        "note": a.note, "commit": a.commit,
        "date": datetime.date.today().isoformat(), "settle_s": a.settle,
        "platform": "windows" if WINDOWS else "macos" if MACOS else "linux",
        "os": platform.platform(), "machine": platform.machine(), "cpus": os.cpu_count(),
        **be.describe(),
        "editors": [{k: e[k] for k in ("app", "version", "size_mib", "size_note")}
                    for e in editors],
        "skipped": skipped, "workloads": {},
    }
    for wl in names:
        spec, kind, runs, extra = WORKLOADS[wl]
        file = small if spec == "small" else long_line_dataset(a.data) if spec == "json" else dataset(a.data, spec)
        raw = {e["app"]: [] for e in editors}
        load_before, began = load_average(), time.time()
        for r in range(a.runs or runs):
            order = editors if r % 2 == 0 else list(reversed(editors))
            for ed in order:
                out, profile = measure(be, ed, file, kind, extra, a.settle, seeds.get(ed["app"]))
                shutil.rmtree(profile, ignore_errors=True)
                raw[ed["app"]].append(out)
                brief = {k: v for k, v in out.items() if k != "latency_ms"}
                if "latency_ms" in out and out["latency_ms"]:
                    brief["latency_median"] = med(out["latency_ms"])
                print(f"{wl} run {r + 1} {ed['app']}: {brief}", flush=True)
                time.sleep(0.5)
        result["workloads"][wl] = {
            app: {"summary": summarize(kind, rs), "raw": rs} for app, rs in raw.items()
        }
        # Wall-clock times too: a VM's host load can be matched to them.
        result.setdefault("load", {})[wl] = {"before": load_before, "after": load_average(),
                                             "start": round(began), "end": round(time.time())}
        if a.json:  # keep what is done if a later workload breaks
            a.json.parent.mkdir(parents=True, exist_ok=True)
            a.json.write_text(json.dumps(result, indent=1, ensure_ascii=False) + "\n",
                              encoding="utf-8")

    md = markdown(result)
    print("\n" + md)
    if a.md:
        a.md.write_text(md, encoding="utf-8")
    shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
