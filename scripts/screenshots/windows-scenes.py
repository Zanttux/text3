#!/usr/bin/env python3
"""Prepare the Microsoft Store screenshot scenes for Windows (#408).

Runs on any host. Writes a folder with the sample files of shoot.py and,
for each scene, an empty config with the scene's settings and a session
that names the samples by their path inside the Windows VM:

    python3 scripts/screenshots/windows-scenes.py OUT 'C:\\Users\\text3\\shots'

Copy OUT to that Windows path and run shoot-windows.ps1 there in the
desktop session (docs/TESTING.md, "Microsoft Store screenshots").

The Linux shots (#900) use the same scenes: with a path that starts with
`/`, copy OUT there and run shoot-linux.sh.

The scenes named t1-… to t7-… are the Store trailer's (#1076): the same
script types in them and saves one image per state; trailer.py joins the
images. The project folder in the sidebar is a small Git repository made
here, so the change marks have a commit to compare with.
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path, PurePosixPath, PureWindowsPath

sys.path.insert(0, str(Path(__file__).resolve().parent))
import shoot  # noqa: E402  (sample files and session format shared with macOS)

FONT = 20  # 1920×1080 at 100 %: readable when the Store scales the image down
FONT_LINUX = 16  # 1280×800 windows
FONT_TRAILER = 22

# Shown in the Markdown split shot: the Store plan asks for a diagram.
FLOW = """
## Release flow

```mermaid
flowchart LR
    A[Tag the release] --> B{CI green?}
    B -->|yes| C[Build packages]
    B -->|no| D[Fix and push]
    D --> B
    C --> E((Publish))
```
"""


def windows_notes(text: str) -> str:
    """The notes for the Windows shots: no other store named on screen."""
    old = "| macOS    | DMG, App Store   | yes    |"
    assert old in text, old
    return text.replace(old, "| macOS    | DMG, zip         | yes    |")


def notes_with_diagram(text: str) -> str:
    head, sep, rest = text.partition("\n## Before tagging")
    return head.rstrip("\n") + "\n" + FLOW + sep + rest


def edited_notes(text: str) -> str:
    """The right side of the Compare shot: a later draft of the notes."""
    for old, new in [
        ("Each step is small and can be checked off.",
         "Each step is short and can be checked off."),
        ("3. Read the [performance budgets](docs/PERFORMANCE.md) report.",
         "3. Read the [performance budgets](docs/PERFORMANCE.md) notes."),
        ("| Windows  | installer, zip   | yes    |", "| Windows  | MSIX, installer  | yes    |"),
        ("- [ ] Website updated\n", "- [x] Website updated\n- [ ] Store listings updated\n"),
        ("> Never tag a build that has not passed CI on all three platforms.\n\n", ""),
    ]:
        assert old in text, old
        text = text.replace(old, new)
    return text


def project(folder: Path, files: dict, notes: str, changed: bool) -> None:
    """A small project folder with one commit. With `changed` the working
    copy of selection.rs differs from the commit, so the margin has marks."""
    for d in ("src", "docs", "data"):
        (folder / d).mkdir(parents=True)
    rust = files["rust"].read_text(encoding="utf-8")
    old = rust
    for new_text, old_text in [
        ("/// comments; gives up after `limit` chars.\n", "/// comments.\n"),
        ("    // Prefer the bracket after the caret, then the one before it.\n", ""),
        ("[Some(pos), pos.checked_sub(1)]", "[Some(pos), None]"),
    ]:
        assert rust.count(new_text) == 1, new_text
        old = old.replace(new_text, old_text)
    texts = {
        "src/selection.rs": old if changed else rust,
        "src/transaction.rs": files["rust2"].read_text(encoding="utf-8"),
        "src/lib.rs": "pub mod selection;\npub mod transaction;\n",
        "docs/release-notes.md": notes,
        "data/inventory.csv": files["csv"].read_text(encoding="utf-8"),
        "README.md": "# Text tools\n\nSelections and edits for a text editor.\n",
        "Cargo.toml": '[package]\nname = "text-tools"\nversion = "0.1.0"\nedition = "2024"\n',
    }
    for name, text in texts.items():
        (folder / name).write_text(text, encoding="utf-8", newline="\n")
    # Nothing of the user's Git configuration: no name, address, signature or hook.
    env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
               GIT_AUTHOR_DATE="2026-12-01T12:00:00Z", GIT_COMMITTER_DATE="2026-12-01T12:00:00Z")
    for args in (["init", "-q", "-b", "main", "--template="], ["add", "."],
                 ["-c", "user.name=Sample", "-c", "user.email=sample@example.com",
                  "commit", "-q", "-m", "First version"]):
        subprocess.run(["git", *args], cwd=folder, env=env, check=True)
    (folder / "src/selection.rs").write_text(rust, encoding="utf-8", newline="\n")


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    out = Path(sys.argv[1])
    home = (PurePosixPath if sys.argv[2].startswith("/") else PureWindowsPath)(sys.argv[2])
    # Only ever delete what an earlier run made here.
    made = {"samples", "scenes"}
    if out.exists():
        other = sorted(p.name for p in out.iterdir() if p.name not in made)
        if other:
            raise SystemExit(f"{out} holds other files ({', '.join(other)}); give an empty or new folder")
        for name in made:
            if (out / name).is_dir():
                shutil.rmtree(out / name)
    (out / "samples").mkdir(parents=True)
    f = shoot.samples(out / "samples")
    f["notes"].write_text(notes_with_diagram(windows_notes(shoot.NOTES)), newline="\n")
    # A second source file for the split shot (a Markdown file there would
    # open with its preview, three columns).
    f["rust2"] = out / "samples/transaction.rs"
    shutil.copy(shoot.ROOT / "crates/text3-core/src/transaction.rs", f["rust2"])
    f["draft"] = out / "samples/release-notes-draft.md"
    f["draft"].write_text(edited_notes(notes_with_diagram(windows_notes(shoot.NOTES))), newline="\n")
    win = {k: home / "samples" / p.name for k, p in f.items()}
    linux = isinstance(home, PurePosixPath)
    # The trailer types the last list item, so it is not in the file yet.
    short = ("# Release notes\n\nWhat is left to do for **version 1.4**.\n\n"
             "## Checklist\n\n- [x] Release notes written\n- [ ] Website updated\n" + FLOW)
    projects = out / "samples/projects"
    project(projects / "changed/text-tools", f, short, changed=True)
    project(projects / "clean/text-tools", f, short, changed=False)
    changed, clean = (home / "samples/projects" / n / "text-tools" for n in ("changed", "clean"))
    rs222 = shoot.caret_at(f["rust"], 222, 24)
    rs186 = shoot.caret_at(f["rust"], 186, 1)
    rust = f["rust"].read_text(encoding="utf-8")
    fn_line = "pub fn matching_bracket(rope: &Rope, "
    pos = rust.index(fn_line) + len(fn_line)  # before the parameter `pos`
    item = "- [ ] Website updated"
    short_end = short.index(item) + len(item)
    session = shoot.session
    side = lambda folder: f"project_folder={folder}\nsidebar_open=true\n"  # noqa: E731
    quiet = "suggest_words=false\n"  # no word list over the typed text
    code = session([(clean / "src/selection.rs", pos)], 0)
    editor = ([(win["readme"], None), (win["csv"], None), (win["rust"], rs222)], 2) if linux else (
        [(changed / "src/lib.rs", None), (changed / "src/transaction.rs", None),
         (changed / "src/selection.rs", rs222)], 2)
    # name: theme, session, extra settings
    scenes = {
        "01-editor": ("light", session(*editor), "" if linux else side(changed) + "minimap=true\n"),
        "02-markdown": ("dark", session([(win["notes"], 0)], 0), ""),
        "03-folder": ("dark", session([(changed / "src/selection.rs", 0)], 0), side(changed)),
        "04-csv": ("dark", session([(win["csv"], 0)], 0), ""),
        "05-compare": ("dark", "", ""),
        "06-log": ("dark", "", ""),
        "07-palette": ("dark", session([(win["readme"], None), (win["rust"], rs222)], 1), ""),
        "08-find": ("dark", session([(win["readme"], None), (win["csv"], None), (win["rust"], 0)], 2), ""),
        "09-split": ("light", session([(win["rust"], rs186), (win["rust2"], 0)], 0,
                                      "split=right\ngroup=0.5\npane=0,1\ngroup=0.5\npane=1,1\nfocus=0\n"), ""),
        "10-contrast": ("high-contrast", session([(win["readme"], None), (win["rust"], rs186)], 1), ""),
        "t1-goto": ("dark", code, side(clean) + quiet),
        "t2-carets": ("dark", code, side(clean) + quiet),
        "t3-markdown": ("dark", session([(clean / "docs/release-notes.md", short_end)], 0), quiet),
        "t4-csv": ("dark", session([(clean / "data/inventory.csv", 0)], 0), quiet),
        "t5-log": ("dark", "", quiet),
        "t6-light": ("light", code, side(clean) + quiet),
        "t7-contrast": ("high-contrast", code, side(clean) + quiet),
    }
    for name, (theme, sess, extra) in scenes.items():
        d = out / "scenes" / name
        (d / "config").mkdir(parents=True)
        (d / "state/recovery").mkdir(parents=True)
        font = FONT_TRAILER if name[0] == "t" else FONT_LINUX if linux else FONT
        (d / "config/settings").write_text(shoot.settings(font, theme) + extra, newline="\n")
        if sess:
            (d / "state/session").write_text(sess, newline="\n")
    print(f"{out}: {len(scenes)} scenes, samples for {home}")


if __name__ == "__main__":
    main()
