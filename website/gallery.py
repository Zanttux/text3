#!/usr/bin/env python3
"""The theme gallery (#1015, #1154): the files of themes/ checked, and drawn as
cards for website/themes.html. A theme is sent in by anyone: its text is
data, never run. Only checked #RRGGBB colours reach a style attribute and
everything else is escaped. That each file loads in the app, and that its
name is not a built-in theme's, is tested in crates/text3-app/src/themes.rs.
Check the files: python3 website/gallery.py"""
import html
import json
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
# What the preview draws with.
PREVIEW = SYNTAX + ("canvas", "surface", "text", "muted", "border", "tab-active", "tab-inactive", "tab-accent", "gutter",
                    "line-number-active", "current-line", "selection", "match", "sidebar", "statusbar", "minimap")
REQUIRED = ("canvas", "surface", "text", "muted", "accent", "border") + SYNTAX


class Bad(Exception):
    """Why a theme is not accepted."""


class Theme:
    def __init__(self, file, name, author, licence, dark, colours, styles):
        self.file, self.name, self.author, self.licence = file, name, author, licence
        self.dark, self.colours, self.styles = dark, colours, styles
        # From themes.json, and the likes from GitHub (build.py).
        self.added, self.comment, self.likes = "", "", 0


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
    c.setdefault("minimap", c["surface"])
    c.setdefault("match", mix(c.get("warning", WARNING[theme.dark]), c["canvas"], 0.35))
    return c


def check_contrast(theme):
    c = shown(theme)
    pairs = [("text", on, 4.5) for on in (
        "canvas", "surface", "selection", "match", "current-line", "tab-active", "sidebar", "statusbar")]
    pairs += [("muted", "gutter", 3.0), ("muted", "tab-inactive", 3.0), ("line-number-active", "gutter", 3.0)]
    pairs += [(key, "canvas", 3.0) for key in ("muted", "line-number-active") + SYNTAX]
    pairs += [(key, "current-line", 3.0) for key in ("muted", "line-number-active") + SYNTAX]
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
    themes, errors, names, about = [], [], {}, data()["themes"]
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
            theme.added = about.get(file, {}).get("added", "")
            themes.append(theme)
        except Bad as err:
            errors.append(f"themes/{file}: {err}")
    return sorted(themes, key=lambda t: t.name.casefold()), errors


def e(s):
    return html.escape(s, quote=True)


# The preview's code, our own: tokens as (colour key, text); in a plain string
# words have the text colour and marks the muted one, as in the app. Every syntax key is used; at most 34 characters a line.
CODE = (
    (("comment", "// Packing list for the weekend"),),
    (("keyword", "import"), " { ", "sum", " } ", ("keyword", "from"), " ", ("string", '"./sum"')),
    (),
    (("keyword", "type"), " ", ("type", "Item"), " = { name: ", ("type", "string"), " }"),
    (),
    (("keyword", "function"), " ", ("function", "Packing"), "(items: ", ("type", "Item"), "[]) {"),
    ("  ", ("keyword", "const"), " ", ("match", "left"), " = ", ("number", "12"), " - ", ("function", "sum"), "(",
     ("selection", "items"), ")"),
    ("  ", ("keyword", "return"), " ", ("tag", "<ul"), " ", ("attribute", "id"), "=", ("string", '"list"'), ("tag", ">")),
    ("    ", ("tag", "<li>"), "{", ("match", "left"), "} to go", ("tag", "</li>")),
    ("    ", ("tag", "<li>"), "{", ("string", '"Tea'), ("escape", "\\n"), ("string", 'Map"'), "}", ("tag", "</li>")),
    ("  ", ("tag", "</ul>")),
    ("}",),
)
CURRENT = 7
FILES = ("list.tsx", "notes.md", "style.css", "sum.ts")


def tokens(line):
    """The (colour key, text) tokens of a line of `CODE`."""
    for t in line:
        if isinstance(t, tuple):
            yield t
        else:
            for text in re.findall(r"[^\w\s]+|\w+|\s+", t):
                yield ("text" if text.isspace() or text[0].isalnum() else "muted"), text


def variables(theme):
    """The theme as CSS variables: only checked #RRGGBB values and our own
    words get here."""
    c = shown(theme)
    font = {"bold": ("w", "700"), "italic": ("i", "italic"), "underline": ("u", "underline")}
    return ";".join([f"--p-{k}:{c[k]}" for k in PREVIEW] + [
        f"--{font[s][0]}-{k}:{font[s][1]}" for k in SYNTAX for s in theme.styles.get(k, [])])


def preview(theme, style=True):
    """A small Text³ window in the theme's colours, which style.css takes
    from `variables`, here or around it. Hidden from screen readers: the text
    beside it says the same."""

    def token(key, text):
        return e(text) if key == "text" else f'<span class="p-{key}">{e(text)}</span>'

    rows, small = "", ""
    for n, line in enumerate(CODE, 1):
        here = ' class="now"' if n == CURRENT else ""
        rows += f"<p{here}><i>{n}</i>{''.join(token(*t) for t in tokens(line))}</p>"
        # The minimap: each word a bar as wide as it is long.
        bars = ""
        for key, text in tokens(line):
            key = "text" if key in ("match", "selection") else key
            blank = "" if text.strip() else " blank"
            bars += f'<b class="p-{key}{blank}" style="width:{len(text)}px"></b>'
        small += f"<p>{bars}</p>"
    style = f' style="{variables(theme)}"' if style else ""
    files = "".join(f"<p{' class=' + chr(34) + 'now' + chr(34) if f == FILES[0] else ''}>{f}</p>" for f in FILES)
    return (
        f'<div class="pv" aria-hidden="true"{style}>'
        f'<div class="pv-tabs"><span class="now">{FILES[0]}</span><span>{FILES[1]}</span></div>'
        f'<div class="pv-main"><div class="pv-side">{files}</div><div class="pv-code">{rows}</div>'
        f'<div class="pv-map">{small}</div></div>'
        f'<div class="pv-status"><span>Ln {CURRENT}, Col 26</span><span class="pv-more">UTF-8</span>'
        f'<span class="pv-more">LF</span><span>TSX</span></div></div>')


def caption(name, details, href):
    """The row below a preview: what it is, and the page's only button for it.
    `name` and `details` are escaped."""
    return (f'<div class="cap"><div><h2>{name}</h2><p class="sys">{details}</p></div>'
            f'<a class="btn" href="{href}" download>Download<span class="vh"> {name}</span></a></div>')


def words(name):
    """A name for the stage: its first word in the text colour, the rest in
    the theme's keyword colour. gallery.js does the same."""
    first, _, rest = name.partition(" ")
    return f"<span>{e(first)}</span>" + (f" <b>{e(rest)}</b>" if rest else "")


def width(name):
    """How many letters wide the stage must hold: the longest word, or a
    third of the name, so that many short words stay on a few lines.
    gallery.js does the same."""
    name = " ".join(name.split())
    return max(*map(len, name.split()), -(-len(name) // 3))


def meta(theme):
    return (f'{"Dark" if theme.dark else "Light"} · {e(theme.author)} · '
            f'<a href="{LICENCES[theme.licence]}">{theme.licence}</a>')


def like(theme):
    """A like is a thumbs-up on the theme's comment on GitHub: a link, so
    that this page asks nothing of another site."""
    if not theme.comment:
        return ""
    count = f" · {theme.likes}" if theme.likes else ""
    what = (" like" if theme.likes == 1 else " likes") if theme.likes else ""
    return f'<a class="like" href="{e(theme.comment)}">Like<span class="gh-word"> on GitHub</span>{count}<span class="vh">{what}, {e(theme.name)}</span></a>'


def stage(theme):
    """The large view on top, in one theme's colours. gallery.js puts another
    theme on it."""
    band = "".join(f'<i class="c-{k}"></i>' for k in SYNTAX)
    return f"""<section class="stage" style="{variables(theme)}" aria-label="Theme on show">
<div class="stage-in">
<div class="on-show">
<h1>Themes</h1>
<h2 class="name" tabindex="-1" style="--n:{width(theme.name)}">{words(theme.name)}</h2>
<p class="meta">{meta(theme)}</p>
<p class="acts"><a class="get-it" href="themes/{theme.file}" download>Download<span class="vh"> {e(theme.name)}</span></a><span class="like-it">{like(theme)}</span></p>
<div class="steer" hidden><button type="button" data-step="-1">Previous</button><button type="button" data-step="1">Next</button></div>
</div>
<div class="shot">{preview(theme, False)}</div>
</div>
<div class="colours" aria-hidden="true">{band}</div>
</section>"""


def card(theme):
    """One theme on the wall. Its button, which gallery.js shows, covers the
    tile and puts the theme on the stage."""
    code = "".join(
        "<p>" + "".join(e(text) if key == "text" else f'<span class="p-{key}">{e(text)}</span>' for key, text in tokens(line)) + "</p>"
        for line in CODE[5:10])
    kind = "dark" if theme.dark else "light"
    return (
        f'<li class="tile" style="{variables(theme)}" data-file="{theme.file}" data-name="{e(theme.name)}" data-kind="{kind}"'
        f' data-added="{e(theme.added)}" data-likes="{theme.likes}">'
        f'<button type="button" class="try" hidden aria-pressed="false"><span class="vh">Show {e(theme.name)} above</span></button>'
        f'<div class="bit" aria-hidden="true">{code}</div><h3>{e(theme.name)}</h3><p class="meta">{meta(theme)}</p>'
        f'<p class="acts"><a class="get" href="themes/{theme.file}" download>Download<span class="vh"> {e(theme.name)}</span></a>'
        f'{like(theme)}</p></li>')


def arranged(themes):
    """Light and dark in turns; what is left of one kind comes last."""
    light, dark = ([t for t in themes if t.dark == d] for d in (False, True))
    both = min(len(light), len(dark))
    return [t for pair in zip(light, dark) for t in pair] + light[both:] + dark[both:]


def tools(themes):
    """Filter and sort, shown by gallery.js. A sort that would change nothing
    is left out."""
    sorts = [("mixed", "Mixed"), ("name", "Name")]
    if len({t.added for t in themes}) > 1:
        sorts.append(("newest", "Newest"))
    if any(t.likes for t in themes):
        sorts.append(("liked", "Most liked"))
    shows = "".join(
        f'<label><input type="radio" name="show" value="{v}" autocomplete="off"{" checked" if v == "all" else ""}><span>{text}</span></label>'
        for v, text in (("all", "All"), ("light", "Light"), ("dark", "Dark")))
    options = "".join(f'<option value="{v}">{text}</option>' for v, text in sorts)
    return (f'<div class="tools" hidden><fieldset><legend class="vh">Appearance</legend>{shows}</fieldset>'
            f'<label class="sort">Sort <select id="sort" autocomplete="off">{options}</select></label></div>')


def content(themes, repo):
    """What the page has between the header and the footer (#1148, #1154): one
    theme on the stage, all of them on the wall, how to install and share
    them at the end."""
    lead = next((t for t in themes if t.file == data()["lead"]), themes[0] if themes else None)
    likes = ("<p class=\"notes\">A like is a thumbs-up on the theme's comment on GitHub and needs a GitHub account. "
             "Counts update daily.</p>") if any(t.comment for t in themes) else ""
    return f"""{stage(lead) if lead else '<div class="wrap page"><h1>Themes</h1></div>'}
<div class="bar-row">{tools(themes)}<a href="#install">How to install</a></div>
<p class="said vh" role="status"></p>
<ul class="wall" role="list">{"".join(map(card, arranged(themes)))}</ul>
<div class="wrap page"><div class="pair sec">
<section id="install"><h2>Install a theme</h2>
<ol class="steps"><li>Download a theme file.</li>
<li>In Text³, open Settings › Appearance, click Open Themes Folder, put the file there and choose it under Theme.</li></ol>{likes}</section>
<section><h2>Share a theme</h2>
<p class="intro">Made a theme? Send it to us and we will look at it before it is added.</p>
<p class="actions"><a class="btn" href="{repo}/issues/new?template=share-theme.yml">Share a theme</a> <a class="btn" href="{repo}/wiki/Make-your-own-theme">Make your own theme</a></p></section>
</div>
</div>
<script src="gallery.js" defer></script>"""


def data():
    """themes.json: the theme on the stage at first (`lead`), the discussion
    with a comment for each theme, and when each theme was added."""
    with open(os.path.join(HERE, "themes.json"), encoding="utf-8") as f:
        return json.load(f)


def checked(folder=THEMES):
    """The themes; exits with every error if a file is not accepted."""
    themes, errors = load(folder)
    if errors:
        raise SystemExit("\n".join(errors))
    return themes


if __name__ == "__main__":
    print(f"{len(checked())} themes ok", file=sys.stdout)
