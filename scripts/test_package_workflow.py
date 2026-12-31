"""Guard the build/signing boundary (#1022) and the nightly (#1101) in the Package workflow."""

import os
from pathlib import Path
import re
import subprocess
import tempfile
import textwrap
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


class ConcurrencyTests(unittest.TestCase):
    def test_only_pull_requests_cancel_a_running_build(self):
        text = WORKFLOW.read_text(encoding="utf-8")
        block = text[text.index("\nconcurrency:\n") : text.index("\njobs:\n")]
        self.assertIn("group: package-${{ github.event_name }}-${{ github.ref }}\n", block)
        self.assertIn("cancel-in-progress: ${{ github.event_name == 'pull_request' }}\n", block)


@unittest.skipIf(os.name == "nt", "the publish job runs in a POSIX shell")
class NightlyOrderTests(unittest.TestCase):
    """Runs the publish step's own script with stand-ins for gh, git and python3."""

    def publish(self, current, order, ref_type="branch", lookup=0,
                workflow_files="", previous_workflow_files="", file_count=0):
        step = jobs()["publish"].split("- name: Create or replace the release\n", 1)[1]
        script = textwrap.dedent(step.split("run: |\n", 1)[1])
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / "dist").mkdir()
            (tmp / "dist/text3.zip").touch()
            (tmp / "bin").mkdir()
            stubs = {
                "gh": (
                    'echo "gh $1 $2 $3" >>"$LOG"\n'
                    'if [ "$1" = api ]; then\n'
                    '  case "$4" in\n'
                    f'    .status) {order} ;;\n'
                    "    '.files[] | .filename, (.previous_filename // empty)') "
                    'printf "%s\\n%s\\n" "$WORKFLOW_FILES" "$PREVIOUS_WORKFLOW_FILES" ;;\n'
                    "    '.files | length') echo \"$FILE_COUNT\" ;;\n"
                    '  esac\n'
                    'fi\n'
                ),
                "git": f'printf "%s" "{current}"\nexit {lookup}\n',
                "python3": "echo notes\n",
            }
            for name, body in stubs.items():
                (tmp / "bin" / name).write_text("#!/bin/sh\n" + body, encoding="utf-8")
                (tmp / "bin" / name).chmod(0o755)
            env = {
                "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ['PATH']}",
                "LOG": str(tmp / "log"),
                "WORKFLOW_FILES": workflow_files,
                "PREVIOUS_WORKFLOW_FILES": previous_workflow_files,
                "FILE_COUNT": str(file_count),
                "REPO": "Zanttux/text3",
                "REF_NAME": "v9.9.9" if ref_type == "tag" else "main",
                "REF_TYPE": ref_type,
                "SHA": "new",
            }
            run = subprocess.run(
                ["bash", "-e", "-c", script], cwd=tmp, env=env, capture_output=True, text=True
            )
            log = tmp / "log"
            return run.returncode, log.read_text(encoding="utf-8") if log.exists() else ""

    def test_a_newer_commit_replaces_the_nightly(self):
        for order in ("ahead", "identical"):
            code, log = self.publish("old\trefs/tags/nightly", f"echo {order}")
            self.assertEqual(code, 0)
            self.assertIn("compare/old...new", log)
            self.assertIn("gh release delete nightly", log)
            self.assertIn("gh release create nightly", log)

    def test_an_older_commit_leaves_the_nightly_alone(self):
        code, log = self.publish("old\trefs/tags/nightly", "echo behind")
        self.assertEqual(code, 0)
        self.assertNotIn("gh release", log)

    def test_an_unknown_order_fails_and_leaves_the_nightly_alone(self):
        code, log = self.publish("old\trefs/tags/nightly", "exit 1")
        self.assertNotEqual(code, 0)
        self.assertNotIn("gh release", log)

    def test_a_failed_lookup_leaves_the_nightly_alone(self):
        code, log = self.publish("", "echo ahead", lookup=128)
        self.assertNotEqual(code, 0)
        self.assertNotIn("gh release", log)

    def test_a_missing_nightly_at_main_can_be_recreated(self):
        code, log = self.publish("", "echo identical")
        self.assertEqual(code, 0)
        self.assertIn("compare/new...main", log)
        self.assertIn("gh release create nightly", log)

    def test_a_version_tag_needs_no_comparison(self):
        code, log = self.publish("old\trefs/tags/nightly", "exit 1", "tag")
        self.assertEqual(code, 0)
        self.assertNotIn("gh api", log)
        self.assertIn("gh release create", log)

    def test_workflow_change_fails_before_deleting_nightly(self):
        code, log = self.publish("old\trefs/tags/nightly", "echo ahead",
                                 workflow_files=".github/workflows/ci.yml")
        self.assertNotEqual(code, 0)
        self.assertNotIn("gh release delete", log)
        self.assertNotIn("gh release create", log)

    def test_renamed_workflow_fails_before_deleting_nightly(self):
        code, log = self.publish("old\trefs/tags/nightly", "echo ahead",
                                 workflow_files="docs/ci.yml",
                                 previous_workflow_files=".github/workflows/ci.yml")
        self.assertNotEqual(code, 0)
        self.assertNotIn("gh release delete", log)
        self.assertNotIn("gh release create", log)

    def test_missing_nightly_with_workflow_changes_fails_before_creation(self):
        code, log = self.publish("", "echo ahead",
                                 workflow_files=".github/workflows/ci.yml")
        self.assertNotEqual(code, 0)
        self.assertIn("compare/new...main", log)
        self.assertNotIn("gh release create", log)

    def test_incomplete_comparison_fails_before_deleting_nightly(self):
        for count in (300, "null"):
            code, log = self.publish("old\trefs/tags/nightly", "echo ahead",
                                     file_count=count)
            self.assertNotEqual(code, 0)
            self.assertNotIn("gh release delete", log)
            self.assertNotIn("gh release create", log)


if __name__ == "__main__":
    unittest.main()
