"""Local-check orchestration regressions, with our own fake Cargo tool."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class CheckTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        (self.root / 'scripts').mkdir()
        shutil.copy(ROOT / 'scripts/check.sh', self.root / 'scripts/check.sh')
        (self.root / 'scripts/collate-changes.py').write_text('print("quiet success")\n')
        (self.root / 'scripts/bench').mkdir()
        (self.root / 'scripts/bench/report.py').write_text('print("quiet success")\n')
        (self.root / 'scripts/bench/test_stub.py').write_text(
            'import unittest\nclass T(unittest.TestCase):\n    def test(self): pass\n')
        for name in ('one', 'two', 'text3-io'):
            directory = self.root / 'crates' / name
            directory.mkdir(parents=True)
            (directory / 'lib.rs').write_text('// original fixture\n')
        metadata = {'workspace_root': str(self.root), 'workspace_members': ['one', 'two', 'text3-io'],
                    'packages': [{'id': n, 'name': n,
                                  'manifest_path': str(self.root / 'crates' / n / 'Cargo.toml')}
                                 for n in ('one', 'two', 'text3-io')]}
        (self.root / 'metadata.json').write_text(json.dumps(metadata))
        bin_dir = self.root / 'bin'
        bin_dir.mkdir()
        cargo = bin_dir / 'cargo'
        cargo.write_text('''#!/usr/bin/env python3
import os
from pathlib import Path
import sys
args = sys.argv[1:]
with Path('calls').open('a') as log:
    log.write(' '.join(args) + '\\n')
if args[0] == 'metadata':
    print(Path('metadata.json').read_text())
else:
    print('tool output: ' + args[0])
    if args[0] == os.environ.get('FAIL_STEP'):
        sys.exit(1)
''')
        cargo.chmod(0o755)
        deny = bin_dir / 'cargo-deny'
        deny.write_text('#!/bin/sh\nexit 0\n')
        deny.chmod(0o755)
        self.rustup('x86_64-pc-windows-msvc')
        self.env = dict(os.environ, PATH=str(bin_dir) + os.pathsep + os.environ['PATH'])
        self.git('init', '-q')
        self.git('add', '.')
        self.git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid',
                 'commit', '-qm', 'fixture')
        self.git('update-ref', 'refs/remotes/origin/main', 'HEAD')

    def rustup(self, installed):
        tool = self.root / 'bin/rustup'
        tool.write_text(f'#!/bin/sh\necho {installed}\n')
        tool.chmod(0o755)

    def git(self, *args):
        return subprocess.run(['git', *args], cwd=self.root, check=True, capture_output=True)

    def check(self, *args):
        return subprocess.run(['bash', 'scripts/check.sh', *args], cwd=self.root,
                              env=self.env, capture_output=True, text=True)

    def calls(self):
        return (self.root / 'calls').read_text()

    def test_quick_continues_after_failure_and_hides_success_output(self):
        self.env['FAIL_STEP'] = 'fmt'
        result = self.check('--quick')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('tool output: fmt', result.stderr)
        self.assertNotIn('quiet success', result.stdout)
        self.assertNotIn('tool output: test', result.stdout + result.stderr)
        self.assertNotIn('clippy ', self.calls())
        self.assertIn('test -p text3-i18n --locked', self.calls())
        self.assertIn('deny --locked check', self.calls())

    def test_changed_crates_include_committed_and_untracked_paths(self):
        (self.root / 'crates/one/lib.rs').write_text('// changed\n')
        self.git('add', '.')
        self.git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid',
                 'commit', '-qm', 'change')
        (self.root / 'crates/two/new file.rs').write_text('// new\n')
        self.assertEqual(self.check().returncode, 0)
        for name in ('one', 'two'):
            self.assertIn(f'clippy -p {name} --all-targets --locked -- -D warnings', self.calls())

    def test_staged_and_unstaged_changes_select_only_their_crate(self):
        path = self.root / 'crates/one/lib.rs'
        path.write_text('// staged\n')
        self.git('add', str(path))
        path.write_text('// unstaged\n')
        self.assertEqual(self.check().returncode, 0)
        self.assertIn('clippy -p one ', self.calls())
        self.assertNotIn('clippy -p two ', self.calls())

    @unittest.skipIf(os.name == 'nt', 'cross check from macOS and Linux only')
    def test_windows_clippy_for_crates_with_windows_code(self):
        (self.root / 'crates/text3-io/lib.rs').write_text('// changed\n')
        want = 'clippy -p text3-io --all-targets --locked --target x86_64-pc-windows-msvc -- -D warnings'
        self.assertEqual(self.check().returncode, 0)
        self.assertIn(want, self.calls())
        (self.root / 'calls').unlink()
        self.rustup('x86_64-apple-darwin')
        result = self.check()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('SKIP clippy text3-io (Windows)', result.stdout)
        self.assertNotIn('--target', self.calls())

    def test_docs_only_skip_clippy(self):
        (self.root / 'README.md').write_text('Our fixture documentation\n')
        result = self.check()
        self.assertEqual(result.returncode, 0)
        self.assertIn('SKIP clippy (no changed crates)', result.stdout)
        self.assertNotIn('clippy ', self.calls())

    def test_shared_changes_select_workspace(self):
        (self.root / 'Cargo.lock').write_text('# fixture\n')
        self.assertEqual(self.check().returncode, 0)
        self.assertIn('clippy --workspace', self.calls())

    def test_full_does_not_need_origin_main(self):
        self.git('update-ref', '-d', 'refs/remotes/origin/main')
        self.assertEqual(self.check('--full').returncode, 0)
        self.assertIn('clippy --workspace --all-targets --locked -- -D warnings', self.calls())

    def test_missing_base_fails_but_still_checks_locales(self):
        self.git('update-ref', '-d', 'refs/remotes/origin/main')
        self.assertNotEqual(self.check().returncode, 0)
        self.assertIn('test -p text3-i18n', self.calls())

    def test_unknown_option_fails_before_running_tools(self):
        self.assertEqual(self.check('--ful').returncode, 2)
        self.assertFalse((self.root / 'calls').exists())


if __name__ == '__main__':
    unittest.main()
