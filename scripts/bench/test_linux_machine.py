#!/usr/bin/env python3
"""Tests of linux_machine.py (#1215): python3 -m unittest discover -s
scripts/bench -p 'test_*.py'. Command output is made up; nothing runs."""

import argparse
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

try:
    import linux_machine as lm
except ImportError:  # no fcntl on Windows; the script is Linux only
    lm = None

X86_LSPCI = """00:02.0 VGA compatible controller [0300]: Intel Corporation UHD Graphics 630 [8086:3e92]
\tSubsystem: Dell Device [1028:085c]
\tKernel driver in use: i915
01:00.0 Ethernet controller [0200]: Intel Corporation I219-LM
\tKernel driver in use: e1000e
"""
BMC_LSPCI = """03:00.0 VGA compatible controller [0300]: ASPEED Technology, Inc. ASPEED Graphics Family
\tKernel driver in use: ast
"""
NOBLE = {"ID": "ubuntu", "VERSION_ID": "24.04"}
JAMMY = {"ID": "ubuntu", "VERSION_ID": "22.04"}


@unittest.skipIf(lm is None, "Linux script")
class Machine(unittest.TestCase):
    def test_gpu_and_no_gpu_on_x86_and_arm(self):
        self.assertTrue(lm.graphics(X86_LSPCI, ["i915"])[1])
        self.assertIn("  driver: i915", lm.graphics(X86_LSPCI, [])[0])
        self.assertNotIn("e1000e", "".join(lm.graphics(X86_LSPCI, [])[0]))
        self.assertFalse(lm.graphics(BMC_LSPCI, ["ast"])[1])  # a server's BMC
        self.assertTrue(lm.graphics("", ["v3d", "vc4"])[1])  # ARM board, no PCI
        self.assertFalse(lm.graphics("", [])[1])

    def test_renderer(self):
        out = "OpenGL vendor string: Mesa\nOpenGL renderer string: llvmpipe (LLVM 20.1, 128 bits)\n"
        self.assertTrue(lm.software_renderer(lm.gl_renderer(out)))
        self.assertFalse(lm.software_renderer("Mesa Intel(R) UHD Graphics 630"))
        self.assertIsNone(lm.gl_renderer("Error: unable to open display"))

    def test_supported_versions_and_processors(self):
        self.assertTrue(lm.support(NOBLE, "x86_64")[0])
        self.assertTrue(lm.support(JAMMY, "aarch64")[0])
        self.assertIn("older than 22.04", lm.support({"ID": "ubuntu", "VERSION_ID": "20.04"}, "x86_64")[1])
        self.assertFalse(lm.support(NOBLE, "armv7l")[0])
        self.assertFalse(lm.support({"ID": "debian", "VERSION_ID": "13"}, "x86_64")[0])
        self.assertEqual(lm.os_release('ID=ubuntu\nVERSION_ID="24.04"\n'), NOBLE)


@unittest.skipIf(lm is None, "Linux script")
class Packages(unittest.TestCase):
    def test_installed(self):
        out = "git install ok installed\ngedit deinstall ok config-files\nlibx11-6:arm64 install ok installed\n"
        self.assertEqual(lm.installed(out), {"git", "libx11-6"})

    def test_missing_on_a_bare_server(self):
        need, editors, vendor, line, notes = lm.missing_packages(set(), "24.04", False, False)
        self.assertTrue(line.startswith("sudo apt-get install -y --no-install-recommends "))
        for name in ("rustup", "libgtk-3-0t64", "xvfb", "python3-xlib", "gedit", "kate"):
            self.assertIn(name, line.split())
        self.assertNotIn("xserver-xorg", line)  # no GPU
        self.assertNotIn("code", line.split())  # not in Ubuntu's archive
        self.assertEqual(vendor, ["sublime-text", "code"])
        self.assertEqual(notes, [])

    def test_older_ubuntu_with_gpu(self):
        _, _, _, line, notes = lm.missing_packages(set(), "22.04", True, False)
        self.assertIn("libgtk-3-0", line.split())
        self.assertNotIn("dbus-daemon", line.split())  # part of dbus there
        self.assertIn("xserver-xorg", line.split())
        self.assertNotIn("rustup", line.split())
        self.assertIn("rustup.rs", notes[0])

    def test_nothing_missing(self):
        need, editors = lm.wanted("24.04", False)
        have = set(need) | set(editors) | set(lm.VENDOR)
        self.assertEqual(lm.missing_packages(have, "24.04", False, True), ([], [], [], None, []))


@unittest.skipIf(lm is None, "Linux script")
class Scrub(unittest.TestCase):
    def test_identifying_data_is_removed(self):
        text = ("bigbox mika /home/mika/text3 192.168.1.20 fe80::a1b2:3%eth0 aa:bb:cc:dd:ee:ff\n"
                "2001:db8:0:0:0:0:0:1 1b4e28ba-2fa1-11d2-883f-0016d3cca427\nSerial Number: X9Z\n")
        out = lm.scrub(text, "bigbox", "mika", "/home/mika")
        for secret in ("bigbox", "mika", "192.168", "fe80", "aa:bb", "2001:db8", "1b4e28ba", "X9Z"):
            self.assertNotIn(secret, out)

    def test_results_stay_as_they_were(self):
        text = "Text³ 0.2.7 text3 ubuntu 46.3-0ubuntu2 text3_core::add 12:34:56 6.8.0-147-generic"
        self.assertEqual(lm.scrub(text, "ubuntu", "text3", "/home/text3x"), text)


@unittest.skipIf(lm is None, "Linux script")
class Info(unittest.TestCase):
    def test_running_programs_are_not_in_the_published_files(self):
        def fake(cmd, **kw):
            return "COMMAND %CPU RSS\nprivate-program 9.0 1\n" if cmd[0] == "ps" else ""

        with tempfile.TemporaryDirectory() as temp, \
                mock.patch.object(lm, "out_of", fake), \
                mock.patch.object(lm, "facts", lambda: (NOBLE, "x86_64", [], False)), \
                mock.patch("builtins.print"):
            out = Path(temp)
            lm.info(out, None)
            self.assertIn("private-program", (out / "processes.txt").read_text())
            lm.summary(out, None)
            published = [p.read_text() for p in (out / "publish").rglob("*") if p.is_file()]
            self.assertGreaterEqual(len(published), 3)
            self.assertNotIn("private-program", "".join(published))


@unittest.skipIf(lm is None, "Linux script")
class CiSteps(unittest.TestCase):
    workflow = lm.read(lm.REPO / ".github" / "workflows" / "ci.yml")

    def test_every_step_is_still_there_and_needs_no_root(self):
        for name in lm.CI_STEPS:
            script, cwd = lm.ci_step(self.workflow, name)
            self.assertNotIn("apt-get", script, name)
            self.assertEqual("sudo" in script, "disk-full" in name, name)
            self.assertTrue((lm.REPO / cwd).is_dir(), name)

    def test_whole_blocks(self):
        script, _ = lm.ci_step(self.workflow, "Wayland window export and hide (headless weston and mutter)")
        self.assertIn("weston --backend=headless", script)
        self.assertIn("mutter --headless", script)
        self.assertEqual(lm.ci_step(self.workflow, "example extension code")[1],
                         "examples/extension-code/sql-format")
        with self.assertRaises(KeyError):
            lm.ci_step(self.workflow, "no such step")


def result(after, failed=0, app="Text³"):
    return {"workloads": {"start": {app: {"summary": {"runs": 3, "failed": failed}}}},
            "load": {"start": {"before": [1.0, 1, 1], "after": [after, 1, 1]}}}


@unittest.skipIf(lm is None, "Linux script")
class Results(unittest.TestCase):
    def test_load_rule(self):
        self.assertIsNone(lm.load_verdict(result(9.9), "start"))
        self.assertIn("load 10", lm.load_verdict(result(10.0), "start"))
        self.assertEqual(lm.load_verdict({}, "start"), "no result for the workload")

    def test_a_program_is_not_compared_with_itself(self):
        with tempfile.TemporaryDirectory() as temp, mock.patch("builtins.print"):
            out = Path(temp)
            for name, data in (("a", b"1"), ("b", b"1"), ("c", b"2")):
                (out / name).write_bytes(data)
            step = lm.Step(out, "measure")
            self.assertFalse(lm.differ(step, out / "a", out / "b"))
            self.assertTrue(step.failed())
            self.assertTrue(lm.differ(lm.Step(out, "measure"), out / "a", out / "c"))

    def test_failed_runs(self):
        self.assertEqual(lm.failures(result(1, 2)), (["start Text³ 2/3"], []))
        self.assertEqual(lm.failures(result(1, 1, "gedit")), ([], ["start gedit 1/3"]))

    def test_nothing_skipped_or_unfinished_reads_as_passed(self):
        item = lambda status: {"name": status, "status": status, "reason": "why", "log": None}
        text = lm.summarize({"info": [item("passed")], "test": [item("skipped"), item("running")],
                             "package": [item("failed")]}, ["measure/x/start.json"])
        self.assertIn("- SKIPPED skipped: why", text)
        self.assertIn("- DID NOT FINISH running", text)
        self.assertIn("## measure\n- NOT RUN", text)
        self.assertEqual(text.count("- PASSED"), 1)
        self.assertIn("1 passed, 1 failed, 1 skipped, 2 not run, 1 did not finish", text)

    def test_a_step_is_recorded_before_it_ends(self):
        with tempfile.TemporaryDirectory() as tmp:
            step = lm.Step(Path(tmp), "test")
            step.add("long", "running")
            saved = json.loads((Path(tmp) / "status" / "test.json").read_text(encoding="utf-8"))
            self.assertEqual(saved[0]["status"], "running")

    def test_manifest_is_one_compose_reads(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "comparison").mkdir()
            (base / "comparison" / "start.json").write_text('{"skipped": ["Kate"]}')
            (base / "host-load.log").write_text("1 { 0.1 0.1 0.1 }\n")
            (base / "comparison" / "type.partial.json").write_text("{}")
            lm.manifest(base, "software")
            self.assertEqual(lm.not_installed(base / "comparison"), ["Kate"])
            self.assertTrue((base / "comparison" / "host-load.log").is_file())
            m = json.loads((base / "comparison" / "manifest.json").read_text())
        self.assertEqual(m["parts"], ["start.json"])
        self.assertEqual(sorted(m), ["host_load", "out", "parts", "reading"])

    def test_a_loaded_run_is_set_aside_and_a_counted_one_not_repeated(self):
        loads = [12.0, 2.0]

        def fake_run(step, name, cmd, **kw):
            partial = Path(cmd[cmd.index("--json") + 1])
            partial.write_text(json.dumps(result(loads.pop(0))), encoding="utf-8")
            step.add(name, "passed")
            return True

        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(lm.Step, "run", fake_run), \
                mock.patch.object(lm, "wait_for_load", return_value=True), \
                mock.patch.object(lm, "on_display", lambda display, cmd: (cmd, {})):
            folder, seen = Path(tmp) / "comparison", []
            for _ in range(3):
                step = lm.Step(Path(tmp), "measure")
                lm.series(step, folder, "software", None, "comparison", ["start"], [],
                          argparse.Namespace(runs=None))
                seen.append(step.items[-1])
            self.assertEqual([x["status"] for x in seen], ["failed", "passed", "passed"])
            self.assertIn("set aside", seen[0]["reason"])
            self.assertIn("not repeated", seen[2]["reason"])
            self.assertEqual(len(list((folder / "set-aside").iterdir())), 1)
            self.assertEqual(loads, [])


if __name__ == "__main__":
    unittest.main()
