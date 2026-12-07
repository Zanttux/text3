#!/usr/bin/env python3
"""Tests of the budget rule in workloads.py (#397): python3 -m unittest
discover -s scripts/bench -p 'test_*.py'. No app is started."""

import argparse
import contextlib
import io
import json
import unittest
from pathlib import Path
from unittest import mock

import workloads as wl


def result(name, values, metric="find_ms"):
    runs = [{metric: v} for v in values]
    return {"workloads": {name: {"summary": wl.summarize(runs), "runs": runs}}}


def fake_measure(values, metric="find_ms", error=None):
    calls = []

    def measure(name, count, label):
        calls.append((name, count, label))
        return [{metric: v} for v in values[:count]], error
    return measure, calls


def fake_launch(script):
    """launch(name) answering from `script[name]`: a list of records or
    error strings, used in order."""
    calls = []

    def launch(name):
        calls.append(name)
        item = script[name].pop(0)
        return (None, item) if isinstance(item, str) else (item, None)
    return launch, calls


def quiet(fn, *args):
    with contextlib.redirect_stdout(io.StringIO()):
        return fn(*args)


CHOSEN = {
    "open-10mb": ("open", 10 << 20, {}),
    "find-50mb": ("find", 50 << 20, {}),
}


class Confirmation(unittest.TestCase):
    table = {"find-50mb": {"find_ms": 450}}

    def check(self, res, table=None):
        return quiet(wl.check, res, {"workloads": table or self.table})

    def test_two_stalls_in_three_runs_are_confirmed_away(self):
        # Two ~1 s stalls (CI job of 2026-12-02, f441320) and four normal
        # confirmation runs: median of 7 is a normal run.
        res = result("find-50mb", [1167.1, 61.8, 1186.3])
        measure, calls = fake_measure([150.0, 120.0, 90.0, 300.0])
        self.assertEqual(quiet(wl.confirm, res, self.table, measure, 4), [])
        self.assertEqual(calls, [("find-50mb", 4, "confirm")])
        w = res["workloads"]["find-50mb"]
        self.assertEqual(len(w["runs"]), 7)
        self.assertEqual(w["confirmed"]["runs_before"], 3)
        self.assertEqual(self.check(res), [])

    def test_real_slowdown_still_fails(self):
        res = result("find-50mb", [900.0, 950.0, 870.0])
        measure, _ = fake_measure([910.0, 880.0, 940.0, 905.0])
        quiet(wl.confirm, res, self.table, measure, 4)
        failed = self.check(res)
        self.assertEqual(len(failed), 1)
        self.assertIn("find_ms", failed[0])

    def test_median_just_under_a_limit_is_confirmed_and_can_fail(self):
        # 430 of 450 is in the grey zone (> 85 %): 4 more runs, and the
        # median of 7 (470) fails.
        res = result("find-50mb", [430.0, 420.0, 480.0])
        measure, calls = fake_measure([470.0, 490.0, 500.0, 475.0])
        quiet(wl.confirm, res, self.table, measure, 4)
        self.assertEqual(len(calls), 1)
        self.assertEqual(len(self.check(res)), 1)

    def test_median_well_within_budget_is_not_measured_again(self):
        res = result("find-50mb", [100.0, 1160.0, 120.0])
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, self.table, measure, 4)
        self.assertEqual(calls, [])
        self.assertNotIn("confirmed", res["workloads"]["find-50mb"])

    def test_confirmation_crash_is_an_error(self):
        res = result("find-50mb", [900.0, 950.0, 870.0])
        measure, _ = fake_measure([910.0], error="find-50mb: exit 101")
        errors = quiet(wl.confirm, res, self.table, measure, 4)
        self.assertEqual(errors, ["find-50mb: exit 101"])
        self.assertEqual(res["workloads"]["find-50mb"]["confirmed"]["runs_added"], 1)

    def test_no_input_fails_without_confirmation(self):
        # #311: idle frames are a broken run, not noise, even when a time
        # is over its limit too.
        table = {"type-50mb": {"ui_ms_p95": 16}}
        runs = [{"ui_ms_p95": 30.0, "inserted": 0} for _ in range(3)]
        res = {"workloads": {"type-50mb": {"summary": wl.summarize(runs), "runs": runs}}}
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, table, measure, 4)
        self.assertEqual(calls, [])
        self.assertEqual(len(self.check(res, table)), 2)

    def test_no_suggestion_list_fails_without_confirmation(self):
        # type-4mb-rs (#465): a run in which the list never opened measured
        # plain typing; that fails at once, even with a time near its limit.
        table = {"type-4mb-rs": {"ui_ms_p95": 16}}
        runs = [{"ui_ms_p95": 15.0, "inserted": 100, "list_open_steps": 0}] * 3
        w = {"summary": wl.summarize(runs), "runs": runs,
             "env": {"STEPS": "100", "TEXT": "x"}}
        res = {"workloads": {"type-4mb-rs": w}}
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, table, measure, 4)
        self.assertEqual(calls, [])
        failed = self.check(res, table)
        self.assertEqual(len(failed), 1)
        self.assertIn("list_open_steps", failed[0])

    def test_memory_over_budget_is_not_confirmed(self):
        # Peak memory is not hit by a runner stall: it fails at once, and
        # the over-budget time in the same workload is not measured again.
        table = {"find-50mb": {"find_ms": 450, "peak_rss_mib": 510}}
        runs = [{"find_ms": v, "peak_rss_mib": 600.0} for v in (900.0, 950.0, 870.0)]
        res = {"workloads": {"find-50mb": {"summary": wl.summarize(runs), "runs": runs}}}
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, table, measure, 4)
        self.assertEqual(calls, [])
        self.assertEqual(len(self.check(res, table)), 2)

    def test_p95_limit_is_not_confirmed(self):
        # More runs only raise a p95; such a limit fails at once.
        table = {"find-50mb": {"find_ms@p95": 450}}
        res = result("find-50mb", [100.0, 100.0, 1100.0])
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, table, measure, 4)
        self.assertEqual(calls, [])

    def test_platform_limits_replace_common_ones(self):
        budgets = {"workloads": {"find-50mb": {"find_ms": 110, "_comment": "x"}},
                   "workloads_by_os": {wl.os_key(): {"find-50mb": {"find_ms": 450}}}}
        self.assertEqual(wl.limits_table(budgets), {"find-50mb": {"find_ms": 450}})


class WarmUp(unittest.TestCase):
    def test_warm_up_is_not_counted(self):
        launch, calls = fake_launch({
            "open-10mb": [{"shown_ms": 1100.0}, {"shown_ms": 150.0},
                          {"shown_ms": 160.0}, {"shown_ms": 170.0}],
            "find-50mb": [{"find_ms": 80.0}] * 3,
        })
        measured, warm, errors = quiet(wl.measure_all, CHOSEN, 3, 1, launch)
        self.assertEqual(errors, [])
        self.assertEqual(calls, ["open-10mb"] * 4 + ["find-50mb"] * 3)
        self.assertEqual(warm, {"workload": "open-10mb", "runs": [{"shown_ms": 1100.0}]})
        self.assertEqual([r["shown_ms"] for r in measured["open-10mb"]["runs"]],
                         [150.0, 160.0, 170.0])
        self.assertEqual(measured["open-10mb"]["summary"]["shown_ms"]["max"], 170.0)

    def test_warm_up_crash_stops_the_measurement(self):
        launch, calls = fake_launch({"open-10mb": ["exit 101: panic"]})
        measured, warm, errors = quiet(wl.measure_all, CHOSEN, 3, 1, launch)
        self.assertEqual(errors, ["open-10mb: exit 101: panic"])
        self.assertEqual(calls, ["open-10mb"])
        self.assertEqual(measured, {})
        self.assertEqual(warm["runs"], [])

    def test_no_warm_up(self):
        launch, calls = fake_launch({"open-10mb": [{"shown_ms": 1.0}],
                                     "find-50mb": [{"find_ms": 1.0}]})
        _, warm, _ = quiet(wl.measure_all, CHOSEN, 1, 0, launch)
        self.assertIsNone(warm)
        self.assertEqual(calls, ["open-10mb", "find-50mb"])

    def test_warm_up_uses_the_lightest_workload_without_open_10mb(self):
        chosen = {"log-200mb": ("log", 200 << 20, {}),
                  "pagedown-10mb": ("pagedown", 10 << 20, {}),
                  "find-50mb": ("find", 50 << 20, {})}
        self.assertEqual(wl.warmup_workload(chosen), "pagedown-10mb")
        self.assertEqual(wl.warmup_workload(CHOSEN), "open-10mb")

    def test_negative_counts_are_rejected(self):
        self.assertEqual(wl.count_arg("0"), 0)
        with self.assertRaises(argparse.ArgumentTypeError):
            wl.count_arg("-1")


class UiCpuTime(unittest.TestCase):
    """#524: ui_cpu_ms_* and the clock rate pass through to the summary
    and have no limit: a large value never fails a check."""

    def test_passed_through_without_a_limit(self):
        runs = [{"ui_ms_p95": 10.0, "ui_cpu_ms_p50": 2.0, "ui_cpu_ms_p95": p95,
                 "ui_cpu_clock_mhz": 1000.0, "lines_moved": 4000}
                for p95 in (2.5, 900.0, 3.0)]
        summary = wl.summarize(runs)
        self.assertEqual(summary["ui_cpu_ms_p50"]["median"], 2.0)
        self.assertEqual(summary["ui_cpu_ms_p95"]["median"], 3.0)
        self.assertEqual(summary["ui_cpu_clock_mhz"]["median"], 1000.0)
        res = {"workloads": {"scroll-50mb": {"summary": summary, "runs": runs}}}
        failed = quiet(wl.check, res, {"workloads": {"scroll-50mb": {"ui_ms_p95": 30}}})
        self.assertEqual(failed, [])


class WindowsUiCpuLimits(unittest.TestCase):
    """#343: on the faster WARP runners ui_ms_p95 has a tail of one paint
    (the UI thread waits for the software renderer) while ui_cpu_ms_p95
    does not grow. The Windows limits check the CPU time, so such a run
    passes and a real increase of the app's own work fails."""

    def windows_limits(self):
        path = Path(__file__).resolve().parents[2] / "bench" / "budgets.json"
        budgets = json.loads(path.read_text(encoding="utf-8"))
        with mock.patch.object(wl, "os_key", lambda: "windows"):
            return wl.limits_table(budgets)

    def run_check(self, ui95, cpu95):
        runs = [{"ui_ms_p95": ui95, "ui_cpu_ms_p95": cpu95, "frame_ms_p95": 15.0,
                 "lines_moved": 4000} for _ in range(3)]
        res = {"workloads": {"scroll-50mb": {"summary": wl.summarize(runs), "runs": runs}}}
        return quiet(wl.check, res, {"workloads": {"scroll-50mb":
                                                   self.windows_limits()["scroll-50mb"]}})

    def test_every_windows_ui_limit_has_a_cpu_limit(self):
        for name, limits in self.windows_limits().items():
            if "ui_ms_p95" in limits:
                self.assertIn("ui_cpu_ms_p95", limits, name)
                self.assertLess(limits["ui_cpu_ms_p95"], limits["ui_ms_p95"], name)

    def test_fast_runner_tail_passes(self):
        # scroll-50mb on a fast-WARP job of 2026-12-05: ui 10.5, CPU 2.4 ms.
        self.assertEqual(self.run_check(10.5, 2.4), [])

    def test_more_app_work_fails(self):
        failed = self.run_check(10.5, 7.0)
        self.assertEqual(len(failed), 1)
        self.assertIn("ui_cpu_ms_p95", failed[0])


class HighlightedVariant(unittest.TestCase):
    """#600: type-4mb-rs-highlighted types what type-4mb-rs types into the
    same file, after highlighting has finished, and has no budget."""

    def test_same_file_and_typing_as_type_4mb_rs(self):
        for quick in (True, False):
            chosen = wl.workloads(quick)
            scenario, size, env = chosen["type-4mb-rs-highlighted"]
            base = chosen["type-4mb-rs"]
            self.assertEqual((scenario, size), base[:2])
            self.assertEqual(env, base[2] | {"HIGHLIGHTED": "1"})
            self.assertNotIn("HIGHLIGHTED", base[2])

    def test_uses_the_generated_rust_file(self):
        calls = []
        real = wl.rust_dataset
        wl.rust_dataset = lambda data, size: calls.append(size) or "x.rs"
        try:
            for name in ("type-4mb-rs", "type-4mb-rs-highlighted"):
                self.assertEqual(wl.dataset_for(name, None, 4), "x.rs")
        finally:
            wl.rust_dataset = real
        self.assertEqual(calls, [4, 4])

    def test_without_limits_it_is_reported_and_never_fails(self):
        runs = [{"ui_ms_p95": 900.0, "peak_rss_mib": 9000.0, "highlighted_ms": 1500.0,
                 "inserted": 100, "list_open_steps": 55}] * 3
        w = {"summary": wl.summarize(runs), "runs": runs,
             "env": {"STEPS": "100", "TEXT": "x", "HIGHLIGHTED": "1"}}
        res = {"workloads": {"type-4mb-rs-highlighted": w}}
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            failed = wl.check(res, {"workloads": {"type-4mb-rs": {"peak_rss_mib": 260}}})
        self.assertEqual(failed, [])
        self.assertIn("peak_rss_mib", out.getvalue())
        self.assertIn("highlighted_ms", out.getvalue())
        self.assertIn("no budget", out.getvalue())
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, {}, measure, 4)
        self.assertEqual(calls, [])

    def test_without_limits_a_run_that_measured_nothing_still_fails(self):
        for bad in ({"inserted": 0, "list_open_steps": 55},
                    {"inserted": 100, "list_open_steps": 0}):
            runs = [dict({"ui_ms_p95": 1.0, "peak_rss_mib": 300.0}, **bad)] * 3
            w = {"summary": wl.summarize(runs), "runs": runs,
                 "env": {"STEPS": "100", "TEXT": "x", "HIGHLIGHTED": "1"}}
            res = {"workloads": {"type-4mb-rs-highlighted": w}}
            failed = quiet(wl.check, res, {"workloads": {"type-4mb-rs": {"peak_rss_mib": 260}}})
            self.assertTrue(failed, bad)


if __name__ == "__main__":
    unittest.main()
