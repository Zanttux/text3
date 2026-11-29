#!/usr/bin/env python3
"""Print the CHANGELOG.md section for a release, for the GitHub release
notes: `## [VERSION]` for a tag such as v0.3.0, `## [Unreleased]` for the
nightly build. Exit status 1 if the section is missing or empty.

Usage: scripts/release-notes.py [TAG]   (no tag: Unreleased)
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def section(text: str, name: str) -> str:
    lines = text.splitlines()
    out, inside = [], False
    for line in lines:
        if line.startswith("## "):
            if inside:
                break
            inside = re.match(rf"## \[{re.escape(name)}\]", line) is not None
            continue
        if inside:
            out.append(line)
    return "\n".join(out).strip()


def main() -> int:
    tag = sys.argv[1] if len(sys.argv) > 1 else ""
    name = tag[1:] if re.fullmatch(r"v\d+\.\d+\.\d+.*", tag) else "Unreleased"
    with open(os.path.join(ROOT, "CHANGELOG.md"), encoding="utf-8") as f:
        body = section(f.read(), name)
    if not body:
        print(f"CHANGELOG.md has no section for {name}", file=sys.stderr)
        return 1
    print(body)
    return 0


if __name__ == "__main__":
    sys.exit(main())
