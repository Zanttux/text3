#!/usr/bin/env python3
"""Tests of the hdiutil retries in package.py (#513): python3 -m unittest
discover -s scripts -p 'test_*.py'. A fake `hdiutil` and `sync` on PATH
stand in for the real ones; nothing is built, mounted or slept."""

import os
import plistlib
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import package  # noqa: E402

# Logs each call as one line; `convert` and `attach` fail FAKE_FAILS times
# ("Resource temporarily unavailable") and convert leaves a partial file.
# `info -plist` call n lists FAKE_IMAGE at /dev/disk<FAKE_DISKS[n]> (the
# last entry repeats; empty means not attached) and notes it in .listed.
FAKE_HDIUTIL = r'''
import os, plistlib, sys
args = sys.argv[1:]
log = os.environ["FAKE_LOG"]
def note(line):
    with open(log, "a") as f:
        f.write(line + "\n")
out = args[args.index("-o") + 1] if "-o" in args else None
note(" ".join(args) + (" out-exists=%d" % os.path.exists(out) if out else ""))
if args == ["info", "-plist"]:
    seq = os.environ.get("FAKE_DISKS", "9").split(",")
    state = log + ".plist"
    n = int(open(state).read()) if os.path.exists(state) else 0
    open(state, "w").write(str(n + 1))
    disk = seq[min(n, len(seq) - 1)]
    with open(log + ".listed", "a") as f:
        f.write(("/dev/disk" + disk if disk else "-") + "\n")
    images = [{"image-path": "/elsewhere/other.dmg", "system-entities": [
        {"dev-entry": "/dev/disk8"}]}]
    if disk:
        d = int(disk)
        images.insert(0, {"image-path": os.environ["FAKE_IMAGE"], "system-entities": [
            {"dev-entry": "/dev/disk%d" % d}, {"dev-entry": "/dev/disk%ds1" % d},
            {"dev-entry": "/dev/disk%d" % (d + 1)}, {"dev-entry": "/dev/disk%ds1" % (d + 1)}]})
    sys.stdout.buffer.write(plistlib.dumps({"images": images}))
    sys.exit(0)
if args == ["info"]:
    print("fake hdiutil info")
    sys.exit(0)
if args[0] in ("convert", "attach"):
    state = log + ".count"
    n = int(open(state).read()) if os.path.exists(state) else 0
    open(state, "w").write(str(n + 1))
    if n < int(os.environ.get("FAKE_FAILS", "0")):
        if out:
            open(out, "w").write("partial")
        sys.stderr.write("hdiutil: %s failed - Resource temporarily unavailable\n" % args[0])
        sys.exit(1)
    if out:
        open(out, "w").write("image")
    if args[0] == "attach":
        print("/dev/disk9          \tGUID_partition_scheme")
        print("/dev/disk9s1        \tApple_HFS\t/Volumes/Text3")
'''

FAKE_SYNC = r'''
import os
with open(os.environ["FAKE_LOG"], "a") as f:
    f.write("sync\n")
'''


@unittest.skipIf(os.name == "nt", "the fake commands are POSIX scripts")
class HdiutilRetryTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        d = self.tmp.name
        bin_dir = os.path.join(d, "bin")
        os.mkdir(bin_dir)
        for name, body in (("hdiutil", FAKE_HDIUTIL), ("sync", FAKE_SYNC)):
            path = os.path.join(bin_dir, name)
            with open(path, "w") as f:
                f.write("#!" + sys.executable + "\n" + body)
            os.chmod(path, 0o755)
        self.log = os.path.join(d, "calls.log")
        self.rw = os.path.join(d, "Text3-rw.dmg")
        self.dmg = os.path.join(d, "Text3.dmg")
        with open(self.rw, "w") as f:
            f.write("rw image")
        self.env = {
            "PATH": bin_dir + os.pathsep + os.environ.get("PATH", ""),
            "FAKE_LOG": self.log,
            "FAKE_IMAGE": self.rw,
        }
        self.sleeps = []
        patches = [
            mock.patch.dict(os.environ, self.env),
            mock.patch.object(package, "pause", self.sleeps.append),
            # Keep the retry notes and `hdiutil info` out of the test output.
            mock.patch.object(sys, "stderr", open(os.devnull, "w")),
        ]
        for p in patches:
            p.start()
            self.addCleanup(p.stop)
        self.addCleanup(sys.stderr.close)

    def calls(self):
        with open(self.log) as f:
            return f.read().splitlines()

    def convert(self, fails):
        os.environ["FAKE_FAILS"] = str(fails)
        package.hdiutil(
            "convert", self.rw, "-format", "ULMO", "-o", self.dmg, "-ov",
            images=(self.rw, self.dmg), outputs=(self.dmg,),
        )

    def test_backoff_schedule(self):
        self.assertEqual(package.RETRY_DELAYS, (5, 15, 30, 60))
        self.convert(fails=2)
        self.assertEqual(self.sleeps, [5, 15])
        converts = [c for c in self.calls() if c.startswith("convert")]
        self.assertEqual(len(converts), 3)

    def test_gives_up_after_five_tries(self):
        with self.assertRaises(subprocess.CalledProcessError):
            self.convert(fails=99)
        self.assertEqual(self.sleeps, [5, 15, 30, 60])
        converts = [c for c in self.calls() if c.startswith("convert")]
        self.assertEqual(len(converts), 5)
        # No partial image is left behind after the last failure either.
        self.assertFalse(os.path.exists(self.dmg))

    def test_cleanup_between_tries(self):
        self.convert(fails=1)
        calls = self.calls()
        first, second = [i for i, c in enumerate(calls) if c.startswith("convert")]
        between = calls[first + 1:second]
        self.assertEqual(
            between,
            ["info", "sync", "info -plist", "detach /dev/disk9 -force"],
        )
        # The partial output was removed before the second try; the input
        # image and other people's images are left alone.
        self.assertTrue(calls[second].endswith("out-exists=0"))
        self.assertTrue(os.path.exists(self.rw))
        self.assertFalse(any("disk8" in c for c in calls))
        with open(self.dmg) as f:
            self.assertEqual(f.read(), "image")

    def test_no_cleanup_on_success(self):
        self.convert(fails=0)
        self.assertEqual(len(self.calls()), 1)
        self.assertEqual(self.sleeps, [])

    def test_attach_returns_output_after_retry(self):
        os.environ["FAKE_FAILS"] = "1"
        out = package.hdiutil(
            "attach", "-readwrite", "-noverify", "-noautoopen", self.rw,
            images=(self.rw,), capture=True,
        )
        self.assertEqual(out.split()[0], "/dev/disk9")
        self.assertEqual(self.sleeps, [5])

    def detaches_follow_lookups(self):
        """Every detach names the disk the latest `info -plist` listed for
        our image; returns the detach lines."""
        with open(self.log + ".listed") as f:
            listed = f.read().splitlines()
        lookups, detaches = 0, []
        for call in self.calls():
            if call == "info -plist":
                lookups += 1
            elif call.startswith("detach"):
                self.assertGreater(lookups, 0, call)
                self.assertEqual(call.split()[1], listed[lookups - 1], call)
                detaches.append(call)
        return detaches

    def test_detach_stops_once_gone(self):
        os.environ["FAKE_DISKS"] = "9,"
        package.detach_image(self.rw)
        self.assertEqual(self.detaches_follow_lookups(), ["detach /dev/disk9 -quiet"])
        self.assertEqual(self.sleeps, [])

    def test_detach_never_reuses_a_stale_disk_number(self):
        # Still attached, but listed at another disk after the first try.
        os.environ["FAKE_DISKS"] = "9,11"
        package.detach_image(self.rw)
        detaches = self.detaches_follow_lookups()
        self.assertEqual(detaches[0], "detach /dev/disk9 -quiet")
        self.assertEqual(detaches[1:-1], ["detach /dev/disk11 -quiet"] * 4)
        self.assertEqual(detaches[-1], "detach /dev/disk11 -force")
        self.assertEqual(self.sleeps, [5, 15, 30, 60])

    def test_detach_when_not_attached(self):
        os.environ["FAKE_DISKS"] = ""
        package.detach_image(self.rw)
        self.assertEqual(self.detaches_follow_lookups(), [])

    def test_cleanup_survives_timeouts(self):
        real_run = subprocess.run

        def run(cmd, *args, **kwargs):
            if cmd[0] == "hdiutil":
                self.assertEqual(kwargs.get("timeout"), 60)
                raise subprocess.TimeoutExpired(cmd, 60)
            return real_run(cmd, *args, **kwargs)
        with open(self.dmg, "w") as f:
            f.write("partial")
        with mock.patch.object(package.subprocess, "run", run):
            package.hdiutil_cleanup(images=(self.rw,), outputs=(self.dmg,))
        self.assertEqual(self.calls(), ["sync"])
        self.assertFalse(os.path.exists(self.dmg))

    def test_mounts_of_our_images_only(self):
        devices = package.hdiutil_mounts([self.rw])
        self.assertEqual(devices, ["/dev/disk9"])
        self.assertEqual(package.hdiutil_mounts([self.dmg]), [])


# A fake `diskutil` (#515): logs each call; `image attach` prints a plist
# naming /dev/disk12, failing FAKE_FAILS times first; `image create from`
# writes the destination; `eject` succeeds.
FAKE_DISKUTIL = r'''
import os, plistlib, sys
args = sys.argv[1:]
with open(os.environ["FAKE_LOG"], "a") as f:
    f.write("diskutil " + " ".join(args) + "\n")
if args[:3] == ["image", "create", "from"] and "--help" in args:
    print("formats: ULFO ULMO UDZO")
    sys.exit(0)
if args[:2] == ["image", "attach"]:
    state = os.environ["FAKE_LOG"] + ".count"
    n = int(open(state).read()) if os.path.exists(state) else 0
    open(state, "w").write(str(n + 1))
    if n < int(os.environ.get("FAKE_FAILS", "0")):
        sys.stderr.write("Resource temporarily unavailable\n")
        sys.exit(1)
    sys.stdout.buffer.write(plistlib.dumps({"system-entities": [
        {"dev-entry": "disk12", "content-hint": "GUID_partition_scheme"},
        {"dev-entry": "disk12s1"}, {"dev-entry": "disk13"},
        {"dev-entry": "disk13s1", "mount-point": "/Volumes/Text3"}]}))
    sys.exit(0)
if args[:3] == ["image", "create", "from"]:
    open(args[-1], "w").write("image")
'''


@unittest.skipIf(os.name == "nt", "the fake commands are POSIX scripts")
class DiskutilTest(unittest.TestCase):
    """The DMG made with `diskutil image` where it exists (#515)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        d = self.tmp.name
        bin_dir = os.path.join(d, "bin")
        os.mkdir(bin_dir)
        for name, body in (("diskutil", FAKE_DISKUTIL), ("sync", FAKE_SYNC)):
            path = os.path.join(bin_dir, name)
            with open(path, "w") as f:
                f.write("#!" + sys.executable + "\n" + body)
            os.chmod(path, 0o755)
        self.log = os.path.join(d, "calls.log")
        self.sleeps = []
        patches = [
            mock.patch.dict(os.environ, {
                "PATH": bin_dir + os.pathsep + os.environ.get("PATH", ""),
                "FAKE_LOG": self.log,
            }),
            mock.patch.object(package, "pause", self.sleeps.append),
            mock.patch.object(package, "ATTACHED", []),
            mock.patch.object(sys, "stderr", open(os.devnull, "w")),
        ]
        for p in patches:
            p.start()
            self.addCleanup(p.stop)
        self.addCleanup(sys.stderr.close)

    def calls(self):
        with open(self.log) as f:
            return f.read().splitlines()

    def test_found_where_it_exists_and_chosen_by_the_variable(self):
        os.environ.pop("TEXT3_DMG_TOOL", None)
        self.assertTrue(package.use_diskutil())
        os.environ["TEXT3_DMG_TOOL"] = "hdiutil"
        self.assertFalse(package.use_diskutil())
        os.environ["TEXT3_DMG_TOOL"] = "diskutil"
        self.assertTrue(package.use_diskutil())

    def test_older_macos_keeps_hdiutil(self):
        os.environ.pop("TEXT3_DMG_TOOL", None)
        failed = subprocess.CompletedProcess([], 1, stdout=b"", stderr=b"Unknown verb")
        with mock.patch.object(package, "run_quietly", return_value=failed):
            self.assertFalse(package.use_diskutil())
        with mock.patch.object(package, "run_quietly", return_value=None):
            self.assertFalse(package.use_diskutil())

    def test_attach_retries_and_eject_names_the_whole_disk(self):
        os.environ["FAKE_FAILS"] = "1"
        device = package.diskutil_attach("/x/rw.dmg")
        self.assertEqual(device, "/dev/disk12")
        self.assertEqual(self.sleeps, [5])
        self.assertEqual(package.ATTACHED, ["/dev/disk12"])
        package.diskutil_eject(device)
        self.assertEqual(package.ATTACHED, [])
        self.assertEqual(self.calls()[-1], "diskutil eject /dev/disk12")

    def test_failed_create_leaves_no_partial_output(self):
        out = os.path.join(self.tmp.name, "out.dmg")
        with open(out, "w") as f:
            f.write("partial")
        package.diskutil_cleanup(outputs=(out,))
        self.assertFalse(os.path.exists(out))
        self.assertEqual(self.calls(), ["sync"])

    def test_attached_disk_parse(self):
        self.assertIsNone(package.attached_disk(b"not a plist"))
        self.assertIsNone(package.attached_disk(plistlib.dumps({})))
        data = plistlib.dumps({"system-entities": [{"dev-entry": "/dev/disk4s1"},
                                                   {"dev-entry": "/dev/disk4"}]})
        self.assertEqual(package.attached_disk(data), "/dev/disk4")


class MountsParseTest(unittest.TestCase):
    def test_bad_plist_means_no_mounts(self):
        done = subprocess.CompletedProcess([], 0, stdout=b"not a plist")
        with mock.patch.object(package.subprocess, "run", return_value=done):
            self.assertEqual(package.hdiutil_mounts(["/x.dmg"]), [])

    def test_plist_shape(self):
        data = plistlib.dumps({"images": [{"image-path": "/a/x.dmg"}]})
        done = subprocess.CompletedProcess([], 0, stdout=data)
        with mock.patch.object(package.subprocess, "run", return_value=done):
            self.assertEqual(package.hdiutil_mounts(["/a/x.dmg"]), [])


if __name__ == "__main__":
    unittest.main()
