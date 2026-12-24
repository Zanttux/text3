#!/usr/bin/env python3
"""Generate website/index.html (English only, owner decision #105).
Brand: docs/BRAND.md (neutral white/gray surfaces, ink text, green accent
only outside the unchanged lockup, system fonts, no slogans).
Run: python3 website/build.py"""
import html
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = "https://github.com/Zanttux/text3"
API_RELEASES = "https://api.github.com/repos/Zanttux/text3/releases?per_page=30"
SITE = "https://zanttux.github.io/text3/"
NIGHTLY = REPO + "/releases/tag/nightly"
MS_STORE = "https://apps.microsoft.com/detail/9PN9HLX007P7"
# Mac App Store: set to "https://apps.apple.com/app/id6840298000" once the
# listing is live (#856); while None the page says "coming soon", no link.
MAC_STORE = None
# Release tags only: v1.2.3. Not nightly, not v1.2.3-rc1, not peeled
# "v1.2.3^{}" refs; ASCII digits only.
TAG_RE = re.compile(r"v(\d+)\.(\d+)\.(\d+)", re.ASCII)
USER_AGENT = "text3-website-build"
# The editor comparison, written by scripts/bench/report.py (#739).
SCOREBOARD = os.path.join(HERE, "..", "docs", "performance", "scoreboard.json")


def release_key(tag):
    """Sort key of a release tag, or None if `tag` is not vX.Y.Z."""
    m = TAG_RE.fullmatch(tag)
    return tuple(int(n) for n in m.groups()) if m else None


def newest_first(tags):
    """The vX.Y.Z tags among `tags`, newest first; others are ignored."""
    return sorted({t for t in tags if release_key(t)}, key=release_key, reverse=True)


def tags_from_api(releases):
    """Tags of published (non-draft) releases with files, from the GitHub
    releases API's JSON list. Pre-releases count: every Text³ release is one."""
    return [r.get("tag_name", "") for r in releases if not r.get("draft") and r.get("assets")]


def tags_from_refs(text):
    """Tag names from `git ls-remote --tags` or `git tag --list` output."""
    names = []
    for line in text.splitlines():
        ref = line.split("\t")[-1].strip()
        names.append(ref[len("refs/tags/"):] if ref.startswith("refs/tags/") else ref)
    return names


def fetch(url, method="GET"):
    req = urllib.request.Request(url, method=method, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=30) as r:
        return r.read() if method == "GET" else b""


def has_files(tag):
    """True if the release of `tag` is published with its files. Every
    release carries SHA256SUMS; a tag without a release has none."""
    try:
        fetch(f"{REPO}/releases/download/{tag}/SHA256SUMS", method="HEAD")
        return True
    except urllib.error.HTTPError as err:
        if err.code == 404:
            return False
        raise


def git(*args):
    env = dict(os.environ, GIT_TERMINAL_PROMPT="0")  # never wait for a password
    return subprocess.run(["git", *args], capture_output=True, text=True, timeout=30, check=True, env=env).stdout


def latest_release(errors):
    """(tag, source) of the newest published release, read when the site is
    built (#587), or None; each failed source is appended to `errors`.

    GitHub's /releases/latest skips pre-releases, and every Text³ release is
    one, so the page links the tag itself. Order: the releases API; then the
    repository's tags (the Pages checkout is shallow and has none) and the
    local clone's, each tag checked for a published release with files,
    because some tags (v0.1.0 to v0.2.1) have no release."""
    try:
        tags = newest_first(tags_from_api(json.loads(fetch(API_RELEASES))))
        if tags:
            return tags[0], "api"
        errors.append(("api", "no published vX.Y.Z release with files"))
    except Exception as err:  # noqa: BLE001 - reported, then the next source
        errors.append(("api", repr(err)))
    for source, args in (
        ("remote", ("ls-remote", "--tags", "--refs", REPO + ".git", "v*")),
        ("local", ("-C", HERE, "tag", "--list", "v*")),
    ):
        try:
            tags = newest_first(tags_from_refs(git(*args)))
            for tag in tags:
                if has_files(tag):
                    return tag, source
            errors.append((source, f"no tag with a published release among {tags}"))
        except subprocess.CalledProcessError as err:
            errors.append((source, f"{err}: {err.stderr.strip()}"))
        except Exception as err:  # noqa: BLE001 - reported, then the next source
            errors.append((source, repr(err)))
    return None


def resolve_release():
    """(tag, source); exits with every source's error if none gives one."""
    env = os.environ.get("TEXT3_RELEASE_TAG")
    if env:
        if not release_key(env):
            raise SystemExit(f"website/build.py: TEXT3_RELEASE_TAG={env!r} is not vX.Y.Z")
        return env, "env"
    errors = []
    found = latest_release(errors)
    if found:
        return found
    for source, msg in errors:
        print(f"website/build.py: {source}: {msg}", file=sys.stderr)
    raise SystemExit("website/build.py: no published vX.Y.Z release found (set TEXT3_RELEASE_TAG)")


T = {
    "en": {
        "lang": "en", "root": "",
        "title": "Text³ — open-source text editor",
        "desc": "Text³ is a free, open-source text editor for text, code, Markdown and data. It runs natively and works offline.",
        "nav": ["Philosophy", "Features", "Download", "Privacy", "About"],
        "hero_h": "A native, open-source editor for text, code, Markdown and data.",
        "product": "Text³",
        "platforms": ["Download for Windows", "Download for macOS", "Download for Linux"],
        "skip": "Skip to content",
        "navigation": "Main navigation",
        "github": "GitHub", "privacy_file": "PRIVACY.md", "sponsor": "Sponsor",
        "featured": "Featured on ProductsBoost",
        "cta": "Download Text³ {version}", "src": "Source on GitHub",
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
        "stats_h": "Measured, not claimed",
        "stats_label": "Rank {rank} of {of} · {os} · {test}",
        "stats_more": "Lower is better. Every test, every system and every editor below.",
        "stats": [("macOS", "Open a 100 MB file"), ("Windows", "Memory, 100 MB file"),
                  ("Linux", "Start-up"), ("Windows", "Open a 10 MB file")],
        "type_label": "Markdown typed in Text³",
        "perf_all": "All numbers",
        "perf_lower": "Lower is better. The green bar is Text³; the gray bar is the best other editor, or the next one where Text³ is first.",
        "feats": [
            ("Editing", "Tabs, split views, multiple cursors, macros and folding. Configurable shortcuts with a Notepad++ preset."),
            ("Find and replace", "Search with regular expressions in one file or across a folder, with a preview before Replace All."),
            ("Markdown", "Side-by-side preview, tables, task lists, local images and an outline. No document scripts or network loads."),
            ("Data and logs", "JSON and YAML trees with validation, a CSV grid, file comparison and a log viewer for files of any size."),
            ("Languages", "Syntax highlighting for 39 languages, including embedded code. Interface translations in 26 languages."),
            ("Comfort", "Light, dark, high-contrast and terminal themes, your own font, session restore and portable mode."),
        ],
        "perf_h": "Fast and light",
        "perf_p": "Text³’s rank in every test from the latest editor comparisons. Large-file checks also run on Linux, Windows and macOS with every change.",
        "perf_caption": "Latest runs: {runs} · Text³ {version}",
        "perf_editors": "{n} editors",
        "perf_rank": "Rank {rank} of {of}:",
        "perf_of": "of {of}",
        "perf_reason": "Reason {n}",
        "perf_why": "Where Text³ is third or lower, and why",
        "perf_more": "Method, machine, versions and all numbers",
        "shots_h": "Screenshots",
        "shots": [("markdown.png", "Markdown source and preview with a Mermaid diagram"), ("editor.png", "Editor with tabs and syntax highlighting"), ("split.png", "Split editor"), ("log.png", "Log viewer with a filter")],
        "dl_h": "Download",
        "dl_release": ("The latest release is", "Text³ {version}", ". Its page lists the changes and has the files below."),
        "dl_nightly": ("The", "nightly build", "is made automatically from every change. It has the newest work and has been tested less."),
        "dl_head": ["System", "Installer", "Portable"],
        "dl_rows": [
            ("Windows 10/11 (x64)", "text3-…-windows-x86_64-setup.exe", "text3-…-windows-x86_64-portable.zip"),
            ("Windows 11 (Arm64)", "text3-…-windows-aarch64-setup.exe", "text3-…-windows-aarch64-portable.zip"),
            ("macOS 11+ (Apple Silicon)", "text3-…-macos-aarch64.dmg", "text3-…-macos-aarch64-portable.zip"),
            ("macOS 11+ (Intel)", "text3-…-macos-x86_64.dmg", "text3-…-macos-x86_64-portable.zip"),
            ("Linux (x86-64)", "text3_…_amd64.deb", "text3-…-linux-x86_64-portable.tar.xz"),
            ("Linux (Arm64)", "text3_…_arm64.deb", "text3-…-linux-aarch64-portable.tar.xz"),
        ],
        "dl_sign": [
            ("macOS", "signed with an Apple Developer ID and notarized by Apple, so it opens normally."),
            ("Windows", "not code-signed yet. SmartScreen may warn on the first start: choose More info, then Run anyway."),
            ("Linux", "not signed."),
        ],
        "dl_support_p": "The free download above is always on GitHub, with every feature.",
        "dl_support": "Support build: same features, installs and updates through the store; buying it supports development.",
        "dl_ms": "Microsoft Store",
        "dl_mac": "Mac App Store",
        "dl_soon": "coming soon",
        "dl_check": "Each file has a SHA-256 checksum next to it. Text³ is tested by hand on macOS and Windows 11; Linux, and the Intel Mac, Windows Arm64 and Linux Arm64 builds, are built natively and tested automatically on every change but have not yet been tried by a person.",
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


def load_scoreboard(path=SCOREBOARD):
    """docs/performance/scoreboard.json; the site is not built without it."""
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        sys.exit("website/build.py: docs/performance/scoreboard.json is missing; "
                 "run scripts/bench/report.py")


def issue_links(text):
    """Escape text and link its #123 issue references."""
    return re.sub(r"#(\d+)", lambda m: f'<a href="{REPO}/issues/{m.group(1)}">#{m.group(1)}</a>',
                  e(text))


def nb(value):
    """A value and its unit on one line."""
    return e(value).replace(" ", "&nbsp;")


def score_cell(t, c):
    """One result: the rank (disc for 1st, ring for 2nd, grey ring below)
    with the rank also in text for screen readers, the value, and the
    best or next editor; a numbered link to the reason when there is one."""
    if not c:
        return "<span class=\"other\">–</span>"
    rank = c["rank"]
    cls = "r1" if rank == 1 else "r2" if rank == 2 else "rn"
    mark = ""
    if c.get("reason"):
        k = c["reason"]
        mark = (f'<sup><a href="#why-{k}" aria-label="{e(t["perf_reason"].format(n=k))}">'
                f"{k}</a></sup>")
    return (f'<span class="rank {cls}" aria-hidden="true">{rank}</span>'
            f'<span class="val"><span class="vh">{e(t["perf_rank"].format(rank=rank, of=c["of"]))} </span>'
            f'<strong>{nb(c["value"])}</strong>{mark} '
            f'<span class="of" aria-hidden="true">{e(t["perf_of"].format(of=c["of"]))}</span>'
            f'<span class="other">{e(c["other_word"])}: {e(c["other"])} {nb(c["other_value"])}</span>'
            "</span>")


def speed_section(t, sb):
    """The editor comparison as a table (cards on narrow screens) and the
    reasons under it, from scoreboard.json; no number is written here."""
    systems = sb["systems"]
    runs = ", ".join(f"{s['name']} {s['date']}" for s in systems)
    versions = " / ".join(dict.fromkeys(s["version"] for s in systems if s.get("version")))
    caption = t["perf_caption"].format(runs=runs, version=versions)

    def sub(s):
        return f"{e(t['perf_editors'].format(n=s['editors']))} · {e(s['machine'])}"

    head = "".join(f'<th scope="col">{e(s["name"])}<span class="sub">{sub(s)}</span></th>'
                   for s in systems)
    body = "".join(
        f'<tr><th scope="row">{e(row)}</th>'
        + "".join(f"<td>{score_cell(t, s['cells'].get(row))}</td>" for s in systems)
        + "</tr>"
        for row in sb["rows"])
    cards = "".join(
        f'<section class="os"><h3>{e(s["name"])}</h3><p class="sub">{sub(s)} · {e(s["date"])}</p><dl>'
        + "".join(f"<div><dt>{e(row)}</dt><dd>{score_cell(t, s['cells'].get(row))}</dd></div>"
                  for row in sb["rows"])
        + "</dl></section>"
        for s in systems)
    why = "".join(f'<li id="why-{i}"><strong>{e(r["system"])} · {e(r["row"])}:</strong> '
                  f"{issue_links(r['text'])}</li>"
                  for i, r in enumerate(sb["reasons"], 1))
    out = (f'<table class="score"><caption>{e(caption)}</caption>'
           f'<thead><tr><td></td>{head}</tr></thead><tbody>{body}</tbody></table>'
           f'<p class="score-cap">{e(caption)}</p><div class="score-cards">{cards}</div>')
    if why:
        out += f'<h3 class="why-h">{e(t["perf_why"])}</h3><ol class="why">{why}</ol>'
    return out

FEATURE_SHOTS = (
    ("split.png", "Split editor with two files side by side", "left top"),
    ("find.png", "Find and replace with a preview of the changes", "center top"),
    ("markdown.png", "Markdown source with a live preview", "right top"),
    ("csv.png", "A CSV file shown as a grid", "left top"),
    None,
    None,
)

# Drawn here, no text: coloured code tokens for Languages (width in ch, colour
# class) and one swatch per theme for Comfort (page, text, accent).
TOKEN_LINES = (
    ((4, "k"), (7, "f"), (3, "p")),
    ((0, ""), (3, "k"), (5, "v"), (2, "p"), (6, "s")),
    ((0, ""), (3, "k"), (9, "c")),
    ((0, ""), (8, "f"), (2, "p"), (4, "n"), (2, "p")),
    ((4, "k"), (6, "v"), (2, "p"), (7, "s")),
)
THEME_SWATCHES = (("#ffffff", "#25251f", "#788b53"), ("#1a1a1a", "#f4f4f4", "#a3b77a"),
                  ("#000000", "#ffffff", "#ffff00"), ("#0c0c0c", "#33ff66", "#33ff66"))


def feature_visual(i, r):
    if i == 4:
        lines = "".join("<p>" + "".join(
            f'<i class="t-{c or "x"}" style="width:{w}ch"></i>' for w, c in line) + "</p>"
            for line in TOKEN_LINES)
        return f'<div class="visual art code" aria-hidden="true">{lines}</div>'
    if i == 5:
        sw = "".join(
            f'<span style="background:{bg};color:{fg}"><b style="background:{ac}"></b>'
            f'<i style="background:{fg}"></i><i style="background:{fg}"></i></span>'
            for bg, fg, ac in THEME_SWATCHES)
        return f'<div class="visual art themes" aria-hidden="true">{sw}</div>'
    return (f'<figure class="visual"><img src="{r}screenshots/{FEATURE_SHOTS[i][0]}" '
            f'alt="{e(FEATURE_SHOTS[i][1])}" width="1600" height="1200" loading="lazy" '
            f'style="object-position:{FEATURE_SHOTS[i][2]}"></figure>')


def num(value):
    """The number in a scoreboard value such as '321 ms' or '9.4 ms'."""
    return float(value.split()[0].replace(",", ""))


def bar_cell(t, sys_name, c):
    """One system's result as two bars on a shared scale: Text³ (green) and
    the best or next editor (gray). Widths come from the two values."""
    if not c:
        return ""
    mine, other = num(c["value"]), num(c["other_value"])
    top = max(mine, other) or 1
    cls = "r1" if c["rank"] == 1 else "r2" if c["rank"] == 2 else "rn"
    mark = ""
    if c.get("reason"):
        k = c["reason"]
        mark = (f'<sup><a href="#why-{k}" aria-label="{e(t["perf_reason"].format(n=k))}">'
                f"{k}</a></sup>")
    return (f'<div class="bars"><p class="bars-h"><span class="rank {cls}" aria-hidden="true">{c["rank"]}</span>'
            f'<span class="os-name">{e(sys_name)}</span>'
            f'<span class="vh"> {e(t["perf_rank"].format(rank=c["rank"], of=c["of"]))}</span>'
            f'<span class="of" aria-hidden="true">{e(t["perf_of"].format(of=c["of"]))}</span>{mark}</p>'
            f'<div class="bar-row"><span class="who">Text³</span>'
            f'<span class="bar" aria-hidden="true"><i class="me" style="width:{mine / top * 100:.1f}%"></i></span>'
            f'<strong class="v">{nb(c["value"])}</strong></div>'
            f'<div class="bar-row"><span class="who">{e(c["other"])}</span>'
            f'<span class="bar" aria-hidden="true"><i style="width:{other / top * 100:.1f}%"></i></span>'
            f'<span class="v">{nb(c["other_value"])}</span></div></div>')


def bars_section(t, sb):
    """One row per test, one bar pair per system."""
    out = []
    for row in sb["rows"]:
        cells = "".join(bar_cell(t, s["name"], s["cells"].get(row)) for s in sb["systems"])
        out.append(f'<div class="test"><h3>{e(row)}</h3><div class="bars-set">{cells}</div></div>')
    return f'<div class="tests">{"".join(out)}</div>'


def stats_strip(t, sb):
    """Big numbers from named cells of the comparison; nothing typed in."""
    by = {s["name"]: s for s in sb["systems"]}
    items = []
    for os_name, row in t["stats"]:
        c = by.get(os_name, {}).get("cells", {}).get(row)
        if not c:
            continue
        label = t["stats_label"].format(rank=c["rank"], of=c["of"], os=os_name, test=row)
        items.append(f'<li><strong>{nb(c["value"])}</strong><span>{e(label)}</span></li>')
    return "".join(items)


# Original Text³ feature drawings by Codex, MPL-2.0. Simple geometric
# paths authored here from each feature's meaning; no icon library.
FEATURE_ICONS = (
    '<path d="M4 5h16v14H4zM4 9h16M12 9v10M7 7h1"/>',
    '<circle cx="10" cy="10" r="6"/><path d="m15 15 5 5M7 10h6M10 7v6"/>',
    '<path d="M4 4h16v16H4zM7 15V9l3 3 3-3v6M17 9v6m-2-2 2 2 2-2"/>',
    '<path d="M7 4H4v16h3M17 4h3v16h-3M9 8h6M9 12h6M9 16h3"/>',
    '<path d="m8 6-5 6 5 6m8-12 5 6-5 6M14 4l-4 16"/>',
    '<circle cx="12" cy="12" r="8"/><path d="M12 4v16M12 8h6M12 12h8M12 16h6"/>',
)


def feature_icon(index):
    return ('<svg class="feature-icon" viewBox="0 0 24 24" width="28" height="28" '
            'aria-hidden="true" focusable="false">' + FEATURE_ICONS[index] + '</svg>')

def page(t, tag, sb=None):
    mac = (f'<a href="{MAC_STORE}">{e(t["dl_mac"])}</a>. {e(t["dl_support"])}' if MAC_STORE
           else f'{e(t["dl_mac"])}: {e(t["dl_soon"])}')
    sb = sb if sb is not None else load_scoreboard()
    r = t["root"]
    release = REPO + "/releases/tag/" + tag
    cta = t["cta"].replace("{version}", tag[1:])
    dl_release = (t["dl_release"][0], t["dl_release"][1].replace("{version}", tag[1:]), t["dl_release"][2])
    ids = ["philosophy", "features", "download", "privacy", "made"]
    nav = "".join(f'<a href="#{i}">{e(n)}</a>' for i, n in zip(ids, t["nav"]))
    feats = "".join(
        f'<article class="card">{feature_visual(i, r)}<div class="card-text">{feature_icon(i)}'
        f"<h3>{e(h)}</h3><p>{e(p)}</p></div></article>"
        for i, (h, p) in enumerate(t["feats"]))
    platforms = "".join(f'<a class="btn" href="{REPO}/releases/latest">{e(label)}</a>'
                        for label in t["platforms"])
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
<meta property="og:title" content="{e(t['product'])}">
<meta property="og:description" content="{e(t['desc'])}">
<meta property="og:url" content="{SITE}">
<meta property="og:image" content="{SITE}social-preview.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="{r}favicon.ico" sizes="32x32">
<link rel="icon" href="{r}favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="{r}apple-touch-icon.png">
<link rel="manifest" href="{r}manifest.webmanifest">
<link rel="stylesheet" href="{r}style.css">
</head>
<body>
<a class="skip" href="#content">{e(t['skip'])}</a>
<header class="top"><div class="wrap">
  <a class="brand" href="./">{e(t['product'])}</a>
  <nav class="top" aria-label="{e(t['navigation'])}">{nav}</nav>
</div></header>
<main id="content">
<section class="hero band">
  <div class="wrap hero-grid">
    <div class="hero-copy">
      <img class="lockup" src="{r}text3-lockup-dark.svg" alt="{e(t['product'])}" width="300" height="89">
      <h1>{e(t['hero_h'])}</h1>
      <div class="cta">{platforms}</div>
      <p class="note">{e(t['cta_note'])} <a href="{REPO}">{e(t['src'])}</a></p>
    </div>
    <div class="stage">
      <figure class="hero-shot"><img src="{r}screenshots/{t['shots'][0][0]}" alt="{e(t['shots'][0][1])}" width="1600" height="1200" fetchpriority="high"></figure>
      <div class="typing" role="img" aria-label="{e(t['type_label'])}: # Notes, - [x] Ship **today**">
        <div class="tab">notes.md</div>
        <div class="line"><b>1</b><code><span class="h">#</span> Notes</code></div>
        <div class="line"><b>2</b><code class="typed"><span class="m">-</span> <span class="m">[x]</span> Ship <span class="m">**</span><em>today</em><span class="m">**</span></code></div>
      </div>
    </div>
  </div>
</section>

<section class="stats band-light" aria-label="{e(t['stats_h'])}">
  <div class="wrap">
    <h2 class="vh">{e(t['stats_h'])}</h2>
    <ul class="stat-list">{stats_strip(t, sb)}</ul>
    <p class="stat-more"><a href="#speed">{e(t['stats_more'])}</a></p>
  </div>
</section>

<div class="wrap rest">
<section id="speed" class="reveal">
  <h2>{e(t['perf_h'])}</h2>
  <p>{e(t['perf_p'])}</p>
  <p class="lower">{e(t['perf_lower'])}</p>
  {bars_section(t, sb)}
  <details class="all"><summary>{e(t['perf_all'])}</summary>
  {speed_section(t, sb)}
  </details>
  <p><a href="{REPO}/blob/main/docs/PERFORMANCE.md">{e(t['perf_more'])}</a></p>
</section>

<section id="features" class="reveal">
  <h2>{e(t['feat_h'])}</h2>
  <div class="cards">{feats}</div>
</section>

<section id="philosophy" class="reading reveal">
  <h2>{e(t['phil_h'])}</h2>
  <div>{phil}</div>
</section>

<section id="download" class="reveal">
  <h2>{e(t['dl_h'])}</h2>
  <p>{e(dl_release[0])} <a href="{release}">{e(dl_release[1])}</a>{e(dl_release[2])}</p>
  <p><a class="release-link" href="{release}">{e(cta)}</a></p>
  <div class="table-scroll" tabindex="0" role="region" aria-label="{e(t['dl_h'])}"><table class="dl"><thead><tr><th>{e(t['dl_head'][0])}</th><th>{e(t['dl_head'][1])}</th><th>{e(t['dl_head'][2])}</th></tr></thead><tbody>{rows}</tbody></table></div>
  <div class="warn"><ul>{sign}</ul><p>{e(t['dl_check'])}</p></div>
  <p class="stores">{e(t['dl_support_p'])}<br><a href="{MS_STORE}">{e(t['dl_ms'])}</a>. {e(t['dl_support'])}<br>{mac}</p>
  <p class="nightly">{e(t['dl_nightly'][0])} <a href="{NIGHTLY}">{e(t['dl_nightly'][1])}</a> {e(t['dl_nightly'][2])}</p>
</section>

<div class="information">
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
</div>
</div>
</main>
<footer><div class="wrap">{e(t['footer'])} <a href="{REPO}">{e(t['github'])}</a> · <a href="{REPO}/blob/main/PRIVACY.md">{e(t['privacy_file'])}</a> · <a href="https://github.com/sponsors/Zanttux">{e(t['sponsor'])}</a><p class="featured"><a href="https://productsboost.com/p/text3" target="_blank" rel="noopener"><img src="https://productsboost.com/badge.svg" alt="{e(t['featured'])}" width="220" height="54"></a></p></div></footer>
</body>
</html>
"""

def main():
    tag, source = resolve_release()
    print(f"release {tag} (from {source})")
    for key, out in (("en", "index.html"),):
        path = os.path.join(HERE, out)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(page(T[key], tag))
        print(path)


if __name__ == "__main__":
    main()
