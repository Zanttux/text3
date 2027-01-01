#!/usr/bin/env python3
"""Linux package modes stay fixed even when the builder uses umask 002 (#1271)."""

import os
import stat
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import package  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]


def modes(root):
    return {
        path.relative_to(root).as_posix(): (stat.S_IMODE(path.stat().st_mode), path.is_dir())
        for path in root.rglob("*")
    }


@unittest.skipIf(os.name == "nt", "Linux packages have Unix modes")
class LinuxModes(unittest.TestCase):
    def test_deb_tree_modes(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp, "repo")
            (repo / "target/release").mkdir(parents=True)
            program = repo / "target/release/text3"
            program.write_text("program")
            program.chmod(0o775)
            for name in ("packaging", "assets", "LICENSE"):
                (repo / name).symlink_to(ROOT / name)
            seen = {}

            def build(*cmd):
                self.assertEqual(cmd[0], "dpkg-deb")
                seen.update(modes(Path(cmd[-2])))

            old_umask = os.umask(0o002)
            try:
                with mock.patch.object(package, "ROOT", str(repo)), \
                        mock.patch.object(package, "run", build), \
                        mock.patch.object(package.shutil, "which", return_value=None):
                    package.linux_deb("1.2.3", "x86_64", tmp, str(ROOT / "LICENSE"))
            finally:
                os.umask(old_umask)

            self.assertEqual(seen["usr/bin/text3"], (0o755, False))
            self.assertEqual(seen["DEBIAN/control"], (0o644, False))
            self.assertEqual(seen["usr/share/text3/fonts/FiraCode-Regular.ttf"], (0o644, False))
            for path, (mode, is_dir) in seen.items():
                self.assertEqual(mode, 0o755 if is_dir or path == "usr/bin/text3" else 0o644, path)

    def test_portable_tar_modes(self):
        with tempfile.TemporaryDirectory() as tmp:
            stage = Path(tmp, "stage")
            old_umask = os.umask(0o002)
            try:
                (stage / "fonts").mkdir(parents=True)
                for name in ("text3", "fonts/A.ttf", "text3-portable"):
                    (stage / name).write_text(name)
                (stage / "text3").chmod(0o775)
            finally:
                os.umask(old_umask)
            archive = Path(tmp, "portable.tar.xz")
            package.linux_archive(str(stage), str(archive), "text3-portable")
            with tarfile.open(archive, "r:xz") as tf:
                for entry in tf:
                    expected = 0o755 if entry.isdir() or entry.name == "text3-portable/text3" else 0o644
                    self.assertEqual(entry.mode, expected, entry.name)


if __name__ == "__main__":
    unittest.main()
