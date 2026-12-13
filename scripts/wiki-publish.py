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
Nothing is written when a file names the previous product (D32), is a
symbolic link (in the wiki clone or docs/wiki), or has a name that
differs only in case from another in the clone or in docs/wiki (macOS and Windows would merge them); the log never shows the
previous name. The target must be a git clone, or empty or missing, so a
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
            raise PublishError(f"{base / rel} is a symbolic link; the wiki mirrors plain "
                               "files only, so replace it with a file or remove it")
        if p.is_file():
            out.append(rel)
    return out


def fold_collision(base: Path, names: list) -> None:
    """Fail when two names (or folders) in `names` differ only in case."""
    seen = {}
    for rel in names:
        for i in range(1, len(rel.parts) + 1):
            part = Path(*rel.parts[:i])
            twin = seen.setdefault(part.as_posix().lower(), part)
            if twin != part:
                raise PublishError(f"in {base}: {shown(twin)} and {shown(part)} differ only in case "
                                   "(macOS and Windows would merge them); rename one")


def shows_old_name(rel: Path) -> bool:
    return OLD_NAME in rel.as_posix().lower().encode()


def shown(rel: Path) -> str:
    """A path for the (public) log, never the previous name (D32)."""
    return "(a file named after the previous product)" if shows_old_name(rel) else rel.as_posix()


def check(src: Path, names: list) -> None:
    """Fail if a file name or file names the previous product (D32)."""
    for rel in names:
        if shows_old_name(rel):
            raise PublishError(f"{shown(rel)}: the file name shows the previous product name (D32)")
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
    fold_collision(src, wanted)
    # Only kept files must not collide, and those are in `wanted`, checked
    # above; stale clone files are removed, so they may collide.
    present = files(dst, skip_git=True) if dst.exists() else []
    # Names that differ only in case would overwrite and then remove the
    # same file on macOS and Windows (case-insensitive file systems).
    by_case = {rel.as_posix().lower(): rel for rel in wanted}
    for rel in present:
        twin = by_case.get(rel.as_posix().lower())
        if twin is not None and twin != rel:
            raise PublishError(f"{shown(rel)} in the wiki and {shown(twin)} differ only in case; rename one")

    wanted_set = set(wanted)
    removed = [rel for rel in present if rel not in wanted_set]
    added, changed = [], []
    for rel in wanted:
        target = dst / rel
        if rel not in present:
            added.append(rel)
        elif target.read_bytes() != (src / rel).read_bytes():
            changed.append(rel)
    if dry_run:
        return added, changed, removed

    # Removals first, so a file can replace a folder of the same name and
    # the other way round.
    for rel in removed:
        (dst / rel).unlink()
    # Folders left empty by removals (never .git or the root).
    for d in sorted({p for rel in removed for p in rel.parents if p != Path(".")}, reverse=True):
        if not any((dst / d).iterdir()):
            (dst / d).rmdir()
    for rel in added + changed:
        (dst / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src / rel, dst / rel)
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
            print(f"  {shown(rel)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
