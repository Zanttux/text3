#!/usr/bin/env python3
"""docs/PERFORMANCE.md and its charts are exactly what report.py writes
(#490), so a regeneration never drops a hand-added sentence. Runs with
python3 -m unittest discover -s scripts/bench -p 'test_*.py'."""

import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import report


class CommittedPageTest(unittest.TestCase):
    def test_committed_page_matches_generator(self):
        self.assertEqual(
            report.stale(), [],
            "run scripts/bench/report.py and commit the result; text belongs "
            "in its template or in docs/performance/*.md")

    def test_reports_changed_and_orphaned_files(self):
        """On a copy of docs/: a changed page, a changed chart and a chart
        no longer generated are reported; hand-written *.md inputs are not."""
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)
            shutil.copytree(report.REPO / "docs" / "performance",
                            repo / "docs" / "performance")
            shutil.copy(report.OUT, repo / "docs" / "PERFORMANCE.md")
            charts = repo / "docs" / "performance"
            (charts / "old-chart.svg").write_text("<svg/>\n", encoding="utf-8")
            (charts / "notes.md").write_text("not generated\n", encoding="utf-8")
            score = charts / "scoreboard.svg"
            score.write_bytes(score.read_bytes() + b"<!-- edited -->\n")
            page = repo / "docs" / "PERFORMANCE.md"
            page.write_bytes(page.read_bytes() + b"\nHand-added.\n")
            with mock.patch.multiple(report, REPO=repo, OUT=page, CHARTS=charts):
                bad = report.stale()
        self.assertEqual(bad, [
            str(Path("docs") / "PERFORMANCE.md"),
            str(Path("docs") / "performance" / "scoreboard.svg"),
            f"{Path('docs') / 'performance' / 'old-chart.svg'} (no longer generated)",
        ])

    def test_rejects_unknown_arguments(self):
        for args in (["--chek"], ["--check", "x"], ["docs"]):
            run = subprocess.run([sys.executable, report.__file__, *args],
                                 capture_output=True, text=True)
            self.assertEqual(run.returncode, 2, args)
            self.assertIn("usage:", run.stderr)



class KeyRowWarnings(unittest.TestCase):
    def result(self, raw):
        return {"workloads": {"type": {"Text³": {"raw": raw}}}}

    def run_of(self, noise, **more):
        return {"latency_ms": [9.0], "missed": 0, "noise": noise, **more}

    def test_noise_disagreement_warns(self):
        w = report.key_row_warnings(self.result([self.run_of(0), self.run_of(8632)]))
        self.assertEqual(len(w), 1)
        self.assertIn("[0, 8632]", w[0])
        self.assertIn("[48, 12948]", w[0])

    def test_recorded_limit_wins_and_steady_noise_is_quiet(self):
        steady = self.result([self.run_of(0, limit=48), self.run_of(10, limit=58)])
        self.assertEqual(report.key_row_warnings(steady), [])
        odd = self.result([self.run_of(0, limit=48), self.run_of(0, limit=5000)])
        self.assertEqual(len(report.key_row_warnings(odd)), 1)

    def test_dropped_keys_warn(self):
        w = report.key_row_warnings(self.result([self.run_of(0, missed=3, timeouts=2)]))
        self.assertEqual(len(w), 1)
        self.assertIn("3 missed keys (2 never settled)", w[0])
        self.assertEqual(report.key_row_warnings(self.result([self.run_of(0)])), [])


class UiCpuTime(unittest.TestCase):
    """#524: the UI thread's CPU time is shown beside *app* when a
    results file has it, and older files read as before."""

    @staticmethod
    def results(**scroll):
        summary = {k: {"median": v} for k, v in
                   {"ui_ms_p50": 2.3, "ui_ms_p95": 10.8, "frame_ms_p50": 13.2,
                    "frame_ms_p95": 14.0, **scroll}.items()}
        return {"machine": {"machine": "arm64", "os": "test"}, "date": "2026-12-04",
                "method": "workloads.py", "runs": 3,
                "workloads": {"scroll-50mb": {"summary": summary}}}

    def test_shown_when_measured(self):
        md = "\n".join(report.large_files(
            self.results(ui_cpu_ms_p50=2.1, ui_cpu_ms_p95=2.9)))
        self.assertIn("app 2.3 ms / p95 11 ms (CPU 2.1 ms / p95 2.9 ms); on screen", md)
        self.assertIn("`ui_cpu_ms`, report only", md)

    def test_older_results_unchanged(self):
        md = "\n".join(report.large_files(self.results()))
        self.assertIn("app 2.3 ms / p95 11 ms; on screen", md)
        self.assertNotIn("CPU", md)


class TextVariantsAndGpu(unittest.TestCase):
    """A Text³ build measured beside Text³ ("Text³ (wgpu)", a candidate)
    is not ranked against it, and a result that names its GPU says so on
    the scoreboard instead of "no GPU" (owner's PC, 2026-12-04)."""

    @staticmethod
    def editors(**extra):
        def start(ms):
            return {"summary": {"window_ms_median": ms, "ws_mib_median": 50.0}}
        return {"windows": {
            "platform": "windows", "note": "A PC", "editors": [
                {"app": a} for a in ("Text³", "Text³ (wgpu)", "Notepad++")],
            "workloads": {"start": {"Text³": start(300), "Text³ (wgpu)": start(200),
                                    "Notepad++": start(350)}},
            **extra}}

    def test_variant_not_ranked(self):
        header, sub, cells = report.score_cells(self.editors(), None)["Windows"]
        rank, total, value, _, best = cells["Start-up"]
        self.assertEqual((rank, total, value), (1, 2, 300))
        self.assertEqual(best, ("Notepad++", 350))
        self.assertTrue(sub.startswith("2 editors · "), sub)

    def test_gpu_named(self):
        sub = report.score_cells(self.editors(gpu="AMD Radeon 660M"), None)["Windows"][1]
        self.assertEqual(sub, "2 editors · AMD Radeon 660M")
        sub = report.score_cells(self.editors(), None)["Windows"][1]
        self.assertEqual(sub, "2 editors · no GPU")

    def test_gpu_from_run_windows_note(self):
        e = self.editors(note="Owner's Windows PC: AMD Ryzen 5 7535HS with Radeon "
                              "Graphics, AMD Radeon(TM) 660M")
        sub = report.score_cells(e, None)["Windows"][1]
        self.assertEqual(sub, "2 editors · AMD Radeon(TM) 660M")

    def test_version_when_commit_missing(self):
        self.assertEqual(report.measured_build({"commit": None, "version": "0.2.4"}),
                         "Text³ 0.2.4 (commit not recorded)")
        self.assertEqual(report.measured_build({"commit": "abc1234"}),
                         "Text³ commit `abc1234`")


class RowsBehind(unittest.TestCase):
    """#734: rows where Text³ ranks third or lower are listed under the
    platform's table with the reason from docs/performance/row-notes.json,
    numbered on the scoreboard with a one-line reason under it; notes are
    tied to the result they were written for and checked; each workload's
    machine load and unseen keys are shown."""

    @staticmethod
    def result(**extra):
        def start(*v):
            return {"summary": {"window_ms_median": v[0], "rss_mib_median": v[1]}}
        return {"platform": "linux", "date": "2026-12-06", "note": "A VM", "commit": "abc",
                "_file": "2026-12-06-x.json",
                "editors": [{"app": a, "version": "1", "size_mib": 1.0, "size_note": "binary"}
                            for a in ("Text³", "A", "B")],
                "workloads": {"start": {"Text³": start(300, 10), "A": start(100, 20),
                                        "B": start(200, 30)}},
                "load": {"start": {"before": [0.5, 0.4, 0.3], "after": [1.25, 0.5, 0.3],
                                   "host": {"median": 3.04, "max": 7.5}}}, **extra}

    @staticmethod
    def notes(result="2026-12-06-x.json", **rows):
        rows = rows or {"Start-up": {"short": "software rendering", "note": "Software rendering."}}
        return {"linux": {"result": result, "rows": rows}}

    def render(self, notes, result=None):
        result = result or self.result()
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(report, "row_notes", return_value=notes):
            md = "\n".join(report.editors_section(result, Path(tmp)))
            report.scoreboard({"linux": result}, None, Path(tmp) / "s.svg")
            svg = (Path(tmp) / "s.svg").read_text(encoding="utf-8")
            problems = report.note_problems({"linux": result})
        return md, svg, problems

    def test_listed_with_note_and_numbered(self):
        md, svg, problems = self.render(self.notes())
        self.assertIn("- Start-up: 3rd of 3, 300 ms against A's 100 ms. Software rendering.", md)
        self.assertIn("Machine load (1-minute average) before → after each workload: "
                      "start 0.5 → 1.2.", md)
        self.assertIn("during each workload, median / highest: start 3.0 / 7.5.", md)
        self.assertIn('dy="-5">\u20091</tspan>', svg)
        self.assertIn("Linux · Start-up: software rendering</tspan>", svg)
        self.assertEqual(problems, [])

    def test_without_note(self):
        md, svg, problems = self.render({})
        self.assertIn("300 ms against A's 100 ms. Reason not recorded yet.", md)
        self.assertNotIn("Linux · Start-up", svg)
        self.assertEqual(problems, ["linux, Start-up: ranked third or lower without a reason"])

    def test_stale_note_dated_and_failing(self):
        md, svg, problems = self.render(self.notes(result="2026-11-30-x.json"))
        self.assertIn("Software rendering. (written for the 2026-11-30 result.)", md)
        self.assertIn("software rendering (written for 2026-11-30)", svg)
        self.assertEqual(problems, ["linux: notes written for 2026-11-30-x.json, "
                                    "latest result is 2026-12-06-x.json"])

    def test_note_keys_checked(self):
        notes = self.notes(**{"Start-up": {"short": "s", "note": "n"},
                              "Startup": {"short": "s", "note": "n"},
                              "Memory, small file": {"short": "s", "note": "n"}})
        notes["linux"]["rows"]["Typing latency"] = {"note": "no short"}
        notes["beos"] = {"result": "x", "rows": {}}
        problems = self.render(notes)[2]
        self.assertIn("unknown platform 'beos'", problems)
        self.assertIn("linux: unknown row 'Startup'", problems)
        self.assertIn('linux, Typing latency: needs "short" and "note"', problems)
        self.assertIn("linux, Memory, small file: now first or second; remove its note",
                      problems)

    def test_committed_notes_fit_latest_results(self):
        self.assertEqual(report.note_problems(report.latest_editors()), [])

    def test_load_none_and_unseen_keys(self):
        r = self.result()
        r["load"] = {"start": {"before": None, "after": None}}
        r["workloads"]["type"] = {a: {"summary": {"latency_ms_median": 10.0,
                                                  "latency_ms_p95": 20.0, "keys": 113,
                                                  "missed": m}}
                                  for a, m in (("Text³", 0), ("A", 7), ("B", 0))}
        md = self.render(self.notes(), r)[0]
        self.assertNotIn("Machine load", md)
        self.assertIn("10 ms / 20 ms (7 of 120 keys not seen)", md)

    def test_timeouts_shown(self):
        r = self.result()
        r["workloads"]["type"] = {a: {"summary": {"latency_ms_median": 10.0, "keys": 100,
                                                  "missed": 0, "timeouts": t}}
                                  for a, t in (("Text³", 4), ("A", 0), ("B", 0))}
        md = self.render(self.notes(), r)[0]
        self.assertIn("10 ms (4 keys never settled)", md)

    def test_key_method_named(self):
        r = self.result()
        self.assertEqual(report.key_method(r), "")
        r["workloads"]["type"] = {"Text³": {"raw": [{"latency_ms": [9.0]}]}}
        self.assertIn("method before #750", report.key_method(r))
        r["workloads"]["type"]["Text³"]["raw"][0]["masked"] = 12
        self.assertIn("content area only", report.key_method(r))

    def test_mixed_methods_fail_check(self):
        old = {"latency_ms": [9.0]}
        new = {"latency_ms": [9.0], "masked": 10, "top": 32}
        e = {"kind": "editors", "platform": "macos",
             "workloads": {"type": {"Text³": {"raw": [new, new]}},
                           "pagedown-10mb": {"A": {"raw": [new]}}}}
        self.assertEqual(len(report.key_methods(e)), 1)
        e["workloads"]["pagedown-10mb"]["A"]["raw"].append(old)
        self.assertEqual(len(report.key_methods(e)), 2)
        e2 = json.loads(json.dumps(e))
        e2["workloads"]["pagedown-10mb"]["A"]["raw"] = [dict(new, top=0)]
        self.assertEqual(len(report.key_methods(e2)), 2)  # different title-bar rows
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "2026-12-07-editors-macos.json").write_text(json.dumps(e))
            with mock.patch.object(report, "RESULTS", Path(tmp)):
                bad = report.method_problems()
        self.assertEqual(len(bad), 1)
        self.assertIn("mix screen comparisons", bad[0])

    def test_failed_runs_carry_no_method(self):
        good = {"latency_ms": [9.0], "masked": 10, "top": 32}
        lost = {"window_ms": 300, "error": "another window took the keyboard"}
        helper = {"window_ms": 300, "latency_ms": [], "missed": 40, "noise": 0,
                  "error": "most keys not seen on screen"}
        e = {"workloads": {"type": {"T": {"raw": [good, lost, helper]}}}}
        self.assertEqual(report.key_methods(e), {(True, 32, None, None)})

    def test_idle_content_limit_is_its_own_method(self):
        masked = {"latency_ms": [9.0], "masked": 10, "top": 32}
        settled = dict(masked, limit_rule="idle-content")
        e = {"workloads": {"type": {"T": {"raw": [masked, settled]}}}}
        self.assertEqual(len(report.key_methods(e)), 2)
        e = {"workloads": {"type": {"T": {"raw": [settled]}}}}
        self.assertIn("largest idle change of the content area", report.key_method(e))

    def test_rounding_is_its_own_method(self):
        # macOS runs that let bytes move by the window server's rounding
        # (#835) do not share a table with exact ones.
        exact = {"latency_ms": [9.0], "masked": 10, "top": 32, "limit_rule": "idle-content"}
        rounded = dict(exact, rounding=3)
        e = {"workloads": {"type": {"T": {"raw": [exact]}},
                           "type-long-line-end": {"T": {"raw": [rounded]}}}}
        self.assertEqual(len(report.key_methods(e)), 2)
        # The published note says so when the runs allowed it.
        self.assertNotIn("#835", report.key_method({"workloads": {"type": {"T": {"raw": [exact]}}}}))
        note = report.key_method({"workloads": {"type": {"T": {"raw": [rounded]}}}})
        self.assertIn("moves by 3 or less does not count", note)

    def test_committed_results_one_method_each(self):
        self.assertEqual(report.method_problems(), [])

    def test_ordinal(self):
        self.assertEqual([report.ordinal(n) for n in (1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 111)],
                         ["1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd",
                          "23rd", "111th"])


class ScoreboardJson(unittest.TestCase):
    """#739: scoreboard.json carries what the SVG shows, for the website."""

    def test_committed_json_matches_cells(self):
        data = json.loads((report.CHARTS / "scoreboard.json").read_text(encoding="utf-8"))
        editors = report.latest_editors()
        cols = report.score_cells(editors, None)
        self.assertEqual(data["rows"], [r[0] for r in report.SCORE_ROWS])
        marks = 0
        for s in data["systems"]:
            for label, c in s["cells"].items():
                rank, total, v, unit, (oname, ov) = cols[s["name"]][2][label]
                self.assertEqual((c["rank"], c["of"], c["value"], c["other"]),
                                 (rank, total, report.fmt(v, unit), oname))
                self.assertEqual(c["reason"] is not None, rank >= 3)
                marks += c["reason"] is not None
        self.assertEqual(marks, len(data["reasons"]))


class Compose(unittest.TestCase):
    """#733: a result built from parts is exactly what compose.py writes
    from the raw editors.py files, host-load log and reading in
    bench/results/parts/<run>/."""

    def test_mixed_methods_refused(self):
        import compose
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp).resolve()
            base = {"kind": "editors", "platform": "macos", "commit": "a", "note": "n",
                    "date": "2026-12-07", "editors": []}
            (d / "a.json").write_text(json.dumps(dict(base, workloads={
                "type": {"T": {"raw": [{"latency_ms": [1.0], "masked": 3, "top": 32}]}}})))
            (d / "b.json").write_text(json.dumps(dict(base, workloads={
                "type-10mb": {"T": {"raw": [{"latency_ms": [1.0]}]}}})))
            (d / "manifest.json").write_text(json.dumps({"out": "x.json", "parts": ["a.json", "b.json"]}))
            (d / "c.json").write_text(json.dumps(dict(base, workloads={
                "type-10mb": {"T": {"raw": [{"window_ms": 1, "error": "no window"},
                                            {"latency_ms": [], "error": "x"}]}}})))
            (d / "ok.json").write_text(json.dumps({"out": "y.json", "parts": ["a.json", "c.json"]}))
            with mock.patch.object(compose, "RESULTS", d):
                compose.compose(d / "ok.json")  # failed runs do not make it mixed
            with mock.patch.object(compose, "RESULTS", d), self.assertRaises(SystemExit) as cm:
                compose.compose(d / "manifest.json")
        self.assertIn("mix screen comparisons", str(cm.exception))

    def test_rounded_and_exact_runs_refused(self):
        # A macOS run with the #835 rounding and one without do not make
        # one result.
        import compose
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp).resolve()
            base = {"kind": "editors", "platform": "macos", "commit": "a", "note": "n",
                    "date": "2026-12-14", "editors": []}
            run = {"latency_ms": [1.0], "masked": 3, "top": 32, "limit_rule": "idle-content"}
            (d / "a.json").write_text(json.dumps(dict(base, workloads={
                "type": {"T": {"raw": [run]}}})))
            (d / "b.json").write_text(json.dumps(dict(base, workloads={
                "type-long-line-end": {"T": {"raw": [dict(run, rounding=3)]}}})))
            (d / "c.json").write_text(json.dumps(dict(base, workloads={
                "type-10mb": {"T": {"raw": [dict(run, rounding=3)]}}})))
            (d / "mixed.json").write_text(json.dumps({"out": "x.json", "parts": ["a.json", "b.json"]}))
            (d / "ok.json").write_text(json.dumps({"out": "y.json", "parts": ["b.json", "c.json"]}))
            with mock.patch.object(compose, "RESULTS", d):
                compose.compose(d / "ok.json")
            with mock.patch.object(compose, "RESULTS", d), self.assertRaises(SystemExit) as cm:
                compose.compose(d / "mixed.json")
        self.assertIn("mix screen comparisons", str(cm.exception))

    def test_committed_composites_match_parts(self):
        import compose
        manifests = sorted((report.RESULTS / "parts").glob("*/manifest.json"))
        self.assertTrue(manifests)
        for m in manifests:
            out, text = compose.compose(m)
            self.assertEqual(out.read_text(encoding="utf-8"), text, m)
            sources = json.loads(text)["sources"]
            for wl, src in sources.items():
                part = json.loads((report.RESULTS / src).read_text(encoding="utf-8"))
                self.assertEqual(part["workloads"][wl], json.loads(text)["workloads"][wl])


class ReadmeCharts(unittest.TestCase):
    """#1099: the README's bars show every editor and also the losses."""

    def setUp(self):
        self.editors = report.latest_editors()

    def test_every_bar_and_value_is_the_measured_one(self):
        bar = re.compile(r'<text [^>]*>([^<]+)</text>\n<rect class="k"[^>]*width="([\d.]+)"[^>]*>\n'
                         r'<rect class="([to])"[^>]*width="([\d.]+)"[^>]*>\n<text [^>]*>([^<]+)</text>')
        for plat, e in self.editors.items():
            want = []
            for label, unit, vals in report.readme_values(e, plat):
                top = max(v for _a, v in vals)
                want += [(a.replace("Visual Studio Code", "VS Code"), "t" if a == "Text³" else "o", v / top,
                          report.readme_fmt(v, unit) + "*" * bool(report.readme_failed(e, label, a)[0]))
                         for a, v in vals]
            for name in (f"readme-{plat}.svg", f"readme-{plat}-phone.svg"):
                got = bar.findall((report.CHARTS / name).read_text(encoding="utf-8"))
                self.assertEqual([(a, c, v) for a, _k, c, _w, v in got], [(a, c, v) for a, c, _s, v in want], name)
                for (a, track, _c, w, _v), (_a, _c2, share, _v2) in zip(got, want):
                    self.assertAlmostEqual(float(w) / float(track), share, delta=0.002, msg=(name, a))

    def test_every_measured_editor_is_named_in_every_row(self):
        for plat, e in self.editors.items():
            svg = (report.CHARTS / f"readme-{plat}.svg").read_text(encoding="utf-8")
            self.assertEqual([r[0] for r in report.readme_values(e, plat)], list(report.README_ROWS), plat)
            for x in e["editors"]:
                if not report.is_variant(x["app"]):
                    name = x["app"].replace("Visual Studio Code", "VS Code")
                    self.assertEqual(svg.count(f">{name}</text>"), len(report.README_ROWS), (plat, name))

    def test_partly_failed_runs_are_said(self):
        svg = (report.CHARTS / "readme-linux.svg").read_text(encoding="utf-8")
        failed = report.readme_failed(self.editors["linux"], "Open a 100 MB file", "gedit")
        if failed[0]:
            self.assertIn(f"gedit, open a 100 MB file: {failed[0]} of {failed[1]} runs failed", svg)

    def test_bars_start_at_zero_and_are_linear(self):
        e = {"date": "2026-01-01", "editors": [{"app": a} for a in ("Text³", "Other", "Third")],
             "workloads": {"start": {"Text³": {"summary": {"window_ms_median": 200, "rss_mib_median": 1}},
                                     "Other": {"summary": {"window_ms_median": 100, "rss_mib_median": 1}},
                                     "Third": {"summary": {}}}}}
        with tempfile.TemporaryDirectory() as tmp:
            report.readme_chart(e, "linux", Path(tmp) / "c.svg")
            svg = (Path(tmp) / "c.svg").read_text(encoding="utf-8")
        ours = float(re.search(r'class="t"[^>]*width="([\d.]+)"', svg)[1])
        other = float(re.search(r'class="o"[^>]*width="([\d.]+)"', svg)[1])
        self.assertAlmostEqual(ours, 2 * other, delta=0.1)
        self.assertIn(">failed</text>", svg)

    def test_a_tie_is_not_won_by_text3(self):
        rank, n, _v, _u, best = report.rank_of({"Text³": 27.2, "Mousepad": 27.2, "Geany": 28.2}, "ms")
        self.assertEqual((rank, n, best), (2, 3, ("Mousepad", 27.2)))

    def test_readme_text_matches_the_charts(self):
        page = (report.REPO / "README.md").read_text(encoding="utf-8")
        for plat, e in self.editors.items():
            self.assertIn(f'src="docs/performance/readme-{plat}.svg" alt="{report.readme_alt(e, plat)}"', page)


if __name__ == "__main__":
    unittest.main()
