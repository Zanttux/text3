#!/usr/bin/env python3
"""Mirror docs/wiki into a clone of the GitHub wiki (#399).

The wiki workflow (.github/workflows/wiki.yml) clones text3.wiki.git,
runs this script and pushes the result. Locally, the same script shows
what a publish would change:

    git clone https://github.com/Zanttux/text3.wiki.git /tmp/wiki
    python3 scripts/wiki-publish.py /tmp/wiki --dry-run
    python3 scripts/wiki-publish.py /tmp/wiki && git -C /tmp/wiki diff --stat

Files are copied byte for byte (links stay `[[Page]]` wiki links, which
the wiki needs and docs/wiki already uses). Files in the wiki that are not
in docs/wiki are removed and listed; they stay in the wiki's history.
Nothing is written when a file names the previous product (D32) or is a
symbolic link. The target must be a git clone, or empty or missing, so a
wrong path never loses files. Standard library only (Python 3.9+).
"""
import argparse
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# D32: the previous name, split so this file does not contain it.
OLD_NAME = ("san" + "ain").encode()


class PublishError(Exception):
    pass


def files(base: Path, skip_git: bool = False) -> list:
    """Relative paths of the files under `base`, sorted."""
    out = []
    for p in sorted(base.rglob("*")):
        rel = p.relative_to(base)
        if skip_git and rel.parts[0] == ".git":
            continue
        if p.is_symlink():
            raise PublishError(f"{base / rel} is a symbolic link")
        if p.is_file():
            out.append(rel)
    return out


def check(src: Path, names: list) -> None:
    """Fail if a file name or file names the previous product (D32)."""
    for rel in names:
        if OLD_NAME in rel.as_posix().lower().encode():
            raise PublishError(f"{rel}: the file name shows the previous product name (D32)")
        if OLD_NAME in (src / rel).read_bytes().lower():
            raise PublishError(f"{rel} shows the previous product name (D32)")


def mirror(src: Path, dst: Path, dry_run: bool = False) -> tuple:
    """Make `dst` (except .git) equal to `src`. Returns (added, changed, removed)."""
    if not src.is_dir():
        raise PublishError(f"{src} is not a directory")
    if dst.exists() and any(dst.iterdir()) and not (dst / ".git").is_dir():
        raise PublishError(f"{dst} is neither empty nor a git clone; nothing written")
    wanted = files(src)
    check(src, wanted)
    present = files(dst, skip_git=True) if dst.exists() else []

    added, changed = [], []
    for rel in wanted:
        target = dst / rel
        if not target.exists():
            added.append(rel)
        elif target.read_bytes() != (src / rel).read_bytes():
            changed.append(rel)
    removed = [rel for rel in present if rel not in set(wanted)]
    if dry_run:
        return added, changed, removed

    for rel in added + changed:
        (dst / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src / rel, dst / rel)
    for rel in removed:
        (dst / rel).unlink()
    # Folders left empty by removals (never .git or the root).
    for d in sorted({p for rel in removed for p in rel.parents if p != Path(".")}, reverse=True):
        if not any((dst / d).iterdir()):
            (dst / d).rmdir()
    return added, changed, removed


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("wiki", type=Path, help="clone of the wiki repository (or an empty folder)")
    ap.add_argument("--src", type=Path, default=ROOT / "docs" / "wiki", help="default: docs/wiki")
    ap.add_argument("--dry-run", action="store_true", help="list the changes, write nothing")
    args = ap.parse_args(argv)
    try:
        added, changed, removed = mirror(args.src, args.wiki, args.dry_run)
    except PublishError as e:
        print(f"wiki-publish: {e}", file=sys.stderr)
        return 1
    verb = "Would" if args.dry_run else "Did"
    for title, items in (("add", added), ("update", changed), ("remove (not in docs/wiki)", removed)):
        print(f"{verb} {title}: {len(items)}")
        for rel in items:
            print(f"  {rel.as_posix()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
