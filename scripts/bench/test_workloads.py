#!/usr/bin/env python3
"""Tests of the budget rule in workloads.py (#397): python3 -m unittest
discover -s scripts/bench -p 'test_*.py'. No app is started."""

import contextlib
import io
import unittest

import workloads as wl


def result(name, values, metric="find_ms"):
    runs = [{metric: v} for v in values]
    return {"workloads": {name: {"summary": wl.summarize(runs), "runs": runs}}}


def fake_measure(values, metric="find_ms"):
    calls = []

    def measure(name, count, label):
        calls.append((name, count, label))
        return [{metric: v} for v in values[:count]], None
    return measure, calls


def quiet(fn, *args):
    with contextlib.redirect_stdout(io.StringIO()):
        return fn(*args)


class BudgetRule(unittest.TestCase):
    table = {"find-50mb": {"find_ms": 450}}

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
        self.assertEqual(quiet(wl.check, res, {"workloads": self.table}), [])

    def test_real_slowdown_still_fails(self):
        # Every run slower: the confirmation runs are over budget too.
        res = result("find-50mb", [900.0, 950.0, 870.0])
        measure, _ = fake_measure([910.0, 880.0, 940.0, 905.0])
        quiet(wl.confirm, res, self.table, measure, 4)
        failed = quiet(wl.check, res, {"workloads": self.table})
        self.assertEqual(len(failed), 1)
        self.assertIn("find_ms", failed[0])

    def test_within_budget_is_not_measured_again(self):
        res = result("find-50mb", [100.0, 1160.0, 120.0])
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, self.table, measure, 4)
        self.assertEqual(calls, [])
        self.assertNotIn("confirmed", res["workloads"]["find-50mb"])

    def test_no_input_fails_without_confirmation(self):
        # #311: idle frames are a broken run, not noise.
        table = {"type-50mb": {"ui_ms_p95": 16}}
        runs = [{"ui_ms_p95": 30.0, "inserted": 0} for _ in range(3)]
        res = {"workloads": {"type-50mb": {"summary": wl.summarize(runs), "runs": runs}}}
        measure, calls = fake_measure([])
        quiet(wl.confirm, res, table, measure, 4)
        self.assertEqual(calls, [])
        self.assertEqual(len(quiet(wl.check, res, {"workloads": table})), 2)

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


if __name__ == "__main__":
    unittest.main()
