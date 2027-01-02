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

    def test_every_download_is_built_with_the_listed_features(self):
        """package.py names the crates of TEXT3_CARGO_FEATURES in the notices
        and the SBOM, so the separate build must use the same (#944)."""
        text = WORKFLOW.read_text(encoding="utf-8")
        self.assertEqual(re.findall(r"^( *)TEXT3_CARGO_FEATURES:", text, re.MULTILINE), ["  "],
                         "set once, for the whole workflow")
        builds = re.findall(r"run: (cargo build .*-p text3-app.*)", text)
        self.assertEqual(sorted(builds), [
            'cargo build --release --locked -p text3-app --features "$TEXT3_CARGO_FEATURES"',
            "cargo build --release --locked -p text3-app --features store",
        ])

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

    def publish(self, current, order, ref_type="branch", lookup=0, tag="exit 0", main="new", draft="exit 0"):
        step = jobs()["publish"].split("- name: Create or replace the release\n", 1)[1]
        script = textwrap.dedent(step.split("run: |\n", 1)[1])
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / "dist").mkdir()
            (tmp / "dist/text3.zip").touch()
            (tmp / "bin").mkdir()
            stubs = {
                "gh": 'echo "gh $*" >>"$LOG"\ncase "$*" in\n'
                f"api*git/refs*) {tag} ;;\napi*commits/main*) echo {main} ;;\n"
                f"api*releases/7*) ;;\napi*) {order} ;;\n"
                f"'release create nightly-next'*) {draft} ;;\n'release view nightly-next'*) echo 7 ;;\nesac\n",
                "git": f'printf "%s" "{current}"\nexit {lookup}\n',
                "python3": "echo notes\n",
            }
            for name, body in stubs.items():
                (tmp / "bin" / name).write_text("#!/bin/sh\n" + body, encoding="utf-8")
                (tmp / "bin" / name).chmod(0o755)
            env = {
                "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ['PATH']}",
                "LOG": str(tmp / "log"),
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
            self.assertIn("gh release delete nightly --repo", log)
            self.assertIn("releases/7 -f tag_name=nightly -F draft=false", log)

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

    def test_the_first_nightly_and_a_version_tag_need_no_comparison(self):
        for args in (("", "exit 1"), ("old\trefs/tags/nightly", "exit 1", "tag")):
            code, log = self.publish(*args)
            self.assertEqual(code, 0)
            self.assertNotIn("compare", log)
            self.assertIn("gh release create", log)
            self.assertEqual("--draft" in log, len(args) == 2)

    def test_the_new_nightly_is_ready_before_the_old_one_is_deleted(self):
        for current, tag in (
            ("old\trefs/tags/nightly", "PATCH repos/Zanttux/text3/git/refs/tags/nightly"),
            ("", "POST repos/Zanttux/text3/git/refs"),
        ):
            code, log = self.publish(current, "echo ahead")
            self.assertEqual(code, 0)
            steps = ("release create nightly-next dist/text3.zip", tag, "release delete nightly --repo",
                     "releases/7 -f tag_name=nightly")
            self.assertEqual(sorted(steps, key=log.index), list(steps))
            self.assertIn("sha=new", log)

    def test_a_refusal_leaves_the_old_nightly_alone(self):
        """#1222: only a run for main's newest commit fails; that commit's own run publishes."""
        for refused in ({"draft": "exit 1"}, {"tag": "exit 1"}):
            for main, fails in (("newer", False), ("new", True)):
                for current in ("old\trefs/tags/nightly", ""):
                    code, log = self.publish(current, "echo ahead", main=main, **refused)
                    self.assertEqual(code != 0, fails)
                    self.assertNotIn("release delete nightly --repo", log)
                    self.assertNotIn("draft=false", log)
                    self.assertTrue(log.rstrip().endswith("commits/main --jq .sha"))


class ToolchainTests(unittest.TestCase):
    """A dropped download from static.rust-lang.org does not end a job (#1216)."""

    INSTALL = re.compile(r"^      - run: (.*rustup toolchain install.*)\n((?:        .*\n)*)", re.M)

    def test_every_job_retries_the_toolchain_download(self):
        steps = [
            (workflow.name, *step)
            for workflow in sorted(WORKFLOW.parent.glob("*.yml"))
            for step in self.INSTALL.findall(workflow.read_text(encoding="utf-8"))
        ]
        self.assertGreaterEqual(len(steps), 9)
        self.assertEqual(len({command for _, command, _ in steps}), 1, "one command everywhere")
        for name, command, rest in steps:
            self.assertEqual(command.count("rustup toolchain install"), 3, name)
            # PowerShell, the default on Windows, reads the line otherwise.
            self.assertIn("shell: bash", rest, name)

    @unittest.skipIf(os.name == "nt", "a fake rustup needs a POSIX shell")
    def test_the_step_fails_only_after_the_third_try(self):
        command = self.INSTALL.search(WORKFLOW.read_text(encoding="utf-8"))[1]
        for works_on, code, tries in ((1, 0, 1), (2, 0, 2), (3, 0, 3), (4, 1, 3)):
            with self.subTest(works_on=works_on), tempfile.TemporaryDirectory() as temp:
                fake = Path(temp)
                (fake / "rustup").write_text(
                    f'#!/bin/sh\necho >>"{fake}/tries"\n'
                    f'[ "$(wc -l <"{fake}/tries")" -ge {works_on} ]\n'
                )
                (fake / "sleep").write_text("#!/bin/sh\n")
                for tool in ("rustup", "sleep"):
                    (fake / tool).chmod(0o755)
                done = subprocess.run(
                    ["bash", "--noprofile", "--norc", "-eo", "pipefail", "-c", command],
                    env={**os.environ, "PATH": f"{fake}:{os.environ['PATH']}"},
                )
                self.assertEqual(done.returncode, code)
                self.assertEqual(len((fake / "tries").read_text().splitlines()), tries)


if __name__ == "__main__":
    unittest.main()
