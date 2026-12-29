"""Data-safety regression for the Linux screenshot capture scratch folder."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).parent / "screenshots" / "shoot-linux.sh"


class ShootLinuxTests(unittest.TestCase):
    def test_existing_run_is_preserved_and_private_scratch_is_cleaned(self):
        with tempfile.TemporaryDirectory() as temporary:
            base = Path(temporary)
            root = base / "shots"
            scene = root / "scenes" / "01-editor"
            (scene / "config").mkdir(parents=True)
            (scene / "config" / "settings").write_text("theme=dark\n")
            (scene / "state" / "recovery").mkdir(parents=True)
            outside = base / "outside"
            outside.mkdir()
            (outside / "keep").write_text("user data")

            bin_dir = base / "bin"
            bin_dir.mkdir()
            (bin_dir / "xsetroot").write_text(
                '#!/bin/sh\nprintf "%s\\n" "$TEXT3_CONFIG_DIR" > "$CAPTURE_CONFIG"\n'
                'cat "$TEXT3_CONFIG_DIR/settings" > "$CAPTURE_SETTINGS"\n'
            )
            (bin_dir / "mutter").write_text("#!/bin/sh\nexit 0\n")
            (bin_dir / "sleep").write_text("#!/bin/sh\nexit 3\n")
            for name in ("xsetroot", "mutter", "sleep"):
                (bin_dir / name).chmod(0o755)

            for linked in (False, True):
                with self.subTest(linked=linked):
                    run = root / "run"
                    if linked:
                        run.symlink_to(outside, target_is_directory=True)
                    else:
                        run.mkdir()
                        (run / "keep").write_text("user data")
                    capture = base / "captured-config"
                    settings = base / "captured-settings"
                    env = dict(os.environ, T3_INNER="1", TMPDIR=str(base),
                               CAPTURE_CONFIG=str(capture), CAPTURE_SETTINGS=str(settings),
                               PATH=str(bin_dir) + os.pathsep + os.environ["PATH"])
                    result = subprocess.run(
                        ["bash", str(SCRIPT), "/unused/editor", str(root), "01-editor"],
                        env=env, capture_output=True, text=True, timeout=10,
                    )
                    self.assertEqual(result.returncode, 3, result.stderr)
                    config = Path(capture.read_text().strip())
                    self.assertEqual(settings.read_text(), "theme=dark\n")
                    self.assertEqual(config.parent.parent.parent, base)
                    self.assertTrue(config.parent.parent.name.startswith("text3-shot."))
                    self.assertFalse(config.parent.parent.exists(), "scratch was not cleaned")
                    self.assertEqual((run / "keep").read_text(), "user data")
                    if linked:
                        self.assertTrue(run.is_symlink())
                        run.unlink()
                    else:
                        (run / "keep").unlink()
                        run.rmdir()


if __name__ == "__main__":
    unittest.main()
