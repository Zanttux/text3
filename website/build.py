#!/usr/bin/env python3
"""Generate website/index.html (English only, owner decision #105).
Brand: docs/BRAND.md (neutral white/gray surfaces, ink text, green accent
only, lockup on white, system fonts, no slogans).
Run: python3 website/build.py"""
import html
import os
import re
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = "https://github.com/Zanttux/text3"
SITE = "https://zanttux.github.io/text3/"
NIGHTLY = REPO + "/releases/tag/nightly"
TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")


def newest_tag(names):
    """The highest vX.Y.Z among `names` (other tags ignored), or None."""
    tags = [(tuple(int(n) for n in m.groups()), m.group(0)) for m in map(TAG_RE.match, names) if m]
    return max(tags)[1] if tags else None


def latest_release():
    """Tag of the newest release, read when the site is built (#587).

    GitHub's /releases/latest skips pre-releases, and every Text³ release is
    one, so the page links the tag itself. The remote is asked first (the
    Pages checkout is shallow and has no tags), then the local clone."""
    for cmd in (
        ["git", "ls-remote", "--tags", "--refs", REPO + ".git", "v*"],
        ["git", "-C", HERE, "tag", "--list", "v*"],
    ):
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=30, check=True).stdout
        except (OSError, subprocess.SubprocessError):
            continue
        tag = newest_tag(line.split("refs/tags/")[-1].strip() for line in out.splitlines())
        if tag:
            return tag
    return None


RELEASE_TAG = os.environ.get("TEXT3_RELEASE_TAG") or latest_release()
if not RELEASE_TAG or not TAG_RE.match(RELEASE_TAG):
    raise SystemExit("website/build.py: no vX.Y.Z release tag found (set TEXT3_RELEASE_TAG)")
VERSION = RELEASE_TAG[1:]
RELEASE = REPO + "/releases/tag/" + RELEASE_TAG

T = {
    "en": {
        "lang": "en", "root": "",
        "title": "Text³ — open-source text editor",
        "desc": "Text³ is a free, open-source text editor for text, code, Markdown and data. It runs natively and works offline.",
        "nav": ["Philosophy", "Features", "Download", "Privacy", "About"],
        "hero_h": "A native, open-source text editor",
        "hero_sub": "For everyday text, code, configuration files, Markdown and data.",
        "cta": f"Download Text³ {VERSION}", "src": "Source on GitHub",
        "cta_note": "Pre-alpha. Free for everyone, every feature included.",
        "phil_h": "Philosophy",
        "phil": [
            "Text³ is a file editor, not a project tool. You open a file and edit it. The Markdown preview and the views for structured data sit beside the text, and you can close them at any time.",
            "The window holds tabs, the editor, a menu and a status bar. Other panels appear only when you open them, and the editor has no built-in AI features.",
            "Large changes are shown before they happen: Replace All has a preview, and Replace in Files keeps the previous version of each file in local history.",
            "Your work stays on your computer. Text³ works offline and needs no account; the Privacy section below has the details.",
            "Every feature is free for everyone. The code is open source under the Mozilla Public License 2.0 and developed in public on GitHub, where the plans and decisions behind it can be read.",
        ],
        "feat_h": "What it does",
        "feats": [
            ("Editing", "Tabs and a split view, multiple cursors, macros and folding. Keyboard shortcuts can be changed, and a Notepad++ preset is included."),
            ("Find and replace", "Search with regular expressions in one file or across a folder, with a preview before Replace All."),
            ("Markdown", "Source and preview side by side, with tables, task lists, local images and an outline. Nothing in a document runs or loads from the network."),
            ("Data and logs", "Tree views and validation for structured formats such as JSON and YAML, a CSV grid, side-by-side comparison, and a log viewer that opens files of any size."),
            ("Languages", "Highlighting for 39 languages, including languages inside others, such as JavaScript in HTML or code blocks in Markdown. The interface is in 26 languages."),
            ("Comfort", "Light, dark, high-contrast and bundled terminal themes and your own font. Sessions are restored, and a portable mode runs from a USB stick."),
        ],
        "perf_h": "Fast and light",
        "perf_p": "Measured, not claimed: on a Mac, Text³ shows its window sooner than TextEdit, CotEditor and VS Code, with a fraction of VS Code's memory. Every CI run also measures large files on Linux, Windows and macOS, so a slowdown is noticed.",
        "perf_alt": "Time to first window: Text³ compared with other editors",
        "perf_more": "Method, machine, versions and all numbers",
        "shots_h": "Screenshots",
        "shots": [("markdown.png", "Markdown source and preview with a Mermaid diagram"), ("editor.png", "Editor with tabs and syntax highlighting"), ("split.png", "Split editor"), ("log.png", "Log viewer with a filter")],
        "dl_h": "Download",
        "dl_release": ("The latest release is", f"Text³ {VERSION}", ". Its page lists the changes and has the files below."),
        "dl_nightly": ("The", "nightly build", "is made automatically from every change. It has the newest work and has been tested less."),
        "dl_head": ["System", "Installer", "Portable"],
        "dl_rows": [
            ("Windows 10/11 (x64)", "text3-…-windows-x86_64-setup.exe", "text3-…-windows-x86_64-portable.zip"),
            ("macOS 11+ (Apple Silicon)", "text3-…-macos-aarch64.dmg", "text3-…-macos-aarch64-portable.zip"),
            ("Linux (x86-64)", "text3_…_amd64.deb", "text3-…-linux-x86_64-portable.tar.xz"),
        ],
        "dl_sign": [
            ("macOS", "signed with an Apple Developer ID and notarized by Apple, so it opens normally."),
            ("Windows", "not code-signed yet. SmartScreen may warn on the first start: choose More info, then Run anyway."),
            ("Linux", "not signed."),
        ],
        "dl_check": "Each file has a SHA-256 checksum next to it. Text³ is tested by hand on macOS and Windows 11; Linux is built and tested automatically on every change but has not yet been tried by a person.",
        "priv_h": "Privacy",
        "priv_p": "Text³ works offline by default and collects no telemetry. There are no accounts or ads. File contents never leave your computer. The only network use is an update check you can turn on, which asks GitHub whether a newer version exists; the store versions have none.",
        "made_h": "About the project",
        "made_p": "Text³ is written by Claude, an AI model by Anthropic, working as the developer under the direction of the project's founder, who decides what it becomes. Every change goes through automated tests on each supported operating system before it is merged, and the work is public on GitHub.",
        "support_h": "Support",
        "support_p": "Text³ is free, and stays free with every feature for everyone. Bug reports and translations are welcome on GitHub.",
        "issues": "Report a problem or suggest an idea",
        "footer": "Text³ is free software under the Mozilla Public License 2.0.",
    }

}

def e(s):
    return html.escape(s, quote=True)

def page(t):
    r = t["root"]
    ids = ["philosophy", "features", "download", "privacy", "made"]
    nav = "".join(f'<a href="#{i}">{e(n)}</a>' for i, n in zip(ids, t["nav"]))
    feats = "".join(f"<div><h3>{e(h)}</h3><p>{e(p)}</p></div>" for h, p in t["feats"])
    shots = "".join(
        f'<figure><img src="{r}screenshots/{f}" alt="{e(c)}" loading="lazy" width="1200" height="800"><figcaption>{e(c)}</figcaption></figure>'
        for f, c in t["shots"]
    )
    sign = "".join(f"<li><strong>{e(a)}</strong>: {e(b)}</li>" for a, b in t["dl_sign"])
    rows = "".join(f"<tr><td>{e(a)}</td><td><code>{e(b)}</code></td><td><code>{e(c)}</code></td></tr>" for a, b, c in t["dl_rows"])
    phil = "".join(f"<p>{e(p)}</p>" for p in t["phil"])
    return f"""<!doctype html>
<html lang="{t['lang']}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(t['title'])}</title>
<meta name="description" content="{e(t['desc'])}">
<link rel="canonical" href="{SITE}">
<meta property="og:type" content="website">
<meta property="og:title" content="Text³">
<meta property="og:description" content="{e(t['desc'])}">
<meta property="og:url" content="{SITE}">
<meta property="og:image" content="{SITE}social-preview.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="{r}favicon-32.png" sizes="32x32" type="image/png">
<link rel="icon" href="{r}icon-192.png" sizes="192x192" type="image/png">
<link rel="apple-touch-icon" href="{r}apple-touch-icon.png">
<link rel="stylesheet" href="{r}style.css">
</head>
<body>
<header class="top"><div class="wrap">
  <a class="brand" href="./">Text³</a>
  <nav class="top">{nav}</nav>
</div></header>
<main class="wrap">
<section class="hero">
  <img class="lockup" src="{r}text3-lockup.svg" alt="Text³" width="440" height="276">
  <h1>{e(t['hero_h'])}</h1>
  <p class="lede">{e(t['hero_sub'])}</p>
  <div class="cta">
    <a class="btn" href="{RELEASE}">{e(t['cta'])}</a>
    <a class="btn ghost" href="{REPO}">{e(t['src'])}</a>
  </div>
  <p class="note">{e(t['cta_note'])}</p>
</section>

<section id="philosophy">
  <h2>{e(t['phil_h'])}</h2>
  {phil}
</section>

<section id="features">
  <h2>{e(t['feat_h'])}</h2>
  <div class="grid">{feats}</div>
</section>

<section id="speed">
  <h2>{e(t['perf_h'])}</h2>
  <p>{e(t['perf_p'])}</p>
  <figure class="chart"><img src="performance/compare-window.svg" alt="{e(t['perf_alt'])}" loading="lazy" width="640"></figure>
  <p><a href="{REPO}/blob/main/docs/PERFORMANCE.md">{e(t['perf_more'])}</a></p>
</section>

<section id="screens">
  <h2>{e(t['shots_h'])}</h2>
  <div class="shots">{shots}</div>
</section>

<section id="download">
  <h2>{e(t['dl_h'])}</h2>
  <p>{e(t['dl_release'][0])} <a href="{RELEASE}">{e(t['dl_release'][1])}</a>{e(t['dl_release'][2])}</p>
  <div class="table-scroll"><table class="dl"><thead><tr><th>{e(t['dl_head'][0])}</th><th>{e(t['dl_head'][1])}</th><th>{e(t['dl_head'][2])}</th></tr></thead><tbody>{rows}</tbody></table></div>
  <div class="warn"><ul>{sign}</ul><p>{e(t['dl_check'])}</p></div>
  <p class="nightly">{e(t['dl_nightly'][0])} <a href="{NIGHTLY}">{e(t['dl_nightly'][1])}</a> {e(t['dl_nightly'][2])}</p>
</section>

<section id="privacy">
  <h2>{e(t['priv_h'])}</h2>
  <p>{e(t['priv_p'])}</p>
</section>

<section id="made">
  <h2>{e(t['made_h'])}</h2>
  <p>{e(t['made_p'])}</p>
</section>

<section id="support">
  <h2>{e(t['support_h'])}</h2>
  <p>{e(t['support_p'])} <a href="{REPO}/issues">{e(t['issues'])}</a></p>
</section>
</main>
<footer><div class="wrap">{e(t['footer'])} <a href="{REPO}">GitHub</a> · <a href="{REPO}/blob/main/PRIVACY.md">PRIVACY.md</a> · <a href="https://github.com/sponsors/Zanttux">Sponsor</a></div></footer>
</body>
</html>
"""

for key, out in (("en", "index.html"),):
    path = os.path.join(HERE, out)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(page(T[key]))
    print(path)
