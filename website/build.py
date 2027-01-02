#!/usr/bin/env python3
"""Generate website/index.html, themes.html, extensions.html and the
extensions' .zip files (English only, owner decision #105).
Brand: docs/BRAND.md (neutral white/gray surfaces, ink text, ochre only for
the mark, the one download button and rank-1 discs, green only in links,
system fonts, no slogans). Design: #918. No JavaScript but gallery.js on the
themes page, which is whole without it, and no request to any other site (PRIVACY.md); scripts/test_website_build.py checks both.
Run: python3 website/build.py"""
import html
import http.client
import json
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import compare  # noqa: E402 - beside this file
import extensions  # noqa: E402
import gallery  # noqa: E402

REPO = "https://github.com/Zanttux/text3"
API_RELEASES = "https://api.github.com/repos/Zanttux/text3/releases?per_page=30"
SITE = "https://text3.app/"
THEMES_PAGE = "themes.html"
EXTENSIONS_PAGE = "extensions.html"
SCREEN_URL = (REPO + "/blob/main/docs/BENCHMARKS.md"
              "#the-same-after-1313-and-the-new-default-2027-01-02-1299")
NIGHTLY = REPO + "/releases/tag/nightly"
BREW = "brew install --cask zanttux/text3/text3"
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
# File names of each release, filled from the releases API when it answers;
# main() checks the direct download links against them.
RELEASE_FILES = {}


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


def graphql(query, variables):
    """GitHub's answer to a GraphQL query; needs GITHUB_TOKEN."""
    req = urllib.request.Request(
        "https://api.github.com/graphql", json.dumps({"query": query, "variables": variables}).encode(),
        {"User-Agent": USER_AGENT, "Authorization": "Bearer " + os.environ["GITHUB_TOKEN"]})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)["data"]


LIKES = """query($n: Int!, $after: String) { repository(owner: "Zanttux", name: "text3") { discussion(number: $n) {
comments(first: 100, after: $after) { pageInfo { hasNextPage endCursor }
nodes { databaseId reactionGroups { content reactors { totalCount } } } } } } }"""


def likes(discussion, comments):
    """{comment: its thumbs-up} for the `comments` of a discussion, or {}
    when GitHub does not answer: the page is built without counts then."""
    found, after = {}, None
    try:
        while True:
            page = graphql(LIKES, {"n": discussion, "after": after})["repository"]["discussion"]["comments"]
            for c in page["nodes"]:
                if c["databaseId"] in comments:
                    found[c["databaseId"]] = sum(
                        g["reactors"]["totalCount"] for g in c["reactionGroups"] if g["content"] == "THUMBS_UP")
            after = page["pageInfo"]["endCursor"]
            if not page["pageInfo"]["hasNextPage"]:
                return found
    except (OSError, http.client.HTTPException, KeyError, TypeError, ValueError) as err:
        print(f"::warning::website/build.py: no likes from GitHub ({type(err).__name__})")
        return {}


def add_likes(themes):
    """Each theme's comment link and likes, from themes.json and GitHub."""
    about = gallery.data()
    ids = {t: about["themes"].get(t.file, {}).get("comment") for t in themes}
    counts = likes(about["discussion"], set(filter(None, ids.values()))) if any(ids.values()) else {}
    for t, id in ids.items():
        if id:
            t.comment = f"{REPO}/discussions/{int(about['discussion'])}#discussioncomment-{int(id)}"
            t.likes = counts.get(id, 0)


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
        releases = json.loads(fetch(API_RELEASES))
        for r in releases:
            RELEASE_FILES[r.get("tag_name", "")] = [a.get("name", "") for a in r.get("assets") or []]
        tags = newest_first(tags_from_api(releases))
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
        "title": "Text³ — open-source text editor for Windows, macOS and Linux",
        "desc": "Text³ (text3) is a free, open-source text editor for text, code, Markdown, data and large files on Windows, macOS and Linux. It runs natively and works offline.",
        "nav": ["Speed", "Features", "Download", "About"],
        "product": "Text³",
        "skip": "Skip to content",
        "navigation": "Main navigation",
        "github": "GitHub", "wiki": "Wiki", "themes": "Themes",
        "themes_desc": "Colour themes for the Text³ text editor, free to download.",
        "extensions": "Extensions",
        "extensions_desc": "Extensions for the Text³ text editor: syntax languages, themes and recipes, free to download.",
        "compare": "Compared with {name}",
        "privacy_file": "PRIVACY.md", "sponsor": "Sponsor",
        "featured": "Featured on ProductsBoost",
        "eyebrow": "Free and open source · Windows, macOS, Linux · {version} pre-alpha",
        "hero_h": "A native editor for text, code, Markdown and data.",
        "hero_p": "Works offline. No account, no telemetry, every feature free.",
        "cta": "Download Text³ {version}", "src": "Source on GitHub",
        "hero_alt": "The Text³ window with a file open in the editor",
        "stats_h": "Measured, not claimed",
        "stats_where": "{os} · {nth} of {of}",
        "stats_other": {"next": "Next best: {value} {other}", "best": "Best: {value} {other}"},
        "ordinal": {1: "1st", 2: "2nd", 3: "3rd"}, "ordinal_n": "{n}th",
        "stats_more": "Lower is better. Every test, every system and every editor below.",
        "stats": [("macOS", "Open a 100 MB file"), ("Windows", "Memory, 100 MB file"),
                  ("Linux", "Start-up"), ("Windows", "Open a 10 MB file")],
        "perf_h": "Fast and light",
        "perf_p": "Text³’s rank in every test from the latest editor comparisons. Large-file checks also run on Linux, Windows and macOS with every change.",
        "perf_lower": "Lower is better. The dark bar is Text³; the gray bar is the best other editor, or the next one where Text³ is first.",
        "perf_screen": "The Linux display here is a virtual one. On a real 4K screen the development version is first or second in the six tests run there.",
        "perf_all": "All numbers",
        "perf_caption": "Latest runs: {runs} · Text³ {version}",
        "perf_editors": "{n} editors",
        "perf_rank": "Rank {rank} of {of}:",
        "perf_of": "of {of}",
        "perf_reason": "Reason {n}",
        "perf_why": "Where Text³ is third or lower, and why",
        "perf_more": "Method, machine, versions and all numbers",
        "feat_h": "What it does",
        "feats": [
            ("Editing", "Tabs, split views, multiple cursors, macros and folding. Configurable shortcuts with a Notepad++ preset."),
            ("Find and replace", "Search with regular expressions in one file or across a folder, with a preview before Replace All."),
            ("Markdown", "Side-by-side preview, tables, task lists, local images and an outline. No document scripts or network loads."),
            ("Data and logs", "JSON and YAML trees with validation, a CSV grid, file comparison and a log viewer for files of any size."),
            ("Languages", "Syntax highlighting for 40 languages, including embedded code. Interface translations in 26 languages."),
            ("Comfort", "Light, dark, high-contrast and terminal themes, your own font, session restore and portable mode."),
        ],
        "phil_h": "Philosophy",
        "phil": [
            "Text³ is a file editor, not a project tool. You open a file and edit it. The Markdown preview and the views for structured data sit beside the text, and you can close them at any time.",
            "The window holds tabs, the editor, a menu and a status bar. Other panels appear only when you open them, and the editor has no built-in AI features.",
            "Large changes are shown before they happen: Replace All has a preview, and Replace in Files keeps the previous version of each file in local history.",
            "Your work stays on your computer. Text³ works offline and needs no account; the Privacy section below has the details.",
            "Every feature is free for everyone. The code is open source under the Mozilla Public License 2.0 and developed in public on GitHub, where the plans and decisions behind it can be read.",
        ],
        "dl_h": "Download",
        "dl_release": ("The latest release is", "Text³ {version}", ". Its page lists the changes and every file."),
        "dl_installer": "Installer", "dl_portable": "Portable",
        "dl_other": "{arch}: in the",
        "dl_nightly_word": "nightly build",
        "dl_cards": [
            ("Windows", "Windows 10 and 11", "x64", "Arm64",
             "Not code-signed yet. SmartScreen may warn on the first start: choose More info, then Run anyway."),
            ("macOS", "macOS 11 or later", "Apple silicon", "Intel",
             "Signed with an Apple Developer ID and notarized by Apple, so it opens normally."),
            ("Linux", "Debian, Ubuntu and others", "x86-64", "Arm64", "Not signed."),
        ],
        "dl_check": "Each file has a SHA-256 checksum next to it. Text³ is tested by hand on macOS and Windows 11; Linux, and the Intel Mac, Windows Arm64 and Linux Arm64 builds, are built natively and tested automatically on every change but have not yet been tried by a person.",
        "dl_support": "The same app with the same features, installed and updated by the store.",
        "dl_brew": "With Homebrew:",
        "dl_ms": "Microsoft Store",
        "dl_mac": "Mac App Store",
        "dl_soon": "coming soon",
        "dl_nightly": ("The", "nightly build", "is made automatically from every change. It has the newest work and has been tested less."),
        "priv_h": "Privacy",
        "priv_p": "Text³ works offline by default and collects no telemetry. There are no accounts or ads. File contents never leave your computer. The only network use is an update check you can turn on, which asks GitHub whether a newer version exists; the store versions have none.",
        "priv_more": "Read the privacy policy",
        "made_h": "About the project",
        "made_p": "Text³ is written by Claude, an AI model by Anthropic, working as the developer under the direction of the project's founder, who decides what it becomes. Every change goes through automated tests on each supported operating system before it is merged, and the work is public on GitHub.",
        "support_h": "Support Text³",
        "support_p": "Text³ is free with every feature, and the downloads from GitHub always will be. To support development, sponsor on GitHub; a star helps other people find Text³. Bug reports and translations are welcome.",
        "star": "Star on GitHub", "report": "Report a problem",
        "footer": "Text³ is free software under the Mozilla Public License 2.0.",
    }

}

# Release files linked directly from the Download cards, per system:
# (installer, portable). The names are fixed by scripts/package.py and were
# checked against the v0.2.5 and v0.2.6 releases; main() checks them again
# against the release's file list and links the release page if one is
# missing. Other architectures are only in the nightly build so far.
DL_FILES = {
    "Windows": ("text3-{v}-windows-x86_64-setup.exe", "text3-{v}-windows-x86_64-portable.zip"),
    "macOS": ("text3-{v}-macos-aarch64.dmg", "text3-{v}-macos-aarch64-portable.zip"),
    "Linux": ("text3_{v}_amd64.deb", "text3-{v}-linux-x86_64-portable.tar.xz"),
}

# Screenshots: docs/screenshots/<name>-800.webp and -1600.webp (made with
# cwebp from the PNGs, which stay for the README and the stores).
SHOT_W, SHOT_H = 1600, 1200
FEATURE_SHOTS = (
    ("split", "Split editor with two files side by side"),
    ("find", "Find and replace with a preview of the changes"),
    ("markdown", "Markdown source with a live preview"),
    ("csv", "A CSV file shown as a grid"),
)

# The same editor on the other systems (#375, #900): name, alt text, widths
# of the WebP files, size of the original. Windows is the Microsoft Store
# image, Linux comes from scripts/screenshots/shoot-linux.sh.
PLATFORM_SHOTS = (
    ("windows", "Windows", "Text³ on Windows 11 with two panes side by side", (800, 1600), (1920, 1080)),
    ("linux", "Linux", "Text³ on Linux with a Markdown file and its preview", (800, 1280), (1280, 837)),
)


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


def reason_mark(t, c):
    if not c.get("reason"):
        return ""
    k = c["reason"]
    return f'<sup><a href="#why-{k}" aria-label="{e(t["perf_reason"].format(n=k))}">{k}</a></sup>'


def rank_class(rank):
    return "r1" if rank == 1 else "r2" if rank == 2 else "rn"


def score_cell(t, c):
    """One result: the rank (disc for 1st, ring for 2nd, grey ring below)
    with the rank also in text for screen readers, the value, and the
    best or next editor; a numbered link to the reason when there is one."""
    if not c:
        return "<span class=\"other\">–</span>"
    rank = c["rank"]
    return (f'<span class="rank {rank_class(rank)}" aria-hidden="true">{rank}</span>'
            f'<span class="val"><span class="vh">{e(t["perf_rank"].format(rank=rank, of=c["of"]))} </span>'
            f'<strong>{nb(c["value"])}</strong>{reason_mark(t, c)} '
            f'<span class="other">{e(c["other_word"])}: {e(c["other"])} {nb(c["other_value"])}</span>'
            "</span>")


def speed_table(t, sb):
    """The editor comparison as one table (it scrolls sideways on phones),
    from scoreboard.json; no number is written here."""
    systems = sb["systems"]
    runs = ", ".join(f"{s['name']} {s['date']}" for s in systems)
    versions = " / ".join(dict.fromkeys(s["version"] for s in systems if s.get("version")))
    caption = t["perf_caption"].format(runs=runs, version=versions)
    head = "".join(
        f'<th scope="col">{e(s["name"])}<span class="sub">'
        f'{e(t["perf_editors"].format(n=s["editors"]))} · {e(s["machine"])}</span></th>'
        for s in systems)
    body = "".join(
        f'<tr><th scope="row">{e(row)}</th>'
        + "".join(f"<td>{score_cell(t, s['cells'].get(row))}</td>" for s in systems)
        + "</tr>"
        for row in sb["rows"])
    return (f'<div class="scroll" tabindex="0" role="region" aria-label="{e(t["perf_all"])}">'
            f'<table class="score"><caption>{e(caption)}</caption>'
            f'<thead><tr><td></td>{head}</tr></thead><tbody>{body}</tbody></table></div>')


def reasons(t, sb):
    why = "".join(f'<li id="why-{i}"><strong>{e(r["system"])} · {e(r["row"])}:</strong> '
                  f"{issue_links(r['text'])}</li>"
                  for i, r in enumerate(sb["reasons"], 1))
    return f'<h3 class="why-h">{e(t["perf_why"])}</h3><ol class="why">{why}</ol>' if why else ""


# Scale of each unit the scoreboard writes, so "1.1 s" and "750 ms" share a bar scale.
UNITS = {"µs": 0.001, "ms": 1, "s": 1000, "KiB": 1 / 1024, "MiB": 1, "GiB": 1024}


def num(value):
    """A scoreboard value such as '321 ms', '1.1 s' or '88 MiB' in the base
    unit of its kind (ms or MiB)."""
    figure, _, unit = value.partition(" ")
    if unit not in UNITS:
        raise SystemExit(f"website/build.py: unknown unit in scoreboard value {value!r}")
    return float(figure.replace(",", "")) * UNITS[unit]


def bar_cell(t, sys_name, c):
    """One system's result as two bars on a shared scale: Text³ (ink) and
    the best or next editor (gray). Widths come from the two values; the
    values are in the text beside them."""
    if not c:
        return ""
    mine, other = num(c["value"]), num(c["other_value"])
    top = max(mine, other) or 1
    return (f'<div class="bars"><p class="bh"><span class="rank {rank_class(c["rank"])}" aria-hidden="true">{c["rank"]}</span>'
            f'{e(sys_name)}<span class="vh"> {e(t["perf_rank"].format(rank=c["rank"], of=c["of"]))}</span>'
            f'<span class="of" aria-hidden="true">{e(t["perf_of"].format(of=c["of"]))}</span>{reason_mark(t, c)}</p>'
            f'<p class="br"><span class="who">Text³</span>'
            f'<span class="bar" aria-hidden="true"><i class="me" style="width:{mine / top * 100:.1f}%"></i></span>'
            f'<strong>{nb(c["value"])}</strong></p>'
            f'<p class="br"><span class="who">{e(c["other"])}</span>'
            f'<span class="bar" aria-hidden="true"><i style="width:{other / top * 100:.1f}%"></i></span>'
            f'<span>{nb(c["other_value"])}</span></p></div>')


def bars_section(t, sb):
    """One row per test, one bar pair per system."""
    out = []
    for row in sb["rows"]:
        cells = "".join(bar_cell(t, s["name"], s["cells"].get(row)) for s in sb["systems"])
        out.append(f'<div class="test"><h3>{e(row)}</h3>{cells}</div>')
    return f'<div class="tests">{"".join(out)}</div>'


def stats_strip(t, sb):
    """Big numbers from named cells of the comparison; nothing typed in."""
    by = {s["name"]: s for s in sb["systems"]}
    items = []
    for os_name, row in t["stats"]:
        c = by.get(os_name, {}).get("cells", {}).get(row)
        if not c:
            continue
        figure, _, unit = c["value"].partition(" ")
        rank = c["rank"]
        nth = t["ordinal"].get(rank) or t["ordinal_n"].format(n=rank)
        where = t["stats_where"].format(os=os_name, nth=nth, of=c["of"])
        other = t["stats_other"][c["other_word"]].format(value=c["other_value"], other=c["other"])
        mine, theirs = num(c["value"]), num(c["other_value"])
        top = max(mine, theirs) or 1
        items.append(f'<li><p class="num">{e(figure)}<span>&nbsp;{e(unit)}</span></p>'
                     f'<p class="what">{e(row)}</p>'
                     f'<p class="where"><span class="rank {rank_class(rank)}" aria-hidden="true">{rank}</span>{e(where)}</p>'
                     f'<p class="mini" aria-hidden="true"><span class="bar"><i class="me" style="width:{mine / top * 100:.1f}%"></i></span>'
                     f'<span class="bar"><i style="width:{theirs / top * 100:.1f}%"></i></span></p>'
                     f'<p class="runner">{e(other)}</p></li>')
    return "".join(items)


def srcset(name, r):
    return f"{r}screenshots/{name}-800.webp 800w, {r}screenshots/{name}-1600.webp 1600w"


def shot(name, alt, r, sizes, extra=""):
    return (f'<img src="{r}screenshots/{name}-1600.webp" srcset="{srcset(name, r)}" '
            f'sizes="{sizes}" alt="{e(alt)}" width="{SHOT_W}" height="{SHOT_H}"{extra}>')


def platform_shot(name, title, alt, widths, size, r):
    """The light capture, with the dark one (<name>-dark) for a dark scheme."""
    def files(n):
        return ", ".join(f"{r}screenshots/{n}-{w}.webp {w}w" for w in widths)
    sizes = "(min-width: 64rem) 36rem, 100vw"
    return (f'<figure class="feat"><picture><source media="(prefers-color-scheme: dark)" srcset="{files(name + "-dark")}" '
            f'sizes="{sizes}"><img src="{r}screenshots/{name}-{widths[-1]}.webp" srcset="{files(name)}" '
            f'sizes="{sizes}" alt="{e(alt)}" width="{size[0]}" height="{size[1]}" '
            f'loading="lazy" decoding="async"></picture><figcaption><h3>{e(title)}</h3></figcaption></figure>')


def feature_shot(name, alt, r, sizes, extra=""):
    """The dark capture, with the light-theme one (<name>-light) for a light
    colour scheme (#921). Only one of the two files is fetched."""
    return (f'<picture><source media="(prefers-color-scheme: light)" srcset="{srcset(name + "-light", r)}" '
            f'sizes="{sizes}">{shot(name, alt, r, sizes, extra)}</picture>')


def dl_files(tag):
    v = tag[1:]
    return {k: (a.replace("{v}", v), b.replace("{v}", v)) for k, (a, b) in DL_FILES.items()}


def ext(name):
    """The file type shown on a download button: .exe, .zip, .tar.xz."""
    return ".tar.xz" if name.endswith(".tar.xz") else "." + name.rsplit(".", 1)[1]


def download_cards(t, tag, direct):
    release = REPO + "/releases/tag/" + tag
    files = dl_files(tag)
    cards = []
    for os_name, system, arch, other, sign in t["dl_cards"]:
        inst, port = files[os_name]
        links = "".join(
            f'<a class="btn" href="{REPO}/releases/download/{tag}/{f}">{e(label)} '
            f'<span class="ext">{e(ext(f))}</span></a>' if direct
            else f'<a class="btn" href="{release}">{e(label)}</a>'
            for label, f in ((t["dl_installer"], inst), (t["dl_portable"], port)))
        cards.append(
            f'<article class="card"><h3>{e(os_name)}</h3>'
            f'<p class="sys">{e(system)} · {e(arch)}</p>'
            f'<p class="get">{links}</p>'
            f'<p class="other-arch">{e(t["dl_other"].format(arch=other))} '
            f'<a href="{NIGHTLY}">{e(t["dl_nightly_word"])}</a></p>'
            + (f'<p class="other-arch">{e(t["dl_brew"])} <code>{BREW}</code></p>' if os_name == "macOS" else "")
            + f'<p class="sign">{e(sign)}</p></article>')
    return f'<div class="cards">{"".join(cards)}</div>'


def nav_links(t, home="", current=None):
    """The header's links; `home` is the front page's address from another
    page, `current` that page."""
    ids = ["speed", "features", "download", "about"]
    links = [f'<a href="{home}#{i}">{e(n)}</a>' for i, n in zip(ids, t["nav"])]
    pages = "".join(
        f'<a href="{p}"{" aria-current=" + chr(34) + "page" + chr(34) if p == current else ""}>{e(t[name])}</a>'
        for p, name in ((THEMES_PAGE, "themes"), (EXTENSIONS_PAGE, "extensions")))
    links.insert(3, pages)
    return "".join(links) + f'<a href="{REPO}/wiki">{e(t["wiki"])}</a>'


def head(t, title, desc, url, nav):
    """The document up to <main>."""
    r = t["root"]
    return f"""<!doctype html>
<html lang="{t['lang']}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{e(title)}</title>
<meta name="description" content="{e(desc)}">
<meta name="color-scheme" content="light dark">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website">
<meta property="og:title" content="{e(t['product'])}">
<meta property="og:description" content="{e(desc)}">
<meta property="og:url" content="{url}">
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
<header class="top">
  <a class="brand" href="./"><img src="{r}favicon.svg" alt="" width="28" height="28">{e(t['product'])}</a>
  <nav aria-label="{e(t['navigation'])}">{nav}<a class="nav-gh" href="{REPO}">{e(t['github'])}</a></nav>
  <a class="gh" href="{REPO}">{e(t['github'])}</a>
</header>"""


def footer(t):
    r = t["root"]
    compared = " ".join(f'<a href="{p["file"]}">{e(t["compare"].format(name=p["name"]))}</a>' for p in compare.PAGES)
    return f"""<footer><div class="wrap">
  <picture><source media="(prefers-color-scheme: dark)" srcset="{r}text3-lockup-dark.svg"><img class="lockup" src="{r}text3-lockup.svg" alt="{e(t['product'])}" width="201" height="60" loading="lazy"></picture>
  <p>{e(t['footer'])}</p>
  <p class="links"><a href="{REPO}">{e(t['github'])}</a> <a href="{THEMES_PAGE}">{e(t['themes'])}</a> <a href="{EXTENSIONS_PAGE}">{e(t['extensions'])}</a> <a href="{REPO}/wiki">{e(t['wiki'])}</a> {compared} <a href="{REPO}/blob/main/PRIVACY.md">{e(t['privacy_file'])}</a> <a href="https://github.com/sponsors/Zanttux">{e(t['sponsor'])}</a> <a href="https://productsboost.com/p/text3">{e(t['featured'])}</a></p>
</div></footer>
</body>
</html>
"""


def usable_themes(folder=gallery.THEMES):
    """The gallery's themes. CI refuses a bad file; one that is on main all
    the same (two pull requests with one name) is left out with a warning, so
    it does not stop the download links from being updated."""
    themes, errors = gallery.load(folder)
    warn(errors)
    return themes


def usable_extensions(folder=extensions.PACKAGES):
    """The extension packages, as `usable_themes`."""
    packages, errors = extensions.load(folder)
    warn(errors)
    return packages


def warn(errors):
    for err in errors:
        # One line each: a file's name must not start a workflow command.
        print("::warning::" + " ".join(err.split()), file=sys.stderr)


def themes_page(t, themes):
    """The theme gallery (#1015), from the files of themes/."""
    top = head(t, f"{t['themes']} · Text³", t["themes_desc"], SITE + THEMES_PAGE,
               nav_links(t, "./", THEMES_PAGE))
    return f"""{top}
<main id="content">
{gallery.content(themes, REPO)}
</main>
{footer(t)}"""


def extensions_page(t, packages, sizes, tag):
    """The extensions (#1146), from the folders of examples/extensions/."""
    top = head(t, f"{t['extensions']} · Text³", t["extensions_desc"], SITE + EXTENSIONS_PAGE,
               nav_links(t, "./", EXTENSIONS_PAGE))
    return f"""{top}
<main id="content">
{extensions.content(packages, sizes, REPO, release_key(tag))}
</main>
{footer(t)}"""


def compare_page(t, p, sb):
    """Text³ beside one other editor (#1309)."""
    top = head(t, p["title"], p["desc"], SITE + p["file"], nav_links(t, "./"))
    return f"""{top}
<main id="content">
{compare.content(p, sb, REPO)}
</main>
{footer(t)}"""


def sitemap(pages):
    """The pages for search engines (#1320); the front page by its address."""
    urls = "".join(f"<url><loc>{SITE}{'' if p == 'index.html' else p}</loc></url>\n" for p in pages)
    return f'<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n{urls}</urlset>\n'


ROBOTS = f"User-agent: *\nAllow: /\n\nSitemap: {SITE}sitemap.xml\n"


def page(t, tag, sb=None, direct=True):
    """The page for release `tag`. `direct`: link the files of DL_FILES
    themselves; False links the release page from every card."""
    mac = (f'<a href="{MAC_STORE}">{e(t["dl_mac"])}</a>. {e(t["dl_support"])}' if MAC_STORE
           else f'{e(t["dl_mac"])}: {e(t["dl_soon"])}.')
    sb = sb if sb is not None else load_scoreboard()
    r = t["root"]
    version = tag[1:]
    release = REPO + "/releases/tag/" + tag
    cta = t["cta"].replace("{version}", version)
    dl_release = (t["dl_release"][0], t["dl_release"][1].replace("{version}", version), t["dl_release"][2])
    nav = nav_links(t)
    feats = "".join(
        f'<figure class="feat">{feature_shot(FEATURE_SHOTS[i][0], FEATURE_SHOTS[i][1], r, "(min-width: 64rem) 36rem, 100vw", " loading=\"lazy\" decoding=\"async\"")}'
        f"<figcaption><h3>{e(h)}</h3><p>{e(p)}</p></figcaption></figure>"
        if i < len(FEATURE_SHOTS) else f'<div class="feat text"><h3>{e(h)}</h3><p>{e(p)}</p></div>'
        for i, (h, p) in enumerate(t["feats"]))
    plats = "".join(platform_shot(*p, r) for p in PLATFORM_SHOTS)
    phil = "".join(f"<p>{e(p)}</p>" for p in t["phil"])
    words = e(t["hero_h"]).rsplit(" ", 1)
    h1 = f'{words[0]} <span class="last">{words[1]}<span class="caret" aria-hidden="true"></span></span>'
    hero_sizes = "(min-width: 64rem) 62vw, 160vw"
    return f"""{head(t, t['title'], t['desc'], SITE, nav)}
<main id="content">
<section class="hero">
  <p class="eyebrow">{e(t['eyebrow'].replace('{version}', version))}</p>
  <h1>{h1}</h1>
  <div class="hero-copy">
    <p class="lead">{e(t['hero_p'])}</p>
    <p class="actions"><a class="btn primary" href="#download">{e(cta)}</a> <a class="btn quiet" href="{REPO}">{e(t['src'])}</a></p>
  </div>
  <figure class="hero-shot"><picture><source media="(prefers-color-scheme: dark)" srcset="{srcset('markdown', r)}" sizes="{hero_sizes}">{shot('markdown-light', t['hero_alt'], r, hero_sizes, ' fetchpriority="high"')}</picture></figure>
</section>

<section class="stats" aria-labelledby="stats-h">
  <div class="wrap">
    <h2 id="stats-h" class="eyebrow">{e(t['stats_h'])}</h2>
    <ul>{stats_strip(t, sb)}</ul>
    <p class="more"><a href="#speed">{e(t['stats_more'])}</a></p>
  </div>
</section>

<div class="wrap">
<section id="speed" class="sec">
  <h2>{e(t['perf_h'])}</h2>
  <div class="intro"><p>{e(t['perf_p'])}</p><p class="quiet-p">{e(t['perf_lower'])}</p>
  <p class="quiet-p"><a href="{SCREEN_URL}">{e(t['perf_screen'])}</a></p></div>
  {bars_section(t, sb)}
  {reasons(t, sb)}
  <details class="all"><summary>{e(t['perf_all'])}</summary>
  {speed_table(t, sb)}
  </details>
  <p><a href="{REPO}/blob/main/docs/PERFORMANCE.md">{e(t['perf_more'])}</a></p>
</section>

<section id="features" class="sec">
  <h2>{e(t['feat_h'])}</h2>
  <div class="feats">{feats}</div>
  <div class="feats plats">{plats}</div>
</section>

<section id="philosophy" class="sec split">
  <h2>{e(t['phil_h'])}</h2>
  <div class="reading">{phil}</div>
</section>

<section id="download" class="sec">
  <h2>{e(t['dl_h'])}</h2>
  <p class="intro">{e(dl_release[0])} <a href="{release}">{e(dl_release[1])}</a>{e(dl_release[2])}</p>
  {download_cards(t, tag, direct)}
  <div class="dl-notes">
    <p>{e(t['dl_check'])}</p>
    <p><a href="{MS_STORE}">{e(t['dl_ms'])}</a>. {e(t['dl_support'])} {mac}</p>
    <p>{e(t['dl_nightly'][0])} <a href="{NIGHTLY}">{e(t['dl_nightly'][1])}</a> {e(t['dl_nightly'][2])}</p>
  </div>
</section>

<div class="pair sec">
<section id="privacy">
  <h2>{e(t['priv_h'])}</h2>
  <p>{e(t['priv_p'])}</p>
  <p><a href="{REPO}/blob/main/PRIVACY.md">{e(t['priv_more'])}</a></p>
</section>
<section id="about">
  <h2>{e(t['made_h'])}</h2>
  <p>{e(t['made_p'])}</p>
</section>
</div>

<section id="support" class="sec support">
  <h2>{e(t['support_h'])}</h2>
  <p>{e(t['support_p'])}</p>
  <p class="actions"><a class="btn" href="{REPO}">{e(t['star'])}</a> <a class="btn" href="https://github.com/sponsors/Zanttux">{e(t['sponsor'])}</a> <a class="btn" href="{REPO}/issues">{e(t['report'])}</a></p>
</section>
</div>
</main>
{footer(t)}"""


def links_ok(tag, names):
    """True if every file of DL_FILES is among the release's file names;
    True too when the names are unknown (the API did not answer)."""
    if names is None:
        return True
    return all(f in names for pair in dl_files(tag).values() for f in pair)


def main():
    tag, source = resolve_release()
    print(f"release {tag} (from {source})")
    direct = links_ok(tag, RELEASE_FILES.get(tag))
    if not direct:
        print(f"website/build.py: {tag} lacks a file of DL_FILES; the cards link the release page",
              file=sys.stderr)
    themes = usable_themes()
    add_likes(themes)
    packages = usable_extensions()
    sizes = extensions.pack(packages, os.path.join(HERE, "extensions"))
    sb = load_scoreboard()
    pages = [("index.html", page(T["en"], tag, sb, direct=direct)),
             (THEMES_PAGE, themes_page(T["en"], themes)),
             (EXTENSIONS_PAGE, extensions_page(T["en"], packages, sizes, tag))]
    pages += [(p["file"], compare_page(T["en"], p, sb)) for p in compare.PAGES]
    for out, text in (*pages, ("sitemap.xml", sitemap([name for name, _ in pages])), ("robots.txt", ROBOTS)):
        path = os.path.join(HERE, out)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        print(path)


if __name__ == "__main__":
    main()
