#!/usr/bin/env python3
"""Input-to-screen from a #492 present-latency trace (macOS, Metal).

The traced build (docs/performance/present-latency-492.patch) writes
"<CLOCK_UPTIME_RAW ns> <tag> ..." lines to TEXT3X_TRACE. This joins each
input with the first drawable presented after it that has a screen time.

presentedTime is not always there (#674). After about 0.8-1 s without a
frame from the window, the window server shows the next drawables (the
first ~15-25 ms of frames) without frame timing: `presentedTime` is 0
although the drawable reached the screen (ScreenCaptureKit sees it) and
the presented handler is still called. The line's own timestamp is that
call. Each drawable gets a status:

  timed     presentedTime > 0. Screen = presentedTime (the handler runs
            0.2-0.5 ms after it).
  untimed   presentedTime 0, handler called within 100 ms of the present
            and before the next present. Shown; the handler time is when
            the window server composited it (about 3 ms before
            ScreenCaptureKit's displayTime), about 12-15 ms EARLIER than a
            presentedTime would read. A different clock: reported
            separately, never pooled with timed rows.
  notime    presentedTime 0 and the handler came after the next present
            (the drawable was replaced, or it stayed on screen and was only
            released by the next frame). No screen time. This includes the
            first drawable of a burst (key frame + egui's follow-up) whose
            handler runs after the follow-up was presented: the input then
            takes the follow-up's time and counts in
            input_frame_without_time.
  lost      no handler line (trace line lost, or the run ended first).

usage: present_trace.py <trace> [--drive <drive log>] [--skip N] [--json]
Inputs are the driver's "post" lines (--drive, key posted at the HID tap),
else the trace's "inject" marks (workloads.py driver), else "key" marks.
"""

from __future__ import annotations

import argparse
import bisect
import json
import math
import statistics
import sys
from dataclasses import dataclass, field

# An untimed drawable's handler runs within ~35 ms of its present (#674
# probe, p95 32 ms). A handler that only comes with the next frame, up to
# seconds later, says nothing about when the drawable was shown.
UNTIMED_WITHIN = 100 * 1_000_000


@dataclass
class Trace:
    marks: dict[str, list[int]] = field(default_factory=dict)
    presents: list[tuple[int, int]] = field(default_factory=list)  # (t, seq)
    shown: dict[int, tuple[int, int]] = field(default_factory=dict)  # seq -> (call, presentedTime)


def parse(lines) -> Trace:
    """Parse trace lines; garbled lines (two writers interleaved) are skipped."""
    tr = Trace()
    for ln in lines:
        p = ln.split()
        if len(p) < 2 or not p[0].isdigit():
            continue
        try:
            t, tag = int(p[0]), p[1]
            if tag == "hal_present":
                tr.presents.append((t, int(p[2])))
            elif tag == "shown":
                tr.shown[int(p[2])] = (t, int(p[3]))
            else:
                tr.marks.setdefault(tag, []).append(t)
        except (ValueError, IndexError):
            continue
    tr.presents.sort()
    for v in tr.marks.values():
        v.sort()
    return tr


def status(tr: Trace) -> dict[int, tuple[str, int | None]]:
    """seq -> (status, screen time ns or None); see the module doc."""
    out: dict[int, tuple[str, int | None]] = {}
    for i, (t, seq) in enumerate(tr.presents):
        sh = tr.shown.get(seq)
        if sh is None:
            out[seq] = ("lost", None)
            continue
        call, pt = sh
        if pt:
            out[seq] = ("timed", pt)
            continue
        nxt = tr.presents[i + 1][0] if i + 1 < len(tr.presents) else math.inf
        if call < nxt and call - t <= UNTIMED_WITHIN:
            out[seq] = ("untimed", call)
        else:
            out[seq] = ("notime", None)
    return out


def inputs(tr: Trace, drive_lines=None) -> list[int]:
    if drive_lines is not None:
        posts = []
        for ln in drive_lines:
            p = ln.split()
            if len(p) >= 2 and p[0] == "post":
                try:
                    posts.append(int(p[1]))
                except ValueError:
                    continue  # garbled line
        return posts
    return tr.marks.get("inject") or tr.marks.get("key") or []


@dataclass
class Row:
    input: int
    screen_ms: float | None
    clock: str  # timed / untimed / none
    skipped: int  # drawables after the input without a screen time (notime / lost)


def join(tr: Trace, ins: list[int], skip: int = 0) -> list[Row]:
    st = status(tr)
    times = [t for t, _ in tr.presents]
    rows = []
    for n, t in enumerate(ins):
        if n < skip:
            continue
        end = ins[n + 1] if n + 1 < len(ins) else math.inf
        i = bisect.bisect_left(times, t)
        row = Row(t, None, "none", 0)
        while i < len(tr.presents) and tr.presents[i][0] < end:
            kind, when = st[tr.presents[i][1]]
            if when is not None:
                row.screen_ms = (when - t) / 1e6
                row.clock = kind
                break
            row.skipped += 1
            i += 1
        rows.append(row)
    return rows


def pct(v: list[float], p: float) -> float:
    s = sorted(v)
    return s[max(0, math.ceil(p * len(s)) - 1)]


def summary(rows: list[Row]) -> dict:
    """Timed and untimed rows are two clocks: never pooled."""
    out = {
        "inputs": len(rows),
        "timed": sum(r.clock == "timed" for r in rows),
        "untimed": sum(r.clock == "untimed" for r in rows),
        "no_screen": sum(r.clock == "none" for r in rows),
        "input_frame_without_time": sum(r.skipped > 0 for r in rows),
    }
    for clock in ("timed", "untimed"):
        v = [r.screen_ms for r in rows if r.clock == clock]
        if v:
            out[f"{clock}_median_ms"] = round(statistics.median(v), 2)
            out[f"{clock}_p95_ms"] = round(pct(v, 0.95), 2)
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("trace")
    ap.add_argument("--drive")
    ap.add_argument("--skip", type=int, default=0)
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    with open(a.trace, errors="replace") as f:
        tr = parse(f)
    drive = None
    if a.drive:
        with open(a.drive, errors="replace") as f:
            drive = f.readlines()
    rows = join(tr, inputs(tr, drive), a.skip)
    s = summary(rows)
    if a.json:
        print(json.dumps({"summary": s, "rows": [r.__dict__ for r in rows]}))
    else:
        print(" ".join(f"{k}={v}" for k, v in s.items()))
    if s["untimed"]:
        print(f"warning: {s['untimed']} of {s['inputs']} inputs first reached the screen in a drawable "
              "with presentedTime 0 (window idle for about a second or more, #674). Their untimed_* "
              "values are the presented-handler call, about 12-15 ms earlier than presentedTime; "
              "compare them only with each other, or use ScreenCaptureKit.", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
