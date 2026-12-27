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
"""

import shutil
import sys
from pathlib import Path, PurePosixPath, PureWindowsPath

sys.path.insert(0, str(Path(__file__).resolve().parent))
import shoot  # noqa: E402  (sample files and session format shared with macOS)

FONT = 16  # 1920×1080 at 100 %: the same share of the window as on macOS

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
         "3. Read the [performance budgets](docs/PERFORMANCE.md) report and the benchmark history."),
        ("| Windows  | installer, zip   | soon   |", "| Windows  | MSIX, installer  | yes    |"),
        ("- [ ] Website updated\n", "- [x] Website updated\n- [ ] Store listings updated\n"),
        ("> Never tag a build that has not passed CI on all three platforms.\n\n", ""),
    ]:
        assert old in text, old
        text = text.replace(old, new)
    return text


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
    rs222 = shoot.caret_at(f["rust"], 222, 24)
    rs186 = shoot.caret_at(f["rust"], 186, 1)
    session = shoot.session
    scenes = {
        "1-editor": ("dark", session([(win["readme"], None), (win["csv"], None), (win["rust"], rs222)], 2)),
        "2-markdown": ("dark", session([(win["notes"], 0)], 0)),
        "3-find": ("dark", session([(win["readme"], None), (win["csv"], None), (win["rust"], 0)], 2)),
        "4-csv": ("dark", session([(win["csv"], 0)], 0)),
        "5-split": ("light", session([(win["rust"], rs186), (win["rust2"], 0)], 0,
                                     "split=right\ngroup=0.5\npane=0,1\ngroup=0.5\npane=1,1\nfocus=0\n")),
        "6-log": ("dark", ""),
        "7-compare": ("dark", ""),
        "8-contrast": ("high-contrast", session([(win["readme"], None), (win["rust"], rs186)], 1)),
    }
    for name, (theme, sess) in scenes.items():
        d = out / "scenes" / name
        (d / "config").mkdir(parents=True)
        (d / "state/recovery").mkdir(parents=True)
        (d / "config/settings").write_text(shoot.settings(FONT, theme), newline="\n")
        if sess:
            (d / "state/session").write_text(sess, newline="\n")
    print(f"{out}: {len(scenes)} scenes, samples for {home}")


if __name__ == "__main__":
    main()
