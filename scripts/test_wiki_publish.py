"""Tests for scripts/wiki-publish.py: mirroring docs/wiki into the wiki clone (#399).

Run: python3 -m unittest discover -s scripts -p 'test_wiki_publish.py'
Standard library only (Python 3.9+).
"""
import contextlib
import importlib.util
import io
import os
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("wiki_publish", HERE / "wiki-publish.py")
wp = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(wp)

OLD = "San" + "ain"


def tree(base: Path) -> dict:
    return {
        p.relative_to(base).as_posix(): p.read_bytes()
        for p in sorted(base.rglob("*"))
        if p.is_file()
    }


class MirrorTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        tmp = Path(self._tmp.name)
        self.src, self.dst = tmp / "src", tmp / "wiki"
        (self.src / "examples").mkdir(parents=True)
        (self.src / "Home.md").write_bytes(b"# Home\r\n\r\nSee [[Install]].\r\n")
        (self.src / "Install.md").write_bytes("Text³ \xe9\n".encode("latin-1", "replace"))
        (self.src / "examples" / "a.theme").write_bytes(b"name = A\n")
        (self.dst / ".git").mkdir(parents=True)
        (self.dst / ".git" / "HEAD").write_bytes(b"ref: refs/heads/master\n")

    def tearDown(self):
        self._tmp.cleanup()

    def run_main(self, *args):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = wp.main([str(self.dst), "--src", str(self.src), *args])
        return code, out.getvalue(), err.getvalue()

    def test_first_publish_copies_bytes_and_keeps_git(self):
        code, out, _ = self.run_main()
        self.assertEqual(code, 0)
        published = tree(self.dst)
        self.assertEqual(published.pop(".git/HEAD"), b"ref: refs/heads/master\n")
        self.assertEqual(published, tree(self.src))
        self.assertIn("Did add: 3", out)

    def test_changed_and_removed_files_are_listed(self):
        self.run_main()
        (self.src / "Home.md").write_bytes(b"# Home\n")
        (self.dst / "Old-page.md").write_bytes(b"old\n")
        (self.dst / "img").mkdir()
        (self.dst / "img" / "x.png").write_bytes(b"\x89PNG")
        code, out, _ = self.run_main()
        self.assertEqual(code, 0)
        self.assertIn("Did update: 1\n  Home.md", out)
        self.assertIn("Did remove (not in docs/wiki): 2\n  Old-page.md\n  img/x.png", out)
        self.assertFalse((self.dst / "img").exists())
        self.assertTrue((self.dst / ".git" / "HEAD").exists())
        self.assertEqual(tree(self.dst).keys() - {".git/HEAD"}, tree(self.src).keys())

    def test_dry_run_writes_nothing(self):
        (self.dst / "Old-page.md").write_bytes(b"old\n")
        before = tree(self.dst)
        code, out, _ = self.run_main("--dry-run")
        self.assertEqual(code, 0)
        self.assertEqual(tree(self.dst), before)
        self.assertIn("Would add: 3", out)
        self.assertIn("Would remove (not in docs/wiki): 1\n  Old-page.md", out)

    def test_previous_name_blocks_the_publish(self):
        (self.src / "FAQ.md").write_bytes(f"Formerly {OLD}.\n".encode())
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("FAQ.md", err)
        self.assertNotIn(OLD.lower(), err.lower())
        self.assertEqual(set(tree(self.dst)), {".git/HEAD"})

    def test_previous_name_in_a_file_name_blocks_the_publish(self):
        (self.src / f"{OLD}.md").write_bytes(b"x\n")
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertNotIn(OLD.lower(), err.lower())
        self.assertEqual(set(tree(self.dst)), {".git/HEAD"})

    def test_removed_page_with_the_previous_name_is_not_named_in_the_log(self):
        (self.dst / f"{OLD}.md").write_bytes(b"old\n")
        code, out, _ = self.run_main()
        self.assertEqual(code, 0)
        self.assertIn("Did remove (not in docs/wiki): 1", out)
        self.assertNotIn(OLD.lower(), out.lower())
        self.assertFalse((self.dst / f"{OLD}.md").exists())

    def test_names_that_differ_only_in_case_are_refused(self):
        (self.dst / "home.md").write_bytes(b"old home\n")
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("differ only in case", err)
        self.assertEqual(set(tree(self.dst)), {".git/HEAD", "home.md"})

    def test_a_file_can_replace_a_folder_and_back(self):
        (self.dst / "Home.md").mkdir()
        (self.dst / "Home.md" / "x.md").write_bytes(b"x\n")
        (self.dst / "examples").write_bytes(b"was a file\n")
        code, out, _ = self.run_main()
        self.assertEqual(code, 0, out)
        self.assertEqual(tree(self.dst).keys() - {".git/HEAD"}, tree(self.src).keys())
        self.assertEqual((self.dst / "Home.md").read_bytes(), (self.src / "Home.md").read_bytes())

    def test_refuses_a_folder_that_is_not_a_clone(self):
        (self.dst / ".git" / "HEAD").unlink()
        (self.dst / ".git").rmdir()
        (self.dst / "notes.txt").write_bytes(b"mine\n")
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("neither empty nor a git clone", err)
        self.assertEqual(tree(self.dst), {"notes.txt": b"mine\n"})

    @unittest.skipIf(os.name == "nt", "symbolic links need privileges on Windows")
    def test_refuses_symbolic_links(self):
        (self.src / "Link.md").symlink_to(self.src / "Home.md")
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("symbolic link", err)

    @unittest.skipIf(os.name == "nt", "symbolic links need privileges on Windows")
    def test_refuses_symbolic_links_in_the_clone(self):
        (self.dst / "Link.md").symlink_to(self.src / "Home.md")
        (self.dst / "dir-link").symlink_to(self.src, target_is_directory=True)
        before = tree(self.dst)
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("symbolic link", err)
        self.assertIn(str(self.dst), err)
        self.assertEqual(tree(self.dst), before)

    def test_case_collisions_are_found_in_names_and_folders(self):
        """Checked on the names, so it holds on case-insensitive file systems too."""
        P = Path
        wp.fold_collision(P("x"), [P("Home.md"), P("examples/a.theme"), P("examples/b.theme")])
        for names in ([P("Home.md"), P("home.md")],
                      [P("examples/a.theme"), P("Examples/b.theme")],
                      [P("a/B.md"), P("a/b.md")]):
            with self.assertRaises(wp.PublishError) as cm:
                wp.fold_collision(P("x"), names)
            self.assertIn("differ only in case", str(cm.exception))

    def test_stale_case_collisions_in_the_clone_are_removed(self):
        """Stale clone files are removed, so their names may collide."""
        (self.dst / "Extra.md").write_bytes(b"a\n")
        (self.dst / "extra.md").write_bytes(b"b\n")
        if len(tree(self.dst)) < 3:
            self.skipTest("case-insensitive file system")
        code, _, _ = self.run_main()
        self.assertEqual(code, 0)
        self.assertFalse((self.dst / "Extra.md").exists())
        self.assertFalse((self.dst / "extra.md").exists())

    def test_a_kept_file_and_a_stale_case_twin_are_refused(self):
        # docs/wiki has Home.md; a stale home.md in the clone would be
        # overwritten and then removed on a case-insensitive file system.
        (self.dst / "home.md").write_bytes(b"x\n")
        code, _, err = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("differ only in case", err)

    def test_docs_wiki_publishes(self):
        """The real docs/wiki passes the checks (into an empty folder)."""
        with tempfile.TemporaryDirectory() as out:
            target = Path(out) / "wiki"
            added, changed, removed = wp.mirror(wp.ROOT / "docs" / "wiki", target)
            self.assertIn(Path("Home.md"), added)
            self.assertIn(Path("_Sidebar.md"), added)
            self.assertEqual((changed, removed), ([], []))
            self.assertEqual(tree(target), tree(wp.ROOT / "docs" / "wiki"))


if __name__ == "__main__":
    unittest.main()
