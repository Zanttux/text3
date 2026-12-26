#!/usr/bin/env python3
"""Retake the README and website screenshots from a real build (#205).

macOS only. Needs the Screen Recording and Accessibility permissions for
the terminal (window capture, key presses through System Events).

    sh scripts/macos-bundle.sh release
    python3 scripts/screenshots/shoot.py [scene ...]
    python3 scripts/screenshots/shoot.py --theme light split find markdown csv

Mac App Store screenshots (#225), 2880×1800 pixels (16:10, a Retina
screen of at least 1440×900 points), one folder per App Store
localization:

    TEXT3_CARGO_FEATURES=store sh scripts/macos-bundle.sh release
    python3 scripts/screenshots/shoot.py --mas --locale fi-FI [scene ...]
    python3 scripts/screenshots/shoot.py --mas --all-locales

The interface language comes from TEXT3_LOCALE; menu items are clicked by
their translated names from locales/<locale>/main.ftl. The sample files
are English in every language, so spell check uses English too (#429).
flatten.swift converts each image to sRGB (not the display's profile);
--mas images also become opaque RGB without an alpha channel, as App
Store Connect wants (#430).

Every scene starts Text³ with an empty config and recovery folder, so the
user's own settings and files are never shown or touched. The sample
files are repository files plus generated data (no personal content);
the Markdown scene opens checkout-flow.md from this folder (our own
text, with Mermaid diagrams, #422). No scene shows the README's text.
Output: docs/screenshots/<scene>.png (window only, no shadow), and the
website copy in website/screenshots/ when that folder exists; with --mas,
store/mas/<App Store code>/screenshots/<n>-<scene>.png. The Markdown
scene also writes docs/screenshots/markdown.webp, the README's top image:
the same pixels, lossless WebP (about a third of the PNG's size), made by
cwebp (`brew install webp`). The scenes the website shows (WEB_SCENES)
also get <scene>-800.webp and <scene>-1600.webp, lossy, for its srcset
(#918).
"""

import os
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
APP = ROOT / "target/release/Text³.app"
BIN = APP / "Contents/MacOS/text3"
OUT = ROOT / "docs/screenshots"
SIZE = (800, 600)  # points; 1600×1200 pixels on a Retina screen
PROC = "text3"
MAS_SIZE = (1440, 900)  # points; 2880×1800 pixels, a Mac App Store size
WEB_SCENES = ["light", "markdown", "split", "find", "csv"]
MAS_SCENES = ["editor", "markdown", "find", "csv", "split", "log"]
LOCALE = "en-US"
_FTL: dict = {}


def tr(msg: str) -> str:
    """A menu label in the current LOCALE, falling back to en-US like the app."""
    for loc in (LOCALE, "en-US"):
        if loc not in _FTL:
            text = (ROOT / "locales" / loc / "main.ftl").read_text(encoding="utf-8")
            _FTL[loc] = dict(re.findall(r"^([a-z0-9-]+) = (.+)$", text, re.M))
        if msg in _FTL[loc]:
            return _FTL[loc][msg]
    raise KeyError(msg)


def store_code(locale: str) -> str:
    sys.path.insert(0, str(ROOT / "scripts/store"))
    from check_metadata import LOCALES  # noqa: E402

    return LOCALES[locale]


def osa(script: str) -> str:
    return subprocess.run(
        ["osascript", "-e", script], check=True, capture_output=True, text=True
    ).stdout.strip()


def front() -> None:
    osa(f'tell application "System Events" to set frontmost of process "{PROC}" to true')
    time.sleep(0.3)


def keys(text: str, using: str = "") -> None:
    """Type into Text³, which must be frontmost (checked first, so key
    presses never land in another app)."""
    front()
    if osa('tell application "System Events" to name of first process whose frontmost is true') != PROC:
        raise SystemExit("Text³ is not frontmost; not typing")
    mod = f" using {{{using}}}" if using else ""
    osa(f'tell application "System Events" to keystroke "{text}"{mod}')
    time.sleep(0.4)


def key_code(code: int) -> None:
    front()
    osa(f'tell application "System Events" to key code {code}')
    time.sleep(0.4)


def menu(top: str, item: str) -> None:
    top, item = tr(top), tr(item)
    # The menu bar is sometimes not ready for System Events yet just after
    # the window moved: try again a few times.
    for attempt in range(4):
        front()
        try:
            osa(
                f'tell application "System Events" to tell process "{PROC}" to '
                f'click menu item "{item}" of menu "{top}" of menu bar 1'
            )
            break
        except subprocess.CalledProcessError:
            if attempt == 3:
                raise
            time.sleep(1.0)
    time.sleep(0.6)


NOTES = """# Release checklist

Steps for a **Text³** release. Each step is small and can be checked off.

## Before tagging

1. Update `CHANGELOG.md` and move *Unreleased* under the new version.
2. Run the checks:

   ```sh
   cargo fmt --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace --locked
   ```

3. Read the [performance budgets](docs/PERFORMANCE.md) report.

> Never tag a build that has not passed CI on all three platforms.

## Platforms

| Platform | Package          | Signed |
|----------|------------------|--------|
| macOS    | DMG, App Store   | yes    |
| Windows  | installer, zip   | soon   |
| Linux    | AppImage, deb    | n/a    |

## After publishing

- [x] Release notes written
- [ ] Website updated
- [ ] Announcement posted
"""


def samples(d: Path) -> dict:
    """Sample files: the README (shown only as a tab title), the selection
    module, release notes, a design note with Mermaid diagrams, a CSV and
    a log."""
    files = {
        "readme": d / "README.md",
        "rust": d / "selection.rs",
        "csv": d / "inventory.csv",
        "log": d / "server.log",
    }
    shutil.copy(ROOT / "README.md", files["readme"])
    files["notes"] = d / "release-notes.md"
    files["notes"].write_text(NOTES)
    files["mermaid"] = d / "checkout-flow.md"
    shutil.copy(Path(__file__).with_name("checkout-flow.md"), files["mermaid"])
    shutil.copy(ROOT / "crates/text3-core/src/selection.rs", files["rust"])
    rnd = random.Random(7)
    items = ["Notebook", "Pencil", "Stapler", "Desk lamp", "Monitor arm", "USB cable",
             "Keyboard", "Mouse pad", "Webcam", "Headset", "Marker", "Folder"]
    rows = ["sku,item,warehouse,quantity,unit_price,updated"]
    for i in range(60):
        rows.append(
            f"SKU-{1000 + i},{rnd.choice(items)},{rnd.choice(['Helsinki', 'Tampere', 'Oulu', 'Turku'])},"
            f"{rnd.randint(0, 900)},{rnd.randint(1, 300)}.{rnd.randint(0, 99):02d},2026-11-{rnd.randint(1, 27):02d}"
        )
    files["csv"].write_text("\n".join(rows) + "\n")
    lines = []
    for i in range(5000):
        lvl = rnd.choices(["INFO", "DEBUG", "WARN", "ERROR"], [60, 15, 18, 7])[0]
        svc = rnd.choice(["api", "auth", "db", "worker"])
        msg = {
            "INFO": f"request handled in {rnd.randint(40, 900)} ms",
            "DEBUG": f"cache lookup key=user:{rnd.randint(1, 999)}",
            "WARN": f"slow query took {rnd.randint(100, 600)} ms",
            "ERROR": f"upstream timeout after {rnd.randint(50, 900)} ms",
        }[lvl]
        h, m, s = divmod(i, 3600)[0], divmod(i, 60)[0] % 60, i % 60
        lines.append(f"2026-11-28T{9 + h:02d}:{m:02d}:{s:02d}Z {lvl:<5} {svc:<6} {msg}")
    files["log"].write_text("\n".join(lines) + "\n")
    return files


def caret_at(path: Path, line: int, col: int) -> int:
    text = path.read_text()
    starts = [0]
    for ln in text.split("\n"):
        starts.append(starts[-1] + len(ln) + 1)
    return starts[line - 1] + col - 1


def session(tabs, active: int, extra: str = "") -> str:
    out = f"text3-session 1\nactive={active}\n"
    for path, caret in tabs:
        out += f"path={path}\n"
        if caret is not None:
            out += f"caret={caret},{caret}\n"
    return out + extra


def settings(font: int, theme: str, locale: str = "en-US") -> str:
    """A scene's settings file: no update check, no first-run questions
    and no support note (#917)."""
    return (
        f"text3-settings 1\nfont_size={font}\ntab_width=4\ninsert_spaces=true\n"
        f"theme={theme}\nrestore_session=true\ncheck_updates=false\n"
        "last_update_check=0\nlocal_history=false\nword_wrap=false\nhot_exit=false\n"
        "show_counts=false\ndefault_apps_asked=true\nupdates_asked=true\nsupport_note_off=true\n"
        # English samples: no underlines from another language's
        # dictionary (#429); en-US already checks in English.
        + ("" if locale == "en-US" else "spelling_language=en_US\n")
    )


def run(name: str, files: dict, theme: str, sess: str, out: Path, size=SIZE, args=(), act=None) -> None:
    font = 12 if size == SIZE else 15  # same text size relative to the window
    with tempfile.TemporaryDirectory(prefix="text3-shot-") as tmp:
        tmp = Path(tmp)
        cfg, rec = tmp / "config", tmp / "state/recovery"
        cfg.mkdir()
        rec.mkdir(parents=True)
        (cfg / "settings").write_text(settings(font, theme, LOCALE))
        if sess:
            (tmp / "state/session").write_text(sess)
        env = dict(os.environ, TEXT3_CONFIG_DIR=str(cfg), TEXT3_RECOVERY_DIR=str(rec),
                   TEXT3_LOCALE=LOCALE)
        p = subprocess.Popen([str(BIN), *map(str, args)], env=env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            time.sleep(2.5)
            front()
            osa(
                f'tell application "System Events" to tell process "{PROC}" to tell window 1\n'
                f"set position to {{40, 40}}\nset size to {{{size[0]}, {size[1]}}}\nend tell"
            )
            time.sleep(0.8)
            # The restored caret was scrolled into view for the default
            # window size; Left then Right leaves it where it was and
            # brings it into view in the smaller window.
            key_code(123)
            key_code(124)
            time.sleep(0.3)
            if act:
                act()
            time.sleep(1.0)
            wid = subprocess.run([str(WINID), str(p.pid)], check=True, capture_output=True,
                                 text=True).stdout.strip()
            subprocess.run(["screencapture", "-x", "-o", "-l", wid, str(out)], check=True)
            got = subprocess.run(["sips", "-g", "pixelWidth", "-g", "pixelHeight", str(out)],
                                 check=True, capture_output=True, text=True).stdout.split()
            px = (int(got[-3]), int(got[-1]))
            if px != (size[0] * 2, size[1] * 2):
                raise SystemExit(f"{out}: {px[0]}×{px[1]} pixels, want {size[0] * 2}×{size[1] * 2} "
                                 "(needs a Retina screen of at least 1440×900 points)")
            # sRGB instead of the display's profile; the store's images
            # also lose the alpha channel (#430).
            subprocess.run([str(FLATTEN), *(["--keep-alpha"] if size == SIZE else []), str(out)],
                           check=True)
            print(f"{name}: {out.relative_to(ROOT)} ({px[0]}×{px[1]})")
        finally:
            p.terminate()
            p.wait(timeout=10)


def main() -> None:
    if not BIN.exists():
        raise SystemExit("build first: sh scripts/macos-bundle.sh release")
    work = Path(tempfile.mkdtemp(prefix="text3-samples-"))
    f = samples(work)
    rs222 = caret_at(f["rust"], 222, 24)
    three = [(f["readme"], None), (f["csv"], None), (f["rust"], rs222)]

    def find():
        keys("f", "command down")
        keys("selection")

    def log():
        menu("menu-file", "file-open-log")
        time.sleep(1.0)
        keys("g", "command down, shift down")
        keys(str(f["log"]))
        key_code(36)  # Return: go to the file
        time.sleep(0.8)
        key_code(36)  # Return: open
        time.sleep(1.5)
        keys("f", "command down")  # Find in a log tab is its filter field
        keys("ERROR")
        time.sleep(0.8)

    scenes = {
        "editor": dict(theme="dark", sess=session(three, 2)),
        "find": dict(theme="dark", sess=session([(f["readme"], None), (f["csv"], None), (f["rust"], 0)], 2), act=find),
        "markdown": dict(theme="dark", sess=session([(f["mermaid"], 0)], 0),
                         act=lambda: menu("menu-view", "view-markdown-split")),
        "csv": dict(theme="dark", sess=session([(f["csv"], 0)], 0),
                    act=lambda: menu("menu-view", "view-structured")),
        "light": dict(theme="light", sess=session([(f["rust"], caret_at(f["rust"], 186, 1))], 0)),
        "split": dict(theme="dark", sess=session(
            [(f["rust"], caret_at(f["rust"], 186, 1)), (f["notes"], 0)], 0,
            "split=right\ngroup=0.5\npane=0,1\ngroup=0.5\npane=1,1\nfocus=0\n"), act=front),
        "log": dict(theme="dark", sess="", act=log),
        "contrast": dict(theme="high-contrast", sess=session(
            [(f["readme"], None), (f["rust"], caret_at(f["rust"], 186, 1))], 1)),
    }
    argv = sys.argv[1:]
    mas = "--mas" in argv
    # --theme light: the same scenes in the light theme, written as
    # <scene>-light.png for the website's light colour scheme (#921).
    suffix = ""
    if "--theme" in argv:
        i = argv.index("--theme")
        if argv[i + 1:i + 2] != ["light"] or mas:
            raise SystemExit("--theme takes only 'light' and does not combine with --mas")
        del argv[i:i + 2]
        suffix = "-light"
        for s in scenes.values():
            s["theme"] = "light"
    locales = []
    if "--all-locales" in argv:
        locales = sorted(p.name for p in (ROOT / "locales").iterdir() if p.is_dir())
    while "--locale" in argv:
        i = argv.index("--locale")
        locales.append(argv[i + 1])
        del argv[i:i + 2]
    want = [a for a in argv if not a.startswith("--")]
    unknown = [n for n in want if n not in scenes]
    if unknown:
        raise SystemExit(f"unknown scene: {', '.join(unknown)}; scenes: {', '.join(scenes)}")
    global LOCALE
    if not mas:
        want = want or list(scenes)
        LOCALE = locales[0] if locales else "en-US"
        cwebp = shutil.which("cwebp")
        if set(want) & set(WEB_SCENES) and not cwebp:
            raise SystemExit("the README and website images need cwebp: brew install webp")
        for name in want:
            s = scenes[name]
            run(name, f, s["theme"], s["sess"], OUT / f"{name}{suffix}.png", act=s.get("act"))
        if "markdown" in want and not suffix:
            # The README's top image: the same pixels, lossless (#422).
            subprocess.run([cwebp, "-quiet", "-lossless", "-z", "9", "-metadata", "none",
                            str(OUT / "markdown.png"), "-o", str(OUT / "markdown.webp")], check=True)
            print(f"markdown: {(OUT / 'markdown.webp').relative_to(ROOT)}")
        for name in (n for n in want if n in WEB_SCENES):
            # The website's copies (#918): two widths, lossy, alpha kept.
            for width in (800, 1600):
                out = OUT / f"{name}{suffix}-{width}.webp"
                subprocess.run([cwebp, "-quiet", "-q", "78", "-m", "6", "-alpha_q", "90",
                                "-resize", str(width), "0", "-metadata", "none",
                                str(OUT / f"{name}{suffix}.png"), "-o", str(out)], check=True)
                print(f"{name}: {out.relative_to(ROOT)}")
        site = ROOT / "website/screenshots"
        if site.is_dir() and LOCALE == "en-US":
            for name in want:
                shutil.copy(OUT / f"{name}{suffix}.png", site / f"{name}{suffix}.png")
    else:
        want = want or MAS_SCENES
        for LOCALE in locales or ["en-US"]:
            out = ROOT / "store/mas" / store_code(LOCALE) / "screenshots"
            out.mkdir(parents=True, exist_ok=True)
            for name in want:
                s = scenes[name]
                n = MAS_SCENES.index(name) + 1 if name in MAS_SCENES else 9
                run(name, f, s["theme"], s["sess"], out / f"{n}-{name}.png", size=MAS_SIZE,
                    act=s.get("act"))
    shutil.rmtree(work)


WINID = Path(os.environ.get("TEXT3_WINID", Path(tempfile.gettempdir()) / "text3-winid"))
FLATTEN = Path(tempfile.gettempdir()) / "text3-flatten"
if __name__ == "__main__":
    for tool, src in ((WINID, "winid.swift"), (FLATTEN, "flatten.swift")):
        src = Path(__file__).with_name(src)
        if not tool.exists() or tool.stat().st_mtime < src.stat().st_mtime:
            subprocess.run(["swiftc", "-O", str(src), "-o", str(tool)], check=True)
    main()
