#!/usr/bin/env python3
"""Move changelog.d/*.md fragments into CHANGELOG.md and docs/STATUS.md.

See changelog.d/README.md for the fragment format. Fragments are applied
oldest first (by the time of the commit that added them, else name), so the
newest entries end up on top, as when they were written by hand.

Usage: scripts/collate-changes.py (--check | --dry-run | --write)
--check only validates the fragments (CI); --dry-run also lists what
--write would collate; --write moves them (release). Without one of them,
or with any other argument, nothing is read or written (#696).
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FRAGMENTS = ROOT / "changelog.d"


def added_at(path):
    out = subprocess.run(
        ["git", "log", "--diff-filter=A", "--format=%ct", "-1", "--", str(path)],
        cwd=ROOT, capture_output=True, text=True,
    ).stdout.strip()
    return int(out) if out else 0


def parse(path):
    text = path.read_text(encoding="utf-8").strip("\n")
    # A developer-only change (build, CI) has no CHANGELOG entry: the
    # fragment then starts with '## Status' (#483).
    if text == "## Status" or text.startswith("## Status\n"):
        status = text[len("## Status\n"):]
        if "\n### " in "\n" + status:
            raise SystemExit(
                f"{path.name}: a Status-only fragment cannot contain '### ' sections"
            )
        if not status.strip():
            raise SystemExit(f"{path.name}: '## Status' needs an entry")
        return None, None, status.strip("\n")
    changes, _, status = text.partition("\n## Status\n")
    m = re.match(r"### (.+)\n", changes)
    if not m or not changes[m.end():].strip() or not status.strip():
        raise SystemExit(f"{path.name}: needs '### Section', an entry and '## Status'")
    return m.group(1).strip(), changes[m.end():].strip("\n"), status.strip("\n")


def arguments(argv):
    parser = argparse.ArgumentParser(
        prog="collate-changes.py",
        # No abbreviations: "--writ" or "--dry" must not pick a mode.
        allow_abbrev=False,
        description="Move changelog.d/*.md fragments into CHANGELOG.md and "
        "docs/STATUS.md (see changelog.d/README.md).",
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true",
                      help="only validate the fragments; change nothing (CI)")
    mode.add_argument("--dry-run", action="store_true",
                      help="validate and list what --write would collate; change nothing")
    mode.add_argument("--write", action="store_true",
                      help="move the fragments into CHANGELOG.md and docs/STATUS.md "
                      "and delete them (release)")
    return parser.parse_args(argv)


def main(argv=None):
    args = arguments(sys.argv[1:] if argv is None else argv)
    files = sorted(
        (p for p in FRAGMENTS.glob("*.md") if p.name != "README.md"),
        key=lambda p: (added_at(p), p.name),
    )
    parsed = [(p, *parse(p)) for p in files]
    if args.check:
        print(f"{len(parsed)} fragments ok")
        return
    if args.dry_run:
        for path, section, _, _ in parsed:
            print(f"{path.name}: {section or 'Status only'}")
        print(f"would collate {len(parsed)} fragments")
        return
    log = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    status = (ROOT / "docs" / "STATUS.md").read_text(encoding="utf-8")
    for path, section, entry, done in parsed:
        if section is not None:
            log = add_entry(log, section, entry)
        k = status.index("## Done\n") + len("## Done\n")
        status = status[:k] + done + "\n" + status[k:]
        path.unlink()
    (ROOT / "CHANGELOG.md").write_text(log, encoding="utf-8")
    (ROOT / "docs" / "STATUS.md").write_text(status, encoding="utf-8")
    print(f"collated {len(parsed)} fragments")


def add_entry(log, section, entry):
    head = "## [Unreleased]\n\n"
    i = log.index(head) + len(head)
    # Search from the blank line before i: with an empty Unreleased
    # section the next version heading starts right at i (#400 release).
    end = log.find("\n## [", i - 1)
    unreleased = log[i:end] if end != -1 else log[i:]
    heading = f"### {section}\n"
    if heading in unreleased:
        j = i + unreleased.index(heading) + len(heading)
        log = log[:j] + entry + "\n" + log[j:]
    else:
        log = log[:i] + heading + entry + "\n\n" + log[i:]
    return log


if __name__ == "__main__":
    main()
