"""Guard the build/signing boundary in the Package workflow (#1022)."""

from pathlib import Path
import re
import unittest


WORKFLOW = Path(__file__).resolve().parents[1] / ".github/workflows/package.yml"


def jobs():
    text = WORKFLOW.read_text(encoding="utf-8")
    matches = list(re.finditer(r"^  ([a-z][a-z-]*):\n", text, re.MULTILINE))
    return {
        match[1]: text[match.start() : matches[i + 1].start() if i + 1 < len(matches) else len(text)]
        for i, match in enumerate(matches)
    }


class SigningBoundaryTests(unittest.TestCase):
    def test_developer_id_build_and_sign_are_separate(self):
        self.check_pair(
            "build-macos-signed",
            "package-macos-signed",
            "text3-macos-binary-${{ matrix.arch }}",
            "cargo build --release --locked -p text3-app",
            "python3 scripts/package.py --no-build",
        )
        self.assertIn("arch: aarch64", jobs()["build-macos-signed"])
        self.assertIn("arch: x86_64", jobs()["build-macos-signed"])
        self.assertIn("arch: aarch64", jobs()["package-macos-signed"])
        self.assertIn("arch: x86_64", jobs()["package-macos-signed"])

    def test_store_build_and_sign_are_separate(self):
        self.check_pair(
            "build-mas",
            "package-mas",
            "text3-mas-binary",
            "cargo build --release --locked -p text3-app --features store",
            "TEXT3_NO_BUILD=1 sh scripts/package-mas.sh",
        )

    def test_release_checks_still_use_signed_packages(self):
        workflow = jobs()
        signed = workflow["package-macos-signed"]
        publish = workflow["publish"]
        self.assertIn('spctl -a -vv "$mnt/Text³.app"', signed)
        self.assertIn('spctl -a -vv -t open', signed)
        self.assertIn("path: target/dist/*", signed)
        self.assertIn("package-macos-signed", publish)
        self.assertIn("pattern: text3-macos-signed-*", publish)
        self.assertIn("cat dist/*.sha256 > dist/SHA256SUMS", publish)
        self.assertIn("uses: actions/attest-build-provenance@", publish)

    def check_pair(self, build_name, sign_name, artifact, build_command, package_command):
        build, sign = jobs()[build_name], jobs()[sign_name]
        self.assertIn("github.event_name", build)
        self.assertIn("github.repository == 'Zanttux/text3'", build)
        self.assertNotIn("environment: signing", build)
        self.assertNotIn("secrets.", build)
        self.assertIn(build_command, build)
        self.assertIn("uses: actions/upload-artifact@", build)
        self.assertIn("path: target/release/text3", build)
        self.assertIn(f"name: {artifact}", build)

        self.assertIn(f"needs: {build_name}", sign)
        self.assertIn("environment: signing", sign)
        self.assertIn("uses: actions/download-artifact@", sign)
        self.assertIn(f"name: {artifact}", sign)
        self.assertIn("path: target/release\n", sign)
        self.assertIn("chmod 755 target/release/text3", sign)
        self.assertIn(package_command, sign)
        self.assertNotIn("cargo build", sign)
        self.assertNotIn("rustup toolchain install", sign)


if __name__ == "__main__":
    unittest.main()
