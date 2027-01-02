#!/usr/bin/env python3
"""Write docs/PERFORMANCE.md and its charts from bench/results/*.json (#179).

Only measured numbers are shown: every figure comes from a results file
written by scripts/bench/compare.py (or a later measuring script), with the
machine, versions and method next to it. No dependencies: the charts are
plain SVG written here, readable in GitHub's light and dark themes.

Usage: scripts/bench/report.py   (from the repository root or anywhere)
       scripts/bench/report.py --check   (exit 1 if the committed page or a
       chart differs from what this script writes; run by test_report.py)
"""
import json
from pathlib import Path
from xml.sax.saxutils import escape

REPO = Path(__file__).resolve().parents[2]
RESULTS = REPO / "bench" / "results"
OUT = REPO / "docs" / "PERFORMANCE.md"
CHARTS = REPO / "docs" / "performance"
# Hand-written reasons why Text³ is not in the top two of a scoreboard row
# (#734), each tied to the result file it was written for:
# {"linux": {"result": "<file in bench/results>", "rows": {"Typing latency":
# {"short": "<one line for the scoreboard>", "note": "<PERFORMANCE.md>"}}}}.
# --check fails when a row ranked third or lower has no note, a note was
# written for an older result, or a platform or row name is unknown.
ROW_NOTES = CHARTS / "row-notes.json"
# Scoreboard ranks (G1 review, #745): rank 1 an ochre disc with an ink
# numeral (BRAND.md tokens, 7.0:1), rank 2 a dark ochre ring.
OCHRE, INK, OCHRE_DARK = "#E5A13B", "#25251F", "#865410"

def write(path, text):
    """UTF-8 with LF line endings on every system, so a run on Windows
    writes the same bytes (Path.write_text has no newline= before 3.10)."""
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


ACCENT = "#788B53"  # BRAND.md accent: Text³'s bars
OTHER = "#A3A3A3"   # neutral gray for the other editors


def bar_chart(title, unit, rows, path, log=False):
    """Horizontal bars; rows = [(label, value, is_text3)]. Lower is better."""
    import math

    width, left, bar_h, gap, top = 640, 170, 22, 10, 40
    height = top + len(rows) * (bar_h + gap) + 10
    vmax = max(v for _, v, _ in rows)
    scale = (lambda v: math.log10(max(v, 1)) / math.log10(max(vmax, 10))) if log \
        else (lambda v: v / vmax)
    span = width - left - 110
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" font-family="-apple-system,Segoe UI,sans-serif" '
        f'font-size="13">',
        "<style>text{fill:#404040}@media (prefers-color-scheme:dark){text{fill:#D4D4D4}}</style>",
        f'<text x="0" y="18" font-weight="600">{escape(title)}</text>',
        f'<text x="{width}" y="18" text-anchor="end" font-size="11">'
        f'{"log scale, " if log else ""}lower is better</text>',
    ]
    for i, (label, v, ours) in enumerate(rows):
        y = top + i * (bar_h + gap)
        w = max(2, span * scale(v))
        weight = ' font-weight="600"' if ours else ""
        out.append(f'<text x="{left - 8}" y="{y + 16}" text-anchor="end"'
                   f'{weight}>{escape(label)}</text>')
        out.append(f'<rect x="{left}" y="{y}" width="{w:.1f}" height="{bar_h}" rx="3" '
                   f'fill="{ACCENT if ours else OTHER}"/>')
        out.append(f'<text x="{left + w + 6:.1f}" y="{y + 16}">{v:,.0f} {unit}</text>')
    out.append("</svg>")
    write(path, "\n".join(out) + "\n")


def other_systems(loads):
    """One row per system: the latest full workloads run of each."""
    latest = {}
    for w in loads:
        latest[w["machine"].get("os", "?").split("-")[0]] = w
    if len(latest) < 2:
        return []

    def med(w, name, key):
        v = w["workloads"].get(name, {}).get("summary", {}).get(key)
        if not isinstance(v, dict):
            return "–"
        return f"{v['median']:,.0f}" if v["median"] >= 10 else f"{v['median']:.1f}"

    out = [
        "### Per system",
        "",
        "The same full set on each system, medians in ms (memory in MiB).",
        "",
        "| System | Open 100 MB | Log 1 GiB indexed / filtered | Find 100 MB | Typing app p95 | Peak memory, open 100 MB |",
        "|---|---|---|---|---|---|",
    ]
    for name, w in sorted(latest.items()):
        m = w["machine"]
        desc = m.get("note") or (
            f"{m['cpu']}, {int(m.get('ram_bytes', 0)) // 2**30} GB, {m.get('os', name).split('-arm64')[0]}"
            if m.get("cpu") else m.get("os", name)
        )
        out.append(
            f"| {desc} (commit `{m.get('commit', '?')}`) | {med(w, 'open-100mb', 'shown_ms')} "
            f"| {med(w, 'log-1gb', 'indexed_ms')} / {med(w, 'log-1gb', 'filter_ms')} "
            f"| {med(w, 'find-100mb', 'find_ms')} | {med(w, 'type-50mb', 'ui_ms_p95')} "
            f"| {med(w, 'open-100mb', 'peak_rss_mib')} |"
        )
    for name, w in sorted(latest.items()):
        if w["machine"].get("note") and w.get("note"):
            out += ["", f"{name}: {w['note']}"]
    out += ["", "Results: `bench/results/*-workloads-*.json`. The virtual machines are set up as in docs/TESTING.md (\"Virtual machines\").", ""]
    return out


def large_files(w):
    """The "Large files" section from a workloads.py results file."""
    m = w["machine"]
    loads = w["workloads"]

    def med(name, key):
        v = loads.get(name, {}).get("summary", {}).get(key)
        return v["median"] if isinstance(v, dict) else None

    def ms(name, key):
        v = med(name, key)
        return "–" if v is None else (f"{v:,.0f} ms" if v >= 10 else f"{v:.1f} ms")

    def mib(name):
        v = med(name, "peak_rss_mib")
        return "–" if v is None else f"{v:,.0f} MiB"

    def count(name, key):
        v = med(name, key)
        return "–" if v is None else f"{v:,.0f}"

    def query(name):
        return loads.get(name, {}).get("env", {}).get("QUERY", "")

    def cpu(name):
        """The UI thread's CPU time beside *app* (#524), when measured."""
        if med(name, "ui_cpu_ms_p50") is None:
            return ""
        return (f" (CPU {ms(name, 'ui_cpu_ms_p50')} / p95 "
                f"{ms(name, 'ui_cpu_ms_p95')})")

    ram = int(m.get("ram_bytes", 0)) // 2**30
    out = [
        f"## Large files ({w['date']})",
        "",
        f"{m.get('cpu', m['machine'])}, {ram} GB, {m['os']}. Commit "
        f"`{m.get('commit', '?')}`. Method: `{w['method']}` (#206): the release build "
        "runs each workload itself, through the window's own code (File › Open, "
        "File › Open Log, the find bar, the log viewer's filter field, text and "
        "key events delivered to the editor as keyboard input), after its first "
        "frame is on screen, then writes the times and exits "
        "(`TEXT3_BENCH`, crates/text3-app/src/benchprobe.rs). "
        f"{w['runs']} runs per workload, a fresh scratch profile each run, medians "
        "shown. Files are generated ASCII log lines (fixed generator, about 79 bytes "
        "per line). *Shown* is from the open command to the start of the frame after "
        "the first one showing the file, i.e. until that frame is on screen. Peak "
        "memory is the largest resident size of the whole process (start-up "
        "included), from the operating system.",
        "",
        "| Workload | Result | Peak memory |",
        "|---|---|---|",
        f"| Open 10 MB (editor tab) | shown {ms('open-10mb', 'shown_ms')} | {mib('open-10mb')} |",
        f"| Open 100 MB (editor tab) | shown {ms('open-100mb', 'shown_ms')} | {mib('open-100mb')} |",
        f"| Open 300 MB (from 256 MB: log viewer) | shown {ms('open-300mb', 'shown_ms')}, "
        f"indexed {ms('open-300mb', 'indexed_ms')} | {mib('open-300mb')} |",
        f"| Log viewer, 1 GiB ({count('log-1gb', 'lines')} lines) | indexed "
        f"{ms('log-1gb', 'indexed_ms')}; filter `{query('log-1gb')}` "
        f"{ms('log-1gb', 'filter_ms')} ({count('log-1gb', 'filter_matches')} lines); regex "
        f"{ms('log-1gb', 'regex_ms')} ({count('log-1gb', 'regex_matches')} lines) "
        f"| {mib('log-1gb')} |",
        f"| Find in 100 MB: count every `{query('find-100mb')}` | "
        f"{ms('find-100mb', 'find_ms')} ({count('find-100mb', 'find_matches')} matches); "
        f"regex {ms('find-100mb', 'find_regex_ms')} | {mib('find-100mb')} |",
        f"| Typing into the middle of 50 MB, one character per frame | app "
        f"{ms('type-50mb', 'ui_ms_p50')} / p95 {ms('type-50mb', 'ui_ms_p95')}"
        f"{cpu('type-50mb')}; on screen "
        f"{ms('type-50mb', 'frame_ms_p50')} / p95 {ms('type-50mb', 'frame_ms_p95')} "
        f"| {mib('type-50mb')} |",
        f"| Scrolling 50 MB, one screen (40 lines) per frame | app "
        f"{ms('scroll-50mb', 'ui_ms_p50')} / p95 {ms('scroll-50mb', 'ui_ms_p95')}"
        f"{cpu('scroll-50mb')}; on screen "
        f"{ms('scroll-50mb', 'frame_ms_p50')} / p95 {ms('scroll-50mb', 'frame_ms_p95')} "
        f"| {mib('scroll-50mb')} |",
        "",
        "Typing and scrolling: *app* is the time from the frame's input to the end "
        "of Text³'s own work for that frame (before painting); *on screen* is from "
        "one frame's input to the next frame's, which includes painting and waiting "
        "for the display (60 Hz here, so 16.7 ms is the floor). Per-frame median and "
        "p95 within a run, then the median over runs. Scrolling moves the caret down "
        "40 lines per frame with the Down key (the editor has no Page Down yet).",
        "",
    ]
    if cpu("type-50mb") or cpu("scroll-50mb"):
        out += [
            "*CPU* is the time the UI thread ran on a CPU in the same span as "
            "*app* (`ui_cpu_ms`, report only, #524); an *app* time well above "
            "it was spent waiting or preempted, not working.",
            "",
        ]
    confirmed = [f"{name} {len(x['runs'])}" for name, x in loads.items()
                 if x.get("confirmed")]
    if confirmed:
        out += [f"Runs per workload where a median near a limit was confirmed with "
                f"more runs (#397): {', '.join(confirmed)}; medians over all of them.", ""]
    if w.get("note"):
        out += [w["note"], ""]
    out += [x for n in w.get("notes", []) for x in (n, "")]
    out += [
        "CI runs a smaller set (`--quick`: 200 MB log, 50 MB find, 100 typed "
        "characters and scroll steps, 3 runs) on Linux under Xvfb, Windows and "
        "macOS after one uncounted warm-up launch, and fails when a median exceeds "
        "`bench/budgets.json`; a time median above 85 % of its limit is first "
        "confirmed with 4 more runs, and the median of all 7 decides (#397, "
        "docs/TESTING.md). Hosted "
        "runners paint in software, so their *on screen* times are not comparable "
        "with these. On the Windows runner (Direct3D's software adapter, about "
        "200 ms per frame) the end of a find or filter is noticed a frame later, "
        "so it has its own looser limits (`workloads_by_os`). The find workload "
        "opens the find bar and lets it draw five frames before the first search "
        "(`find_bar_ms`, with its own limit since #393), so `find_ms` and "
        "`find_regex_ms` both time a search from an open bar; `find_frame_max_ms` "
        "is the longest frame during a search, which shows a stalled frame apart "
        "from a slow search (#371).",
        "",
    ]
    return out


EDITOR_TITLES = {"linux": "Linux", "windows": "Windows", "macos": "macOS"}


def is_variant(app):
    """Another build or renderer of Text³ measured beside it ("Text³ (wgpu)",
    "Text³ candidate"): shown in the tables, not ranked against Text³."""
    return app.startswith("Text³ ")


def gpu_name(e):
    """The GPU a Windows result was measured on: its `gpu` field, or the
    last item of the note `run-windows.ps1` writes ("Owner's Windows PC:
    <CPU>, <GPU>"); None when the result does not name one."""
    if e.get("gpu"):
        return e["gpu"]
    note = e.get("note") or ""
    if e.get("platform") == "windows" and note.startswith("Owner's Windows PC:") \
            and ", " in note:
        return note.rsplit(", ", 1)[1]
    return None


def row_notes():
    try:
        return json.loads(ROW_NOTES.read_text(encoding="utf-8"))
    except FileNotFoundError:
        return {}


def ordinal(n):
    return f"{n}{'th' if 10 <= n % 100 <= 20 else {1: 'st', 2: 'nd', 3: 'rd'}.get(n % 10, 'th')}"


def note_for(plat, label, result_file):
    """(short, note, date written for when that is not `result_file`) or None."""
    entry = row_notes().get(plat) or {}
    row = (entry.get("rows") or {}).get(label)
    if not row:
        return None
    written = entry.get("result")
    return row.get("short"), row.get("note"), \
        (None if written == result_file else (written or "?")[:10])


def behind_rows(e):
    """[(row label, rank, n, Text³'s value, unit, (best app, value), note)]
    for the scoreboard rows where Text³ ranks third or lower; note is
    (short, text, stale date) or None."""
    plat = e["platform"]
    title = EDITOR_TITLES[plat]
    cells = score_cells({plat: e}, None).get(title, (None, None, {}))[2]
    out = []
    for label, *_rest in SCORE_ROWS:
        c = cells.get(label)
        if c and c[0] >= 3:
            rank, n, v, unit, best = c
            out.append((label, rank, n, v, unit, best, note_for(plat, label, e.get("_file"))))
    return out


def note_problems(editors):
    """Why docs/performance/row-notes.json does not fit the latest results:
    unknown platform or row names, missing fields, notes written for an
    older result, rows ranked third or lower without a note, notes for rows
    now first or second."""
    notes, labels, bad = row_notes(), [r[0] for r in SCORE_ROWS], []
    for plat, entry in notes.items():
        if plat not in EDITOR_TITLES:
            bad.append(f"unknown platform {plat!r}")
            continue
        if not isinstance(entry, dict) or "result" not in entry or "rows" not in entry:
            bad.append(f"{plat}: needs \"result\" and \"rows\"")
            continue
        for label, row in entry["rows"].items():
            if label not in labels:
                bad.append(f"{plat}: unknown row {label!r}")
            elif not (isinstance(row, dict) and row.get("short") and row.get("note")):
                bad.append(f"{plat}, {label}: needs \"short\" and \"note\"")
        e = editors.get(plat)
        if e and entry["result"] != e["_file"]:
            bad.append(f"{plat}: notes written for {entry['result']}, latest result is "
                       f"{e['_file']}")
    for plat, e in editors.items():
        behind = {r[0] for r in behind_rows(e)}
        for label in sorted(behind, key=labels.index):
            if not note_for(plat, label, e["_file"]):
                bad.append(f"{plat}, {label}: ranked third or lower without a reason")
        rows = ((notes.get(plat) or {}).get("rows") or {})
        for label in rows:
            if label in labels and label not in behind:
                bad.append(f"{plat}, {label}: now first or second; remove its note")
    return bad


KEY_WORKLOADS = ("type", "type-10mb", "pagedown-10mb", "type-long-line-end", "scroll-long-line-end")


def key_methods(e):
    """The screen comparisons a result's key runs used; more than one is a
    mixed table (#750). compose.py uses the same test."""
    return {run_method(r) for wl in KEY_WORKLOADS
            for app in e["workloads"].get(wl, {}).values() for r in app.get("raw", [])
            if measured_keys(r)}


def run_method(r):
    """One key run's screen comparison: (content area?, title-bar rows left
    out, limit rule, how far a byte may move without counting (#835))."""
    return ("masked" in r, r.get("top"), r.get("limit_rule"), r.get("rounding"))


def measured_keys(r):
    """A key run that compared frames: failed runs kept in `raw` (focus
    lost, a helper error) carry no method and do not count."""
    return "latency_ms" in r and ("masked" in r or "error" not in r)


NOISE_RATIO = 4  # runs of one editor whose limits differ by more than this disagree


def key_limit(r):
    """The limit a key run used: recorded, else computed from its noise."""
    if r.get("limit") is not None:
        return r["limit"]
    n = r.get("noise")
    return None if n is None else n + max(48, n // 2)


def key_row_warnings(e):
    """Key rows whose numbers rest on shaky ground (#750): runs of one editor
    whose idle noise (so the limit) disagree by more than NOISE_RATIO, and
    rows whose median leaves out keys that were missed or never settled
    (survivorship). Warnings, not failures: old results do not record all."""
    out = []
    for wl in KEY_WORKLOADS:
        for app, a in e["workloads"].get(wl, {}).items():
            runs = [r for r in a.get("raw", []) if measured_keys(r)]
            limits = [(r.get("noise"), key_limit(r)) for r in runs if key_limit(r) is not None]
            if limits and max(l for _, l in limits) > NOISE_RATIO * min(l for _, l in limits):
                out.append(f"{wl}, {app}: idle noise per run {[n for n, _ in limits]} gives limits "
                           f"{[l for _, l in limits]}; the runs are not comparable")
            missed = sum(r.get("missed", 0) for r in runs)
            timeouts = sum(r.get("timeouts", 0) for r in runs)
            if missed or timeouts:
                out.append(f"{wl}, {app}: the median leaves out {missed} missed keys "
                           f"({timeouts} never settled)")
    return out


def key_warnings():
    """key_row_warnings over every committed editors result."""
    out = []
    for f in sorted(RESULTS.glob("*.json")):
        e = json.loads(f.read_text(encoding="utf-8"))
        if e.get("kind") == "editors":
            out += [f"{f.name}: {w}" for w in key_row_warnings(e)]
    return out


def method_problems():
    """Results whose key workloads mix screen comparisons (#750)."""
    bad = []
    for f in sorted(RESULTS.glob("*.json")):
        e = json.loads(f.read_text(encoding="utf-8"))
        if e.get("kind") == "editors" and len(key_methods(e)) > 1:
            bad.append(f"{f.name}: key runs mix screen comparisons {sorted(key_methods(e), key=str)}")
    return bad


def key_method(e):
    """Which screen comparison the result's key latencies used (#750)."""
    runs = [r for wl in KEY_WORKLOADS
            for app in e["workloads"].get(wl, {}).values() for r in app.get("raw", [])]
    text = key_method_text(runs)
    rounding = next((r["rounding"] for r in runs if r.get("rounding")), None)
    if text and rounding:
        text += (f" On macOS a byte that moves by {rounding} or less does not count: the "
                 "window server composites an idle window again with such moves (#835).")
    return text


def key_method_text(runs):
    """key_method's note without the macOS rounding clause."""
    if any(r.get("limit_rule") == "idle-content" for r in runs):
        return ("Key latency compares the content area only (docs/BENCHMARKS.md, #750): "
                "the window without its title bar and without the bytes that changed "
                "while it was idle; a key counts at the first frame that changed more "
                "than the largest idle change of the content area allows.")
    if any("masked" in r for r in runs):
        return ("Key latency compares the content area only (docs/BENCHMARKS.md, #750): "
                "the window without its title bar and without the bytes that changed "
                "while it was idle.")
    if runs:
        return ("Key latency compares the whole grab against the largest idle change "
                "in 0.7 s, the method before #750 (docs/BENCHMARKS.md).")
    return ""


def measured_build(e):
    """Text³'s commit, or its version when the commit was not recorded."""
    if e.get("commit"):
        return f"Text³ commit `{e['commit']}`"
    return f"Text³ {e['version']} (commit not recorded)" if e.get("version") else "Text³ commit `?`"


# Extra comparisons are emitted only when present; historical publications stay unchanged.
EXTENDED_ROWS = (
    ("open-long-line", "Open 5 MiB single-line JSON: CPU ready", "ready_ms", "ms"),
    ("type-long-line-end", "Type at end of 5 MiB single-line JSON", "latency_ms", "ms"),
    ("scroll-long-line-end", "Page Up from end of 5 MiB single-line JSON", "latency_ms", "ms"),
    ("find-100mb", "Find 100 MB: first match", "find_first_match_ms", "ms"),
    ("find-100mb", "Find 100 MB: count complete", "find_count_ms", "ms"),
    ("find-100mb", "Find 100 MB: CPU quiet proxy (includes quiet observation)", "find_quiet_ms", "ms"),
    ("idle-60s", "Idle after open: CPU seconds", "idle_cpu_s", "s"),
    ("idle-60s", "Idle after open: actual elapsed", "idle_elapsed_s", "s"),
    ("idle-60s", "Idle after open: interrupt wakeups", "idle_interrupt_wakeups", "wakeups"),
)


def extended_editors_section(e, pending=False):
    """The long-line, find and idle rows. With pending (the published report),
    a result that has none of these workloads still lists every row as "not
    measured yet" (#783): the gap is visible, never silently dropped."""
    workloads = e["workloads"]
    if not pending and not any(wl in workloads for wl, *_ in EXTENDED_ROWS):
        return []
    md = ["", "### Long lines, find and idle", "",
          "5 MiB minified JSON; default editor wrapping. Page Up begins at the end "
          "(an unwrapped line may produce no visible scroll). Find types `timeout` "
          "in the find bar: CPU quiet does not prove a match or a completed count. "
          "Idle observes 60 s after opening the 10 MiB log and settling; endpoint "
          "CPU counters exclude children that start and exit between samples. "
          "Unavailable metrics are not zero and receive no rank.", "",
          "| Workload | Editor | Median / p95 |", "|---|---|---|"]
    for wl, label, key, unit in EXTENDED_ROWS:
        if wl not in workloads and not pending:
            continue
        for editor in e["editors"]:
            app = editor["app"]
            if wl not in workloads:
                md.append(f"| {label} | {app} | not measured yet |")
                continue
            summary = workloads[wl].get(app, {}).get("summary", {})
            value = summary.get(key + "_median")
            reason = summary.get("unavailable", {}).get(key)
            if value is not None:
                value = f"{value:.3f} {unit}"
                p95 = summary.get(key + "_p95")
                if p95 is not None:
                    value += f" / {p95:.3f} {unit}"
                if reason:
                    value += f"; some runs unavailable: {reason}"
            elif reason:
                value = "unavailable: " + reason
            elif summary.get("errors"):
                value = "failed: " + "; ".join(summary["errors"])
            else:
                value = "unavailable: " + (reason or "not measured")
            if summary.get("failed"):
                value += f" ({summary['failed']} of {summary['runs']} failed)"
            if summary.get("missed"):
                value += f" ({summary['missed']} keys not seen)"
            if summary.get("timeouts"):
                value += f" ({summary['timeouts']} keys never settled)"
            md.append(f"| {label} | {app} | {value} |")
    return md + [""]


def editors_section(e, charts_dir):
    """A "Compared with other editors" section from an editors.py result."""
    plat = e["platform"]
    wl = e["workloads"]
    apps = [x["app"] for x in e["editors"]]

    def s(name, app):
        return wl.get(name, {}).get(app, {}).get("summary", {})

    def num(v, unit):
        if v is None:
            return "–"
        return f"{v / 1000:.1f} s" if unit == "ms" and v >= 10000 else \
            f"{v:,.0f} {unit}" if v >= 10 else f"{v:.1f} {unit}"

    def cell(name, app, key, unit="ms", p95=False):
        x = s(name, app)
        if not x:
            return "–"
        if "errors" in x and f"{key}_median" not in x:
            return "failed"
        v = num(x.get(f"{key}_median"), unit)
        if p95 and x.get(f"{key}_p95") is not None:
            v += f" / {num(x[f'{key}_p95'], unit)}"
        if x.get("failed"):
            v += f" ({x['failed']} of {x['runs']} failed)"
        if x.get("missed"):
            v += f" ({x['missed']} of {x['missed'] + x.get('keys', 0)} keys not seen)"
        if x.get("timeouts"):
            v += f" ({x['timeouts']} keys never settled)"
        return v

    mem = "ws_mib" if plat == "windows" else "rss_mib"
    mem_name = "working set" if plat == "windows" else "resident memory"
    order = sorted(apps, key=lambda a: s("open-100mb", a).get("ready_ms_median") or 1e12)
    md = [
        f"## Compared with other editors: {EDITOR_TITLES[plat]} ({e['date']})",
        "",
        f"{e.get('note') or e['os']}. {measured_build(e)}. "
        f"Method: `scripts/bench/editors.py`: every editor, Text³ included, is "
        "started and driven from outside in the same way, with a fresh scratch "
        "profile per launch, one warm-up, and the order of the editors alternating "
        "between rounds. *Ready* is from starting the editor with the file until it "
        "has finished loading and drawing it (its processes stop using the CPU). "
        "*Typing* and *Page Down* are from the synthetic key press until the "
        "editor's window changes on screen (read back from the screen, as "
        "Typometer does), at the start of the file in a 1000 × 700 window; "
        "median / p95 over every key. Files: a 2000-line text file and generated "
        f"ASCII log files. Memory: {mem_name} one second after the editor has "
        "finished loading the file. Text³ alone is also started with "
        "`TEXT3_MEASURE_STARTUP`, which writes its own start-up marks to a file and "
        "asks for one more frame after the first to learn when that was shown; every "
        "time here is measured from outside, as for the other editors. A key that "
        "never changed the window within 2 s is counted as not seen and left out "
        f"of the latency. {key_method(e)}",
        "",
    ]
    charts = [
        ("open-100mb", "ready_ms", "Open a 100 MB file: ready (median)", "ms", True),
        ("type", "latency_ms", "Typing: key to screen (median)", "ms", False),
        ("open-100mb", mem, f"Open a 100 MB file: {mem_name} (median)", "MiB", False),
    ]
    for name, key, title, unit, log in charts:
        rows = [(a, s(name, a).get(f"{key}_median"), a == "Text³") for a in apps]
        rows = sorted([r for r in rows if r[1]], key=lambda r: r[1])
        if rows:
            fname = f"editors-{plat}-{name}-{key}.svg"
            bar_chart(title, unit, rows, charts_dir / fname, log=log)
            md += [f"![{title}](performance/{fname})", ""]
    md += [
        "| Editor | Start: window | Open 10 MB: ready | Open 100 MB: ready | "
        "Memory, 100 MB | Typing | Typing, 10 MB | Page Down, 10 MB |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for a in order:
        name = f"**{a}**" if a == "Text³" else a
        md.append(
            f"| {name} | {cell('start', a, 'window_ms')} | {cell('open-10mb', a, 'ready_ms')} "
            f"| {cell('open-100mb', a, 'ready_ms')} | {cell('open-100mb', a, mem, 'MiB')} "
            f"| {cell('type', a, 'latency_ms', p95=True)} "
            f"| {cell('type-10mb', a, 'latency_ms', p95=True)} "
            f"| {cell('pagedown-10mb', a, 'latency_ms', p95=True)} |"
        )
    md += extended_editors_section(e, pending=True)
    md += ["", "| Editor | Version | Size on disk |", "|---|---|---|"]
    for x in e["editors"]:
        md.append(f"| {x['app']} | {x['version']} | {x['size_mib']:,.1f} MiB ({x['size_note']}) |")
    if e.get("skipped"):
        md += ["", "Not installed here: " + ", ".join(e["skipped"]) + "."]
    if e.get("reading"):
        md += ["", e["reading"]]
    behind = behind_rows(e)
    if behind:
        md += ["", "Rows where Text³ is third or lower (goal: first or second, #734):", ""]
        for label, rank, n, v, unit, (oname, ov), note in behind:
            # One decimal below 100: latencies a millisecond apart.
            f1 = lambda x: f"{x:.1f} {unit}" if x < 100 else fmt(x, unit)
            if note:
                why = note[1] + (f" (written for the {note[2]} result.)" if note[2] else "")
            else:
                why = "Reason not recorded yet."
            md.append(f"- {label}: {ordinal(rank)} of {n}, {f1(v)} against "
                      f"{oname}'s {f1(ov)}. {why}")
    if e.get("load"):
        loads = [f"{wl} {x['before'][0]:.1f} → {x['after'][0]:.1f}"
                 for wl, x in e["load"].items() if x.get("before") and x.get("after")]
        if loads:
            md += ["", "Machine load (1-minute average) before → after each workload: "
                   + ", ".join(loads) + "."]
        hosts = [f"{wl} {x['host']['median']:.1f} / {x['host']['max']:.1f}"
                 for wl, x in e["load"].items() if x.get("host")]
        if hosts:
            md += ["", "Load of the host running the VM (1-minute average, sampled every "
                   "30 s) during each workload, median / highest: " + ", ".join(hosts) + "."]
    md += ["", f"Raw data: `bench/results/{e['_file']}`.", ""]
    return md


def line_chart(title, unit, series, path):
    """One line per system over commits; series = {system: [(i, value)]}."""
    width, height, left, right, top, bottom = 640, 240, 56, 150, 34, 30
    points = [v for s in series.values() for _, v in s]
    if not points:
        return False
    n = max(i for s in series.values() for i, _ in s) + 1
    vmax = max(points) * 1.1 or 1
    colours = ["#788B53", "#4C78A8", "#B279A2", "#A3A3A3"]
    x = lambda i: left + (width - left - right) * (i / max(n - 1, 1))
    y = lambda v: top + (height - top - bottom) * (1 - v / vmax)
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" font-family="system-ui, sans-serif" font-size="12">',
        f'<text x="{left}" y="20" font-weight="600" fill="#888">{escape(title)} ({unit})</text>',
        f'<line x1="{left}" y1="{height - bottom}" x2="{width - right}" y2="{height - bottom}" stroke="#888"/>',
        f'<text x="{left - 6}" y="{y(vmax / 1.1) + 4:.1f}" text-anchor="end" fill="#888">{vmax / 1.1:.0f}</text>',
        f'<text x="{left - 6}" y="{height - bottom + 4}" text-anchor="end" fill="#888">0</text>',
        f'<text x="{left}" y="{height - 8}" fill="#888">older</text>',
        f'<text x="{width - right}" y="{height - 8}" text-anchor="end" fill="#888">newer</text>',
    ]
    for k, (name, pts) in enumerate(sorted(series.items())):
        c = colours[k % len(colours)]
        d = " ".join(f"{x(i):.1f},{y(v):.1f}" for i, v in pts)
        parts.append(f'<polyline points="{d}" fill="none" stroke="{c}" stroke-width="2"/>')
        for i, v in pts:
            parts.append(f'<circle cx="{x(i):.1f}" cy="{y(v):.1f}" r="2.5" fill="{c}"/>')
        ly = top + 16 * k
        parts.append(f'<rect x="{width - right + 12}" y="{ly}" width="10" height="10" fill="{c}"/>')
        parts.append(f'<text x="{width - right + 28}" y="{ly + 9}" fill="#888">{escape(name)}</text>')
    parts.append("</svg>")
    write(path, "\n".join(parts) + "\n")
    return True


def history_section(charts_dir):
    """Charts of the CI workloads per main commit (scripts/bench/history.py)."""
    path = RESULTS / "history.json"
    if not path.exists():
        return []
    import importlib.util

    spec = importlib.util.spec_from_file_location("history", Path(__file__).with_name("history.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    history = json.loads(path.read_text(encoding="utf-8"))
    commits = list(history.items())
    md = [
        "### CI runners, per commit on main",
        "",
        f"The quick workloads of every CI run on main ({len(commits)} commits, "
        f"{commits[0][1]['date'][:10]} to {commits[-1][1]['date'][:10]}), medians of "
        "3 runs per system, collected by `scripts/bench/history.py`. Hosted "
        "runners are shared machines that paint in software, so single points "
        "are noisy and the systems are not comparable with each other; a lasting "
        "step up is a regression.",
        "",
    ]
    for key, _, _, label, unit in mod.METRICS:
        series = {}
        for i, (_, e) in enumerate(commits):
            for system, values in e["systems"].items():
                if key in values:
                    series.setdefault(system, []).append((i, values[key]))
        name = f"history-{key}.svg"
        if line_chart(label, unit, series, charts_dir / name):
            md += [f"![{label} over time](performance/{name})", ""]
    return md


# Scoreboard (performance page, website): Text³'s rank in every test on every
# platform, from the latest results. (label, workload, metric or None for
# memory, unit)
SCORE_ROWS = [
    ("Start-up", "start", "window_ms", "ms"),
    ("Memory, small file", "start", None, "MiB"),
    ("Open a 10 MB file", "open-10mb", "ready_ms", "ms"),
    ("Open a 100 MB file", "open-100mb", "ready_ms", "ms"),
    ("Memory, 100 MB file", "open-100mb", None, "MiB"),
    ("Typing latency", "type", "latency_ms", "ms"),
    ("Typing, 10 MB file", "type-10mb", "latency_ms", "ms"),
    ("Page Down, 10 MB file", "pagedown-10mb", "latency_ms", "ms"),
]


def score_cells(editors, mac):
    """{platform: (header, sub, {row label: (rank, n, value, unit, best other)})}."""
    cols = {}
    if mac and "macos" not in editors:
        apps = mac["apps"]
        cells = {}
        for label, wl, key, unit in SCORE_ROWS[:2]:
            vals = {a: (apps[a]["window_ms"] if key else apps[a]["idle_rss_mib"])["median"]
                    for a in apps}
            cells[label] = rank_of(vals, unit)
        cols["macOS"] = ("macOS", f"{len(apps)} editors · {mac['machine']['cpu']}", cells)
    for plat, title in (("linux", "Linux"), ("windows", "Windows"), ("macos", "macOS")):
        e = editors.get(plat)
        if not e:
            continue
        mem = "ws_mib" if plat == "windows" else "rss_mib"
        cells = {}
        for label, wl, key, unit in SCORE_ROWS:
            data = e["workloads"].get(wl, {})
            vals = {a: d.get("summary", {}).get(f"{key or mem}_median") for a, d in data.items()}
            vals = {a: v for a, v in vals.items() if v is not None and not is_variant(a)}
            if "Text³" in vals and len(vals) > 1:
                cells[label] = rank_of(vals, unit)
        note = e.get("note") or ""
        gpu = (gpu_name(e) or ("VM, no GPU" if "virtual machine" in note else
               note.split(",")[0] if plat == "macos" else "no GPU"))
        n = sum(not is_variant(x["app"]) for x in e["editors"])
        cols[title] = (title, f"{n} editors · {gpu}", cells)
    return cols


def rank_of(vals, unit):
    # A tie goes to the other editor: it is listed after Text³, which is no
    # reason to rank it lower.
    order = sorted(vals, key=lambda a: (vals[a], a == "Text³"))
    rank = order.index("Text³") + 1
    other = order[1] if rank == 1 else order[0]
    return rank, len(order), vals["Text³"], unit, (other, vals[other])


def fmt(v, unit):
    if unit == "ms" and v >= 1000:
        return f"{v / 1000:.1f} s"
    return f"{v:,.0f} {unit}" if v >= 10 else f"{v:.1f} {unit}"


def score_reasons(cols, names, editors):
    """Numbered reasons for the cells ranked third or lower, row by row:
    ({(system, row label): number}, [(system, row label, reason)])."""
    plats = {v: k for k, v in EDITOR_TITLES.items()}
    marks, reasons = {}, []
    for label, *_r in SCORE_ROWS:
        for n in names:
            cell = cols[n][2].get(label)
            e = editors.get(plats[n])
            note = cell and cell[0] >= 3 and e and note_for(plats[n], label, e.get("_file"))
            if note:
                reasons.append((n, label, note[0] + (f" (written for {note[2]})"
                                                     if note[2] else "")))
                marks[(n, label)] = len(reasons)
    return marks, reasons


# README bar charts (#1099): the same four rows for every system, chosen for
# what they cover, not for how Text³ does in them; every measured editor is
# drawn. All eight rows stay in the scoreboard on the performance page.
README_ROWS = ("Start-up", "Open a 100 MB file", "Memory, small file", "Typing latency")


def readme_values(e, plat):
    """[(row label, unit, [(editor, median)], fastest first)] of README_ROWS."""
    mem = "ws_mib" if plat == "windows" else "rss_mib"
    out = []
    for label, wl, key, unit in SCORE_ROWS:
        if label not in README_ROWS:
            continue
        data = e["workloads"].get(wl, {})
        vals = {a: d.get("summary", {}).get(f"{key or mem}_median") for a, d in data.items()}
        vals = [(a, v) for a, v in vals.items() if v is not None and not is_variant(a)]
        if len(vals) > 1 and any(a == "Text³" for a, _v in vals):
            out.append((label, unit, sorted(vals, key=lambda x: x[1])))
    return sorted(out, key=lambda r: README_ROWS.index(r[0]))


def readme_fmt(v, unit):
    """As fmt, but with a decimal under 100 ms, where editors are close."""
    return f"{v:.1f} ms" if unit == "ms" and v < 100 else fmt(v, unit)


def readme_missing(e, vals):
    """Measured editors without a result in this row: named, not left out."""
    have = {a for a, _v in vals}
    return [x["app"] for x in e["editors"] if x["app"] not in have and not is_variant(x["app"])]


def readme_machine(e, plat):
    """The machine measured on, from the run's note."""
    note = e.get("note") or ""
    if "virtual machine" in note:
        return "virtual machine without a GPU"
    return note.split(": ", 1)[-1].split(",")[0].split(" with ")[0] or gpu_name(e) or plat


def readme_failed(e, label, app):
    """(failed, runs) of an editor in a row, (0, 0) when every run worked."""
    wl = next(r[1] for r in SCORE_ROWS if r[0] == label)
    s = e["workloads"].get(wl, {}).get(app, {}).get("summary", {})
    return (s["failed"], s["runs"]) if s.get("failed") else (0, 0)


def readme_chart(e, plat, path, columns=2):
    """One system's card: a group of bars per row, from zero, linear. The
    card has its own background, as GitHub's theme can differ from the
    system's, which is the one a picture sees. columns=1 is for phones."""
    groups = readme_values(e, plat)
    width, pad, gutter, line, name_w, value_w = 880 if columns == 2 else 440, 28, 44, 25, 142, 74
    col = (width - 2 * pad - gutter * (columns - 1)) / columns
    notes = [f"* {app}, {label[0].lower() + label[1:]}: {f} of {n} runs failed; median of the rest"
             for label, _u, vals in groups for app, _v in vals
             for f, n in [readme_failed(e, label, app)] if f]
    bars = max((len(v) + len(readme_missing(e, v)) for _l, _u, v in groups), default=0)
    group_h, top = 34 + bars * line + 18, 84
    height = top + -(-len(groups) // columns) * group_h + 6 + 22 * len(notes)
    t3 = next((x for x in e["editors"] if x["app"] == "Text³"), {})
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" role="img" '
        'font-family="-apple-system,Segoe UI,sans-serif" font-size="14">',
        f"<title>{escape(readme_alt(e, plat))}</title>",
        "<style>.c{fill:#FFFFFF;stroke:#D4D4D4}.h{fill:#F4F4F4}.l{stroke:#D4D4D4}"
        ".k{fill:#EDEDED}.o{fill:#A3A3A3}text{fill:#333333}.m{fill:#666666}"
        "@media (prefers-color-scheme:dark){.c{fill:#1A1A1A;stroke:#404040}.h{fill:#262626}"
        ".l{stroke:#404040}.k{fill:#2B2B2B}.o{fill:#757575}text{fill:#E6E6E6}"
        f".m{{fill:#A8A8A8}}}}.t{{fill:{OCHRE}}}</style>",
        f'<rect class="c" x=".5" y=".5" width="{width - 1}" height="{height - 1}" rx="10"/>',
        f'<path class="h" d="M1 62V10.5A9.5 9.5 0 0 1 10.5 1H{width - 10.5}'
        f'A9.5 9.5 0 0 1 {width - 1} 10.5V62Z"/>',
        f'<line class="l" x1="1" y1="62" x2="{width - 1}" y2="62"/>',
        f'<text x="{pad}" y="28" font-size="18" font-weight="700">{EDITOR_TITLES[plat]}</text>',
        f'<text x="{pad}" y="49" class="m" font-size="13">{escape(readme_machine(e, plat))} · '
        f'Text³ {escape(t3.get("version") or "")} · {e["date"]}</text>',
        f'<text x="{width - pad}" y="28" text-anchor="end" class="m" font-size="13">'
        "Shorter is better</text>",
    ]
    for i, (label, unit, vals) in enumerate(groups):
        x, y = pad + i % columns * (col + gutter), top + i // columns * group_h
        track, vmax = col - name_w - value_w, max(v for _a, v in vals)
        out.append(f'<text x="{x:g}" y="{y + 16}" font-size="15" font-weight="600">'
                   f"{escape(label)}</text>")
        for j, (app, v) in enumerate(vals):
            by, ours = y + 30 + j * line, app == "Text³"
            bold = ' font-weight="700"' if ours else ""
            name = {"Visual Studio Code": "VS Code"}.get(app, app)
            out.append(f'<text x="{x:g}" y="{by + 13}"{bold}>{escape(name)}</text>')
            out.append(f'<rect class="k" x="{x + name_w:g}" y="{by}" width="{track:g}" '
                       'height="16" rx="3"/>')
            out.append(f'<rect class="{"t" if ours else "o"}" x="{x + name_w:g}" y="{by}" '
                       f'width="{track * v / vmax:.1f}" height="16" rx="3"/>')
            out.append(f'<text x="{x + col:g}" y="{by + 13}" text-anchor="end"{bold}>'
                       f"{readme_fmt(v, unit)}{'*' if readme_failed(e, label, app)[0] else ''}</text>")
        for j, app in enumerate(readme_missing(e, vals), len(vals)):
            by = y + 30 + j * line
            out.append(f'<text x="{x:g}" y="{by + 13}" class="m">{escape(app)}</text>')
            out.append(f'<text x="{x + col:g}" y="{by + 13}" text-anchor="end" class="m">'
                       "failed</text>")
    for i, note in enumerate(notes):
        out.append(f'<text x="{pad}" y="{height - 16 - 22 * (len(notes) - 1 - i)}" class="m" '
                   f'font-size="{13 if columns == 2 else 11}">{escape(note)}</text>')
    out.append("</svg>")
    write(path, "\n".join(out) + "\n")


def readme_alt(e, plat):
    """The chart in words: Text³'s place in every group, wins and losses."""
    parts = []
    for label, unit, vals in readme_values(e, plat):
        rank = [a for a, _v in vals].index("Text³") + 1
        parts.append(f"{label}: Text³ {readme_fmt(dict(vals)['Text³'], unit)}, "
                     f"{ordinal(rank)} of {len(vals)}")
    return f"{EDITOR_TITLES[plat]}. " + ". ".join(parts) + "."


def all_values(e, plat, row):
    """[(editor, median)] of one row, every editor that was measured."""
    if not e:
        return []
    mem = "ws_mib" if plat == "windows" else "rss_mib"
    _, wl, key, _ = next(r for r in SCORE_ROWS if r[0] == row)
    vals = ((a, d.get("summary", {}).get(f"{key or mem}_median"))
            for a, d in e["workloads"].get(wl, {}).items() if not is_variant(a))
    return [(a, v) for a, v in vals if v is not None]


def scoreboard_json(editors, mac, path):
    """The scoreboard as data (#739): the website renders it as a table,
    so the README image and the website always show the same results."""
    cols = score_cells(editors, mac)
    names = [c for c in ("Windows", "macOS", "Linux") if c in cols]
    plats = {v: k for k, v in EDITOR_TITLES.items()}
    marks, reasons = score_reasons(cols, names, editors)
    systems = []
    for n in names:
        e = editors.get(plats[n])
        if e:
            t3 = next((x for x in e["editors"] if x["app"] == "Text³"), {})
            date, version, commit = e["date"], t3.get("version"), e.get("commit")
        else:  # the older macOS start-up comparison (compare.py)
            date, version = mac["date"], mac["apps"]["Text³"]["version"]
            commit = mac.get("text3_commit")
        cells = {}
        for label, *_r in SCORE_ROWS:
            c = cols[n][2].get(label)
            if c:
                rank, total, v, unit, (oname, ov) = c
                cells[label] = {"rank": rank, "of": total, "value": fmt(v, unit),
                                "other_word": "next" if rank == 1 else "best",
                                "other": oname, "other_value": fmt(ov, unit),
                                "reason": marks.get((n, label)),
                                # For the website's comparison pages (#1309).
                                "all": {a: readme_fmt(v, unit)
                                        for a, v in all_values(e, plats[n], label)}}
        systems.append({"name": n, "editors": int(cols[n][1].split()[0]),
                        "machine": cols[n][1].split(" · ", 1)[1], "date": date,
                        "version": version, "commit": commit, "cells": cells,
                        "versions": {x["app"]: x["version"] for x in e["editors"]
                                     if not is_variant(x["app"])} if e else {}})
    data = {"rows": [r[0] for r in SCORE_ROWS], "systems": systems,
            "reasons": [{"system": n, "row": label, "text": why} for n, label, why in reasons],
            "page": "docs/PERFORMANCE.md"}
    write(path, json.dumps(data, indent=1, ensure_ascii=False) + "\n")


def scoreboard(editors, mac, path):
    cols = score_cells(editors, mac)
    names = [c for c in ("Windows", "macOS", "Linux") if c in cols]
    marks, reasons = score_reasons(cols, names, editors)
    reasons = [f"{n} · {label}: {why}" for n, label, why in reasons]
    left, colw, rowh, top = 180, 230, 46, 98
    width = left + colw * len(names)
    table_end = top + rowh * len(SCORE_ROWS)
    height = table_end + 8 + (14 + 18 * len(reasons) if reasons else 0)
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" font-family="-apple-system,Segoe UI,sans-serif" '
        f'font-size="13">',
        f"<style>text{{fill:#404040}}.m{{fill:#737373}}.r1{{fill:{OCHRE}}}.r1t{{fill:{INK}}}"
        f".r2{{fill:none;stroke:{OCHRE_DARK}}}"
        "@media (prefers-color-scheme:dark){text{fill:#D4D4D4}.m{fill:#A3A3A3}"
        f".r2{{stroke:{OCHRE}}}}}</style>",
        '<text x="0" y="18" font-weight="600" font-size="15">Text³ against other editors</text>',
        '<text x="0" y="36" class="m" font-size="11">Rank among the editors measured '
        "on each system; lower time and memory is better.</text>",
    ]
    for i, n in enumerate(names):
        x = left + i * colw
        out.append(f'<text x="{x}" y="70" font-weight="600">{escape(cols[n][0])}</text>')
        out.append(f'<text x="{x}" y="86" class="m" font-size="11">{escape(cols[n][1])}</text>')
    for r, (label, *_rest) in enumerate(SCORE_ROWS):
        y = top + r * rowh
        out.append(f'<line x1="0" y1="{y}" x2="{width}" y2="{y}" stroke="#D4D4D4"/>')
        out.append(f'<text x="0" y="{y + 28}">{escape(label)}</text>')
        for i, n in enumerate(names):
            x = left + i * colw
            cell = cols[n][2].get(label)
            if not cell:
                out.append(f'<text x="{x}" y="{y + 28}" class="m">not measured yet</text>')
                continue
            rank, total, v, unit, (oname, ov) = cell
            cx, cy = x + 12, y + 23
            if rank == 1:
                out.append(f'<circle cx="{cx}" cy="{cy}" r="12" class="r1"/>')
                out.append(f'<text x="{cx}" y="{cy + 5}" text-anchor="middle" class="r1t" '
                           f'font-weight="700">1</text>')
            elif rank == 2:
                out.append(f'<circle cx="{cx}" cy="{cy}" r="11" class="r2" stroke-width="2"/>')
                out.append(f'<text x="{cx}" y="{cy + 5}" text-anchor="middle" '
                           f'font-weight="700">2</text>')
            else:
                out.append(f'<circle cx="{cx}" cy="{cy}" r="11" fill="none" '
                           f'stroke="#A3A3A3" stroke-width="1.5"/>')
                out.append(f'<text x="{cx}" y="{cy + 5}" text-anchor="middle">{rank}</text>')
            k = marks.get((n, label))
            mark = (f'<tspan font-size="10" font-weight="700" dy="-5">\u2009{k}</tspan>'
                    if k else "")
            back = ' dy="5"' if k else ""
            out.append(f'<text x="{x + 32}" y="{y + 20}" font-weight="600">{fmt(v, unit)}'
                       f'{mark}<tspan class="m" font-weight="400" font-size="11"{back}>'
                       f' of {total}</tspan></text>')
            word = "next" if rank == 1 else "best"
            out.append(f'<text x="{x + 32}" y="{y + 36}" class="m" font-size="11">'
                       f'{word}: {escape(oname)} {fmt(ov, unit)}</text>')
    for k, why in enumerate(reasons, 1):
        y = table_end + 4 + 18 * k
        out.append(f'<text x="0" y="{y}" font-size="11"><tspan font-weight="700">{k}</tspan>'
                   f'<tspan class="m" dx="6">{escape(why)}</tspan></text>')
    out.append("</svg>")
    write(path, "\n".join(out) + "\n")


def latest_editors():
    """{platform: the latest editors.py result} (files sort by date)."""
    editors = {}
    for f in sorted(RESULTS.glob("*.json")):
        e = json.loads(f.read_text(encoding="utf-8"))
        if e.get("kind") == "editors":
            e["_file"] = f.name
            editors[e["platform"]] = e
    return editors


HOSTED = {"linux": "hosted ubuntu-24.04 runner", "windows": "hosted windows-latest runner"}


def hosted_section():
    """The latest weekly run on each GitHub-hosted runner (#775,
    bench/results/hosted/, written by hosted.py): tables named by runner,
    unranked, apart from the scoreboard and the local machines' rows."""
    import editors

    latest = {}
    for f in sorted((RESULTS / "hosted").glob("*.json")):
        e = json.loads(f.read_text(encoding="utf-8"))
        latest[e["platform"]] = (f.name, e)
    if not latest:
        return []
    md = [
        "## Hosted runners (weekly)",
        "",
        "GitHub-hosted runners without a GPU, measured by",
        "`.github/workflows/editors.yml`. Compare editors within one table only:",
        "these are not the machines above, and no rank or scoreboard cell comes",
        "from them.",
        "",
    ]
    for plat, runner in HOSTED.items():
        if plat not in latest:
            continue
        name, e = latest[plat]
        for line in editors.markdown(e).rstrip("\n").split("\n"):
            md.append(f"{line} ({runner})" if line.startswith("### ") else line)
        md += ["", f"{e.get('note')}. {measured_build(e)}. "
               f"Raw data: `bench/results/hosted/{name}`.", ""]
    return md


def generate(out, charts_dir):
    """Write the page to `out` and its charts to `charts_dir`. The
    hand-written parts are always read from docs/performance/."""
    files = sorted(RESULTS.glob("*.json"))
    compares = [json.loads(f.read_text(encoding="utf-8")) for f in files]
    compares = [c for c in compares if c.get("kind") == "compare"]
    charts_dir.mkdir(parents=True, exist_ok=True)
    md = [
        "# Performance",
        "",
        "Lightness and speed are the point of Text³ (docs/QUALITY_GATES.md, G2).",
        "This page is generated by `scripts/bench/report.py` from the measured",
        "results in `bench/results/`; every number comes from a real run, with",
        "the machine, versions and method beside it. Run the measurements",
        "yourself with the scripts named below.",
        "",
        "Rule (owner, 2026-12-06, #734): Never cheat or misstate performance.",
        "Every published rank comes from a real measured run with the same method",
        "for every editor; no benchmark-specific special cases in the product, no",
        "cherry-picked runs, no hand-edited numbers, no dropped rows or editors.",
        "The goal is rank 1–2 in every row of the editor comparison; where an",
        "honest top 2 isn't reachable, the reason is recorded next to the row and",
        "reported to the owner.",
        "",
        "## All ranks",
        "",
        "![Text³'s rank in every test on Windows, macOS and Linux]"
        "(performance/scoreboard.svg)",
        "",
    ]
    if compares:
        c = compares[-1]
        apps = c["apps"]
        order = sorted(apps, key=lambda n: apps[n]["window_ms"]["median"])
        m = c["machine"]
        md += [
            f"## Compared with other editors ({c['date']})",
            "",
            f"{m['os']}, {m['cpu']}, {m['memory_gib']} GB. Text³ commit "
            f"`{c['text3_commit']}`. Method: `{c['method']}`: each app opens the "
            f"same {c['file']} file through Launch Services (`open -n -a`, as a "
            f"double-click does), {c['runs']} alternating runs after one warm-up, "
            "scratch profiles. *Window* is the time until the app's first window "
            "is on screen (window server, polled every millisecond; no in-app "
            f"probe). *Memory* is the resident memory of all the app's processes "
            f"after {c['settle_s']:.0f} s idle. *Size* is the app bundle on disk.",
            "",
            "![Time to first window](performance/compare-window.svg)",
            "",
            "![Memory after opening a file](performance/compare-memory.svg)",
            "",
            "| App | Version | Window, median / p95 | Memory, median | App size |",
            "|---|---|---|---|---|",
        ]
        for n in order:
            a = apps[n]
            name = f"**{n}**" if n == "Text³" else n
            md.append(
                f"| {name} | {a['version']} | {a['window_ms']['median']:.0f} / "
                f"{a['window_ms']['p95']:.0f} ms | {a['idle_rss_mib']['median']:.0f} MiB | "
                f"{a['app_size_bytes'] / 2**20:.0f} MiB |"
            )
        if c.get("not_installed"):
            md += ["", "Not measured on this machine (not installed): "
                   + ", ".join(c["not_installed"]) + "."]
        md += [
            "",
            f"Machine load average at the end of the run: {m['load_average_end']}. "
            "Window time is not the same as the file's text being drawn: it is the "
            "one point that can be measured the same way for every app. TextEdit "
            "is part of macOS, so its libraries are already loaded and shared, "
            "which keeps its size and memory small.",
            "",
        ]
        bar_chart("Time to first window (median)", "ms",
                  [(n, apps[n]["window_ms"]["median"], n == "Text³") for n in order],
                  charts_dir / "compare-window.svg")
        mem_order = sorted(apps, key=lambda n: apps[n]["idle_rss_mib"]["median"])
        bar_chart("Memory after opening a 4 KB file (median)", "MiB",
                  [(n, apps[n]["idle_rss_mib"]["median"], n == "Text³") for n in mem_order],
                  charts_dir / "compare-memory.svg", log=True)
    editors = latest_editors()
    scoreboard(editors, compares[-1] if compares else None, charts_dir / "scoreboard.svg")
    scoreboard_json(editors, compares[-1] if compares else None, charts_dir / "scoreboard.json")
    for plat, e in editors.items():
        if plat in EDITOR_TITLES:
            readme_chart(e, plat, charts_dir / f"readme-{plat}.svg")
            readme_chart(e, plat, charts_dir / f"readme-{plat}-phone.svg", columns=1)
    for plat in ("macos", "linux", "windows"):
        if plat in editors:
            md += editors_section(editors[plat], charts_dir)
    md += hosted_section()
    loads = [json.loads(f.read_text(encoding="utf-8")) for f in files]
    loads = [w for w in loads if w.get("kind") == "workloads" and w.get("set") == "full"]
    mac = [w for w in loads if w["machine"].get("os", "").startswith("macOS")]
    if mac:
        md += large_files(mac[-1])
    md += other_systems(loads)
    # Hand-written analyses that are not generated from a results file
    # (idle memory breakdown, #309).
    idle = CHARTS / "idle-memory.md"
    if idle.exists():
        md += idle.read_text(encoding="utf-8").rstrip("\n").split("\n") + [""]
    # Binary size breakdown (#310): measured by hand (cargo-bloat, section
    # sizes), so it is kept as written text beside the charts.
    size = REPO / "docs" / "performance" / "binary-size.md"
    if size.is_file():
        md += size.read_text(encoding="utf-8").rstrip("\n").split("\n") + [""]
    undo = CHARTS / "undo-large.md"
    if undo.is_file():
        md += undo.read_text(encoding="utf-8").rstrip("\n").split("\n") + [""]
    md += [
        "## Over time",
        "",
        "Text³'s own start-up and memory per change are in docs/BENCHMARKS.md",
        "(`scripts/measure-startup.py`, which uses the in-app start-up probe and",
        "compares against the previous build). Each new comparison run adds a",
        "results file here, so the history accumulates with the code.",
        "",
    ]
    md += history_section(charts_dir)
    md += [
        "## Not measured yet",
        "",
        "- Search speed in other editors (their find dialogs differ too much to",
        "  drive the same way from outside); Text³'s own is above.",
    ]
    if "windows" in editors and gpu_name(editors["windows"]):
        md += [
            "- Linux on real hardware with a graphics driver: that comparison runs",
            "  in a virtual machine and on CI runners, which paint in software.",
            "",
        ]
    else:
        md += [
            "- Linux and Windows on real hardware with a graphics driver: those",
            "  comparisons run in virtual machines and on CI runners, which paint in",
            "  software (`scripts/bench/run-windows.ps1` runs it on any Windows PC).",
            "",
        ]
    write(out, "\n".join(md))


def stale():
    """Generate into a scratch directory and return the committed files
    that differ from it (#490): the page, every chart it writes, and any
    committed chart it no longer writes. The hand-written docs/performance/
    *.md parts are inputs, not output, so they are left out."""
    import tempfile

    docs = REPO / "docs"
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        generate(tmp / OUT.name, tmp / CHARTS.name)
        made = [tmp / OUT.name] + sorted((tmp / CHARTS.name).iterdir())
        bad = []
        for f in made:
            rel = f.relative_to(tmp)
            committed = docs / rel
            if not committed.is_file() or committed.read_bytes() != f.read_bytes():
                bad.append(str(Path("docs") / rel))
        for f in sorted(CHARTS.glob("*.svg")):
            if not (tmp / CHARTS.name / f.name).is_file():
                bad.append(f"{f.relative_to(REPO)} (no longer generated)")
        return bad


def main():
    import sys

    args = sys.argv[1:]
    if args not in ([], ["--check"]):
        print("usage: scripts/bench/report.py [--check]", file=sys.stderr)
        sys.exit(2)
    if args == ["--check"]:
        bad = stale()
        if bad:
            print("Not what scripts/bench/report.py writes (run it and commit):")
            print("\n".join(f"  {f}" for f in bad))
            sys.exit(1)
        mixed = method_problems()
        if mixed:
            print("Results that mix key-latency methods (docs/BENCHMARKS.md, #750):")
            print("\n".join(f"  {f}" for f in mixed))
            sys.exit(1)
        notes = note_problems(latest_editors())
        if notes:
            print(f"{ROW_NOTES.relative_to(REPO)} does not fit the latest results:")
            print("\n".join(f"  {f}" for f in notes))
            sys.exit(1)
        warned = key_warnings()
        if warned:  # a warning: committed results before #750 lack the fields
            print("Key rows to read with care (docs/BENCHMARKS.md, #750):", file=sys.stderr)
            print("\n".join(f"  {w}" for w in warned), file=sys.stderr)
        print(f"{OUT.relative_to(REPO)} and its charts are up to date")
        return
    generate(OUT, CHARTS)
    print(f"wrote {OUT.relative_to(REPO)} and {CHARTS.relative_to(REPO)}/")


if __name__ == "__main__":
    main()
