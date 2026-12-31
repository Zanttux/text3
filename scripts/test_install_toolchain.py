"""Regression tests for transient Package runner toolchain failures (#1216)."""

import subprocess
import unittest
from unittest.mock import patch

import install_toolchain
from test_package_workflow import jobs


class ToolchainInstallTests(unittest.TestCase):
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
