"""Regression tests for Package runner toolchain installation (#1216)."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import install_toolchain
from test_package_workflow import jobs


class ToolchainInstallTests(unittest.TestCase):
    def test_windows_uses_runner_cargo_home_not_checkout_or_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cargo_home = root / "runner" / ".cargo"
            checkout = root / "checkout"
            checkout.mkdir()
            (checkout / "rustup.exe").touch()
            with patch.dict(os.environ, {"CARGO_HOME": str(cargo_home), "PATH": str(checkout)}), \
                 patch("install_toolchain.sys.platform", "win32"), \
                 patch("install_toolchain.subprocess.run") as run:
                run.return_value = subprocess.CompletedProcess([], 0)
                self.assertEqual(install_toolchain.install(), 0)

            run.assert_called_once_with(
                [str(cargo_home / "bin" / "rustup.exe"), "toolchain", "install"],
                check=False,
            )

    def test_default_cargo_home_is_absolute(self):
        with tempfile.TemporaryDirectory() as tmp:
            with patch.dict(os.environ, {}, clear=True), \
                 patch("install_toolchain.Path.home", return_value=Path(tmp)), \
                 patch("install_toolchain.sys.platform", "win32"):
                self.assertEqual(
                    install_toolchain.rustup_path(), Path(tmp) / ".cargo" / "bin" / "rustup.exe"
                )

    def test_relative_cargo_home_is_rejected(self):
        with patch.dict(os.environ, {"CARGO_HOME": ".cargo"}):
            with self.assertRaisesRegex(ValueError, "absolute path"):
                install_toolchain.rustup_path()

    @patch("install_toolchain.time.sleep")
    @patch("install_toolchain.subprocess.run")
    def test_temporary_failure_retries_then_succeeds(self, run, sleep):
        run.side_effect = [subprocess.CompletedProcess([], 1), subprocess.CompletedProcess([], 0)]

        self.assertEqual(install_toolchain.install(), 0)
        self.assertEqual(run.call_count, 2)
        sleep.assert_called_once_with(5)

    @patch("install_toolchain.time.sleep")
    @patch("install_toolchain.subprocess.run")
    def test_repeated_failure_stays_failed(self, run, sleep):
        run.return_value = subprocess.CompletedProcess([], 1)

        self.assertEqual(install_toolchain.install(), 1)
        self.assertEqual(run.call_count, 3)
        self.assertEqual([call.args[0] for call in sleep.call_args_list], [5, 15])

    def test_every_package_build_uses_retry(self):
        for job in ("deny", "package", "package-msix", "build-macos-signed", "build-mas"):
            with self.subTest(job=job):
                self.assertIn("scripts/install_toolchain.py", jobs()[job])


if __name__ == "__main__":
    unittest.main()
