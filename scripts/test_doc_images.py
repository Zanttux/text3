"""Every picture a Markdown page of the repository shows must exist (#1095)."""
import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
IMAGE = re.compile(r'!\[[^\]]*\]\(([^)\s]+)[^)]*\)|<img\b[^>]*?\bsrc="([^"]+)"')
CODE = re.compile(r"^(```|~~~).*?^\1|`[^`\n]+`", re.M | re.S)


def missing(page, files):
    """Local picture paths in `page` that are not among `files`."""
    text = CODE.sub("", (ROOT / page).read_text(encoding="utf-8"))
    out = []
    for match in IMAGE.finditer(text):
        target = (match[1] or match[2]).split("#")[0].split("?")[0]
        if re.match(r"[a-z]+:", target):
            continue
        path = (ROOT / page).parent / target
        # Compared with git's list: names there are case-sensitive.
        if path.resolve().relative_to(ROOT).as_posix() not in files:
            out.append(target)
    return out


class DocImages(unittest.TestCase):
    def test_pictures_exist(self):
        listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, check=True,
                                capture_output=True).stdout.decode()
        files = set(listed.split("\0"))
        pages = [f for f in files if f.endswith(".md") and (ROOT / f).is_file()
                 and not f.startswith(("vendor/", "changelog.d/")) and f != "CHANGELOG.md"]
        self.assertIn("README.md", pages)
        broken = {p: m for p in pages if (m := missing(p, files))}
        self.assertEqual(broken, {})


if __name__ == "__main__":
    unittest.main()
