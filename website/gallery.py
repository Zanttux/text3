#!/usr/bin/env python3
"""The theme gallery (#1015): the files of themes/ checked, and drawn as
cards for website/themes.html. A theme is sent in by anyone: its text is
data, never run. Only checked #RRGGBB colours reach a style attribute and
everything else is escaped. That each file loads in the app, and that its
name is not a built-in theme's, is tested in crates/text3-app/src/themes.rs.
Check the files: python3 website/gallery.py"""
import html
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
THEMES = os.path.join(HERE, "..", "themes")
MAX_BYTES = 8 * 1024
MAX_NAME, MAX_AUTHOR = 40, 60
# Licences that need no text of their own beside a file this small.
LICENCES = {
    "CC0-1.0": "https://creativecommons.org/publicdomain/zero/1.0/",
    "CC-BY-4.0": "https://creativecommons.org/licenses/by/4.0/",
    "MPL-2.0": "https://www.mozilla.org/MPL/2.0/",
}
FILE_RE = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*\.theme", re.ASCII)
# Names Windows keeps for devices.
DEVICE_RE = re.compile(r"(?:con|prn|aux|nul|com[0-9]|lpt[0-9])\.theme")
HEX_RE = re.compile(r"#[0-9a-fA-F]{6}", re.ASCII)
HEADER_RE = re.compile(r"#\s*(author|licence|source)\s*:\s*(.*)")
STYLES = ("bold", "italic", "underline")
# Every colour key, as COLOUR_KEY_ORDER in themes.rs (a test compares them).
KEYS = (
    "canvas", "surface", "text", "muted", "accent", "border", "control", "error", "warning", "keyword",
    "string", "escape", "comment", "number", "function", "type", "tag", "attribute", "tab-active",
    "tab-inactive", "tab-hover", "tab-accent", "gutter", "line-number-active", "current-line", "selection",
    "match", "match-current", "bracket-match", "sidebar", "toolbar", "statusbar", "minimap", "minimap-view",
    "diff-add", "diff-remove", "git-new", "git-modified", "git-deleted", "focus",
)
# The app's own warning colours: a theme without one gets these.
WARNING = {True: "#f6c66d", False: "#8a5200"}
# Letters and spaces that show nothing or pass for a plain space.
BLANK = "\u115f\u1160\u2800\u3164\uffa0"
SYNTAX = ("keyword", "string", "escape", "comment", "number", "function", "type", "tag", "attribute")
REQUIRED = ("canvas", "surface", "text", "muted", "accent", "border") + SYNTAX


class Bad(Exception):
    """Why a theme is not accepted."""


class Theme:
    def __init__(self, file, name, author, licence, dark, colours, styles):
        self.file, self.name, self.author, self.licence = file, name, author, licence
        self.dark, self.colours, self.styles = dark, colours, styles


def luminance(colour):
    def linear(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = (linear(int(colour[i:i + 2], 16)) for i in (1, 3, 5))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def mix(over, under, share):
    """`over` drawn on `under` with `share` of its colour."""
    return "#" + "".join(
        f"{round(int(over[i:i + 2], 16) * share + int(under[i:i + 2], 16) * (1 - share)):02x}" for i in (1, 3, 5))


def shown(theme):
    """The colours of the preview, with the app's rules for missing keys
    (docs/wiki/Make-your-own-theme.md)."""
    c = dict(theme.colours)
    c.setdefault("tab-active", c["canvas"])
    c.setdefault("tab-inactive", c["surface"])
    c.setdefault("statusbar", c["surface"])
    c.setdefault("sidebar", c["surface"])
    c.setdefault("tab-accent", c["accent"])
    c.setdefault("line-number-active", c["text"])
    c.setdefault("gutter", c["canvas"])
    c.setdefault("current-line", c["canvas"])
    c.setdefault("selection", mix(c["accent"], c["canvas"], 0.3))
    c.setdefault("match", mix(c.get("warning", WARNING[theme.dark]), c["canvas"], 0.35))
    return c


def check_contrast(theme):
    c = shown(theme)
    pairs = [("text", on, 4.5) for on in (
        "canvas", "surface", "selection", "match", "current-line", "tab-active", "sidebar", "statusbar")]
    pairs += [("muted", "gutter", 3.0), ("muted", "tab-inactive", 3.0), ("line-number-active", "gutter", 3.0)]
    pairs += [(key, "canvas", 3.0) for key in ("muted", "line-number-active") + SYNTAX]
    if "control" in theme.colours:
        pairs += [("control", on, 3.0) for on in ("canvas", "surface")]
    for key, on, needed in pairs:
        ratio = contrast(c[key], c[on])
        if ratio < needed:
            raise Bad(f"low contrast: {key} on {on} is {int(ratio * 10) / 10}:1, {needed}:1 is needed")


def parse(file, data):
    """The theme in `data` (bytes), or Bad."""
    if not FILE_RE.fullmatch(file) or DEVICE_RE.fullmatch(file) or len(file) > 48:
        raise Bad("the file name may only use a-z, 0-9 and single hyphens, and ends in .theme")
    if len(data) > MAX_BYTES:
        raise Bad(f"larger than {MAX_BYTES // 1024} KB")
    try:
        text = data.decode("utf-8")
    except UnicodeDecodeError:
        raise Bad("not UTF-8 text") from None
    # The app ends a line at \n or \r\n only: a \r of its own is refused, so
    # both read the same lines.
    text = text.replace("\r\n", "\n")
    for ch in text:
        # Control, format (bidirectional, invisible), private and unassigned
        # characters, and separators other than the plain space.
        if unicodedata.category(ch)[0] in "CZ" and ch not in "\n\t " or ch in BLANK:
            raise Bad(f"character U+{ord(ch):04X} is not allowed")
    head, values, styles = {}, {}, {}
    for n, line in enumerate(text.split("\n"), 1):
        line = line.strip()
        if line.startswith("#"):
            m = HEADER_RE.fullmatch(line)
            if m:
                if m[1] in head:
                    raise Bad(f"line {n}: {m[1]} is given twice")
                head[m[1]] = m[2].strip()
            continue
        if not line:
            continue
        key, eq, value = line.partition("=")
        key, value = key.strip(), value.strip().split(" #")[0].strip()
        if not eq:
            raise Bad(f"line {n}: expected key = value")
        if key in values:
            raise Bad(f"line {n}: {key} is given twice")
        if key not in ("name", "dark"):
            if key not in KEYS:
                raise Bad(f"line {n}: unknown key {key}")
            colour, *more = value.split() or [""]
            if not HEX_RE.fullmatch(colour):
                raise Bad(f"line {n}: {key} needs a colour such as #1b2430")
            if any(s not in STYLES for s in more) or (more and key not in SYNTAX):
                raise Bad(f"line {n}: {key} has a value that is not allowed")
            value, styles[key] = colour.lower(), more
        values[key] = value
    name, author = values.pop("name", ""), head.get("author", "")
    if len(name) > MAX_NAME or not any(ch.isalnum() for ch in name):
        raise Bad(f"the name must have 1 to {MAX_NAME} characters, with a letter or digit")
    if not 1 <= len(author) <= MAX_AUTHOR:
        raise Bad(f"a line “# author: …” with 1 to {MAX_AUTHOR} characters is needed")
    if head.get("licence") not in LICENCES:
        raise Bad("a line “# licence: …” with one of " + ", ".join(LICENCES) + " is needed")
    dark = values.pop("dark", None)
    if dark not in ("true", "false"):
        raise Bad("dark = true or dark = false is needed")
    missing = [k for k in REQUIRED if k not in values]
    if missing:
        raise Bad("missing: " + ", ".join(missing))
    theme = Theme(file, name, author, head["licence"], dark == "true", values, styles)
    check_contrast(theme)
    return theme


def load(folder=THEMES):
    """(themes by name, errors) of the folder."""
    themes, errors, names = [], [], {}
    for file in sorted(os.listdir(folder)):
        if file == "README.md" or file.startswith("."):
            continue
        path = os.path.join(folder, file)
        try:
            if os.path.islink(path) or not os.path.isfile(path):
                raise Bad("not a plain file")
            with open(path, "rb") as f:
                theme = parse(file, f.read(MAX_BYTES + 1))
            other = names.setdefault(theme.name.casefold(), file)
            if other != file:
                raise Bad(f"the name is already used by {other}")
            themes.append(theme)
        except Bad as err:
            errors.append(f"themes/{file}: {err}")
    return sorted(themes, key=lambda t: t.name.casefold()), errors


def e(s):
    return html.escape(s, quote=True)


def preview(theme):
    """A small editor in the theme's colours. Hidden from screen readers:
    the card's text says the name, author, licence and light or dark."""
    c = shown(theme)

    def t(key, text):
        css = {"bold": "font-weight:700", "italic": "font-style:italic", "underline": "text-decoration:underline"}
        style = ";".join([f"color:{c[key]}"] + [css[s] for s in theme.styles.get(key, [])])
        return f'<span style="{style}">{e(text)}</span>'

    def bg(key, inner):
        return f'<span style="background:{c[key]}">{inner}</span>'

    lines = [
        t("comment", "# Weekend list"),
        t("keyword", "def") + " " + t("function", "total") + t("muted", "(") + "items" + t("muted", ": ")
        + t("type", "List") + t("muted", "):"),
        "  " + t("keyword", "return") + " " + t("string", '"sum') + t("escape", "\\n") + t("string", '"')
        + t("muted", ", ") + t("number", "42"),
        t("tag", "<a") + " " + bg("match", t("attribute", "href")) + t("muted", "=") + t("string", '"#"')
        + t("tag", ">") + bg("selection", "more") + t("tag", "</a>"),
    ]
    rows = "".join(
        f'<span class="ln"{" style=" + chr(34) + "background:" + c["current-line"] + chr(34) if n == 3 else ""}>'
        f'<i style="background:{c["gutter"]};color:{c["line-number-active" if n == 3 else "muted"]}">{n}</i>'
        f"{line}</span>"
        for n, line in enumerate(lines, 1))
    return (
        f'<div class="pv" aria-hidden="true" style="background:{c["canvas"]};color:{c["text"]};border-color:{c["border"]}">'
        f'<p class="pv-tabs" style="background:{c["surface"]}">'
        f'<span style="background:{c["tab-active"]};border-top-color:{c["tab-accent"]}">notes.py</span>'
        f'<span style="background:{c["tab-inactive"]};color:{c["muted"]}">page.html</span></p>'
        f'<p class="pv-code">{rows}</p>'
        f'<p class="pv-status" style="background:{c["statusbar"]};border-top-color:{c["border"]}">'
        f"Ln 3, Col 5 · UTF-8</p></div>")


def card(theme):
    kind = "Dark" if theme.dark else "Light"
    return (
        f'<li class="theme">{preview(theme)}<h3>{e(theme.name)}</h3>'
        f'<p class="sys">by {e(theme.author)} · <a href="{LICENCES[theme.licence]}">{theme.licence}</a> · {kind}</p>'
        f'<a class="btn" href="themes/{theme.file}" download>Download<span class="vh"> {e(theme.name)}</span></a></li>')


def content(themes, repo):
    """What the page has between the header and the footer."""
    sections = ""
    for dark, title in ((False, "Light themes"), (True, "Dark themes")):
        some = [t for t in themes if t.dark == dark]
        if some:
            sections += (f'<section class="sec"><h2>{title} ({len(some)})</h2>'
                         f'<ul class="themes">{"".join(map(card, some))}</ul></section>\n')
    return f"""<div class="wrap page">
<h1>Themes</h1>
<p class="lead">A theme is a small text file of colours. It cannot run code.</p>
<section class="sec"><h2>Use a theme</h2>
<ol class="steps"><li>Download a theme file.</li>
<li>In Text³, open Settings › Appearance, click Open Themes Folder, put the file there and choose it under Theme.</li></ol></section>
{sections}<section class="sec"><h2>Share a theme</h2>
<p class="intro">Made a theme? Send it to us and we will look at it before it is added.</p>
<p class="actions"><a class="btn" href="{repo}/issues/new?template=share-theme.yml">Share a theme</a> <a class="btn" href="{repo}/wiki/Make-your-own-theme">Make your own theme</a></p></section>
</div>"""


def checked(folder=THEMES):
    """The themes; exits with every error if a file is not accepted."""
    themes, errors = load(folder)
    if errors:
        raise SystemExit("\n".join(errors))
    return themes


if __name__ == "__main__":
    print(f"{len(checked())} themes ok", file=sys.stdout)
