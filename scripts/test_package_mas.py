"""The Mac App Store package carries the license texts (scripts/package-mas.sh).
Apple's tools are stand-ins; nothing is built or signed."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("package-mas.sh")

TOOLS = {
    # What the bundle holds when it is sealed: the real call signs it.
    "codesign": 'case "$*" in *--entitlements\\ target*) ls "target/mas/Text³.app/Contents/Resources" >sealed ;; esac\n'
    "echo com.apple.security.app-sandbox\n",
    "launchctl": "echo '\"CFBundleIdentifier\" = \"io.github.zanttux.text3\"'\n",
    "plutil": "",
    "productbuild": "",
    "pkgutil": "",
}


@unittest.skipIf(os.name == "nt", "a shell script for macOS")
class PackageMasTests(unittest.TestCase):
    def test_license_texts_are_in_the_app_before_it_is_signed(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            for folder in ("scripts", "bin", "packaging/macos"):
                (root / folder).mkdir(parents=True)
            shutil.copy2(SCRIPT, root / "scripts")
            (root / "scripts/macos-bundle.sh").write_text(
                'app="target/release/Text³.app/Contents"\nmkdir -p "$app/MacOS" "$app/Resources"\n',
                encoding="utf-8",
            )
            (root / "scripts/check-mas-api.py").write_text("")
            (root / "scripts/third-party-notices.py").write_text(
                "import sys\nopen(sys.argv[1], 'w').write(' '.join(sys.argv[2:]))\n"
            )
            (root / "Cargo.toml").write_text('version = "1.2.3"\n')
            (root / "LICENSE").write_text("license text")
            (root / "profile").write_text("")
            (root / "packaging/macos/store.entitlements").write_text("")
            for name, body in TOOLS.items():
                (root / "bin" / name).write_text("#!/bin/sh\n" + body, encoding="utf-8")
                (root / "bin" / name).chmod(0o755)
            subprocess.run(
                ["sh", "scripts/package-mas.sh"],
                cwd=root,
                check=True,
                stdout=subprocess.DEVNULL,
                env={
                    **os.environ,
                    "PATH": f"{root / 'bin'}:{os.environ['PATH']}",
                    "TEXT3_MAS_APP_IDENTITY": "app",
                    "TEXT3_MAS_INSTALLER_IDENTITY": "installer",
                    "TEXT3_MAS_PROFILE": str(root / "profile"),
                    "TEXT3_TEAM_ID": "TEAM",
                },
            )
            sealed = (root / "sealed").read_text().split()
            self.assertIn("LICENSE", sealed)
            self.assertIn("THIRD_PARTY_NOTICES.md", sealed)
            resources = root / "target/mas/Text³.app/Contents/Resources"
            self.assertEqual((resources / "LICENSE").read_text(), "license text")
            # The crates of the build that is shipped.
            self.assertEqual(
                (resources / "THIRD_PARTY_NOTICES.md").read_text(), "--features store"
            )


if __name__ == "__main__":
    unittest.main()
