#!/usr/bin/env python3
"""The extensions page (#1146): the package folders of examples/extensions/
checked, packed as <id>.zip and drawn as cards for website/extensions.html.
A package is sent in by anyone: its files are data, never run, and every text
is escaped. That each .zip installs in the app, with the SHA-256 shown here,
is tested in crates/text3-app/src/extensions.rs.
Check the packages: python3 website/extensions.py
Pack them too:      python3 website/extensions.py <folder for the .zip files>"""
import hashlib
import json
import os
import re
import sys
import unicodedata
import zipfile
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import gallery  # noqa: E402 - beside this file
from gallery import Bad, e  # noqa: E402

PACKAGES = os.path.join(HERE, "..", "examples", "extensions")
# The app's limits (docs/wiki/Extension-packages.md).
MAX_FILES, MAX_FILE, MAX_MANIFEST = 64, 64 * 1024, 4 * 1024
MAX_SHOWN = 8
# The package on the stage at first.
LEAD = "server-config"
MAX_RATIO, MAX_RECIPE_NAME = 100, 100
ID_RE = re.compile(r"[a-z0-9-]{1,32}", re.ASCII)
DEVICE_RE = re.compile(r"con|prn|aux|nul|com[0-9]|lpt[0-9]")
FILE_RE = re.compile(r"[a-z0-9]+(?:[-_][a-z0-9]+)*", re.ASCII)
PARTS = {"languages": ".language", "themes": ".theme", "recipes": ".t3recipe.json"}
KEYS = ("format", "name", "version", "description", "author")
# The app knows text commands (#1209), but cannot run them yet.
NO_CODE = "text commands cannot be shared on this page yet"
LANGUAGE_KEYS = (
    "name", "extensions", "filenames", "case_sensitive", "line_comment", "line_comment_at", "block_comment",
    "nested_comments", "string", "keywords", "types", "constants", "functions", "folds", "fold_open", "fold_close",
    "word_chars",
)
# The last release that cannot install a package from a file.
TOO_OLD = (0, 2, 7)


class Package:
    def __init__(self, id, info, licence, files):
        self.id, self.info, self.licence, self.files = id, info, licence, files
        self.languages, self.themes, self.recipes = [], [], []


def text_of(path, data):
    try:
        text = data.decode("utf-8").replace("\r\n", "\n")
    except UnicodeDecodeError:
        raise Bad(f"{path}: not UTF-8 text") from None
    plain(path, text, "\n\t ")
    return text


def plain(path, text, allowed=" "):
    """Bad when `text` has control, surrogate, direction-changing, invisible
    or blank characters other than `allowed`."""
    for ch in text:
        if unicodedata.category(ch)[0] in "CZ" and ch not in allowed or ch in gallery.BLANK:
            raise Bad(f"{path}: character U+{ord(ch):04X} is not allowed")


def pairs(path, text):
    """The `key = value` lines of `text`, and its comment lines."""
    values, comments = [], []
    for n, line in enumerate(text.split("\n"), 1):
        line = line.strip()
        if line.startswith("#"):
            comments.append(line)
        elif line:
            key, eq, value = line.partition("=")
            if not eq:
                raise Bad(f"{path}: line {n}: expected key = value")
            values.append((key.strip(), value.strip()))
    return values, comments


def manifest(text):
    values, comments = pairs("package.toml", text)
    info = dict(values)
    if any(k == "api" or k.startswith("command.") for k in info):
        raise Bad(f"package.toml: {NO_CODE}")
    if len(info) != len(values) or any(k not in KEYS for k in info):
        raise Bad("package.toml: a key is unknown or given twice")
    for key, value in info.items():
        # As `parse_manifest` in the app: no quotes inside, no comment after.
        quoted = len(value) > 1 and value[0] == value[-1] == '"'
        inner = value[1:-1] if quoted else value
        if any(c in inner for c in '"\\') or not quoted and (value[:1] in ("'", "[", "{") or re.search(r"[ \t]#", value)):
            raise Bad(f"package.toml: {key} has quotes, brackets or a comment in it")
        info[key] = inner
    if info.get("format") != "1":
        raise Bad("package.toml: format = 1 is needed")
    for key, most in (("name", 40), ("version", 20), ("description", 120), ("author", 60)):
        if not 1 <= len(info.get(key, "")) <= most or not any(c.isalnum() for c in info[key]):
            raise Bad(f"package.toml: {key} with 1 to {most} characters is needed")
    licences = [m[2].strip() for m in map(gallery.HEADER_RE.fullmatch, comments) if m and m[1] == "licence"]
    if len(licences) != 1 or licences[0] not in gallery.LICENCES:
        raise Bad("package.toml: a line “# licence: …” with one of " + ", ".join(gallery.LICENCES) + " is needed")
    return info, licences[0]


def file_name(inner):
    """Bad unless `inner`, as languages/x.language, is a name for its folder."""
    name, file = inner.split("/", 1)
    end = PARTS[name]
    stem = file[:-len(end)]
    if not file.endswith(end) or not FILE_RE.fullmatch(stem) or DEVICE_RE.fullmatch(stem) or len(file) > 48:
        raise Bad(f"{inner!r}: a file here is named with a-z, 0-9 and single hyphens and ends in {end}")


def read_files(folder):
    """The package's files by path. Anything the app would not install is
    refused, so that the page tells all there is."""
    files = {}
    for name in sorted(os.listdir(folder)):
        if name == ".DS_Store":
            continue
        path = os.path.join(folder, name)
        if name.lower() == "code":
            raise Bad(f"{name}: {NO_CODE}")
        if name == "package.toml":
            found = [(name, path, MAX_MANIFEST)]
        elif name in PARTS and os.path.isdir(path) and not os.path.islink(path):
            found = [(f"{name}/{f}", os.path.join(path, f), MAX_FILE) for f in sorted(os.listdir(path)) if f != ".DS_Store"]
            for inner, _, _ in found:
                file_name(inner)
        else:
            raise Bad(f"{name!r} does not belong in a package")
        for inner, real, most in found:
            if os.path.islink(real) or not os.path.isfile(real):
                raise Bad(f"{inner}: not a plain file")
            with open(real, "rb") as f:
                files[inner] = f.read(most + 1)
            if len(files[inner]) > most:
                raise Bad(f"{inner}: larger than {most // 1024} KB")
            if len(files) > MAX_FILES:
                raise Bad(f"more than {MAX_FILES} files")
    if "package.toml" not in files or len(files) < 2:
        raise Bad("package.toml and at least one language, theme or recipe are needed")
    return files


def read(folder):
    """The package in `folder`, or Bad."""
    id = os.path.basename(folder)
    check_id(id)
    if os.path.islink(folder):
        raise Bad("not a plain folder")
    return check(id, read_files(folder))


def check_id(id):
    if not ID_RE.fullmatch(id) or DEVICE_RE.fullmatch(id):
        raise Bad("the folder name may only use a-z, 0-9 and hyphens, 32 at most")


def check(id, files):
    """The package of `files`, {path: bytes}, or Bad."""
    p = Package(id, *manifest(text_of("package.toml", files["package.toml"])), files)
    for path, data in files.items():
        text = text_of(path, data)
        if path.startswith("languages/"):
            v = dict(pairs(path, text)[0])
            unknown = [k for k in v if k not in LANGUAGE_KEYS]
            if unknown:
                raise Bad(f"{path}: unknown key {unknown[0]!r}")
            if not 1 <= len(v.get("name", "")) <= 32:
                raise Bad(f"{path}: name is needed")
            p.languages.append((v["name"], v.get("filenames", "").split() + ["*." + x.removeprefix(".") for x in v.get("extensions", "").split()]))
        elif path.startswith("themes/"):
            try:
                p.themes.append(gallery.parse(path.split("/")[1], data))
            except Bad as err:
                raise Bad(f"{path}: {err}") from None
        elif path.startswith("recipes/"):
            p.recipes.append(recipe_name(path, text))
        if len(data) > MAX_RATIO * 0.9 * len(zlib.compress(data)):
            raise Bad(f"{path}: repeats too much to be packed in a .zip the app accepts")
    return p


def recipe_name(path, text):
    try:
        recipe = json.loads(text)
    except (ValueError, RecursionError):
        recipe = None
    if not isinstance(recipe, dict) or type(recipe.get("version")) is not int or recipe["version"] != 1 \
            or not isinstance(recipe.get("steps"), list) or not isinstance(recipe.get("name"), str) \
            or not recipe["name"].strip() or len(recipe["name"]) > MAX_RECIPE_NAME:
        raise Bad(f"{path}: not a recipe with a name and steps")
    # The file's own text is plain, but a JSON escape can spell anything.
    plain(path, recipe["name"])
    return recipe["name"]


def sha256(files):
    """The SHA-256 the app shows before it installs: over the files, not
    the .zip (docs/wiki/Extension-packages.md)."""
    h = hashlib.sha256()
    for path in sorted(files, key=str.encode):
        h.update(path.encode() + b"\0" + len(files[path]).to_bytes(8, "little") + files[path])
    return h.hexdigest()


def write_zip(package, out):
    """`out`, the same bytes whenever and wherever it is packed with the
    same zlib. Returns its size."""
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for path in sorted(package.files, key=str.encode):
            entry = zipfile.ZipInfo(f"{package.id}/{path}", (1980, 1, 1, 0, 0, 0))
            entry.compress_type, entry.create_system, entry.external_attr = zipfile.ZIP_DEFLATED, 3, 0o100644 << 16
            z.writestr(entry, package.files[path])
    return os.path.getsize(out)


def load(folder=PACKAGES):
    """(packages by name, errors) of the folder."""
    packages, errors, names = [], [], {}
    for id in sorted(os.listdir(folder)):
        if id == "README.md" or id.startswith("."):
            continue
        try:
            if not os.path.isdir(os.path.join(folder, id)):
                raise Bad("not a package folder")
            p = read(os.path.join(folder, id))
            other = names.setdefault(p.info["name"].casefold(), id)
            if other != id:
                raise Bad(f"the name is already used by {other}")
            packages.append(p)
        except Bad as err:
            errors.append(f"examples/extensions/{id}: {err}")
    return sorted(packages, key=lambda p: p.info["name"].casefold()), errors


def pack(packages, folder):
    """Write each `<id>.zip` to `folder`; {id: size}."""
    os.makedirs(folder, exist_ok=True)
    return {p.id: write_zip(p, os.path.join(folder, p.id + ".zip")) for p in packages}


def kb(size):
    return f"{max(1, round(size / 1000))} KB"


def contents(package):
    """The lines that say what is in the package."""
    def language(name, files):
        more = f" and {len(files) - MAX_SHOWN} more" if len(files) > MAX_SHOWN else ""
        return f"{name} ({', '.join(files[:MAX_SHOWN])}{more})" if files else name
    lines = (("Languages", [language(*x) for x in package.languages]),
             ("Themes", [f"{t.name} ({'dark' if t.dark else 'light'})" for t in package.themes]),
             ("Recipes", package.recipes))
    return "".join(f"<p><b>{title}:</b> {e(', '.join(names))}</p>" for title, names in lines if names)


def samples():
    """samples.json: what each package does to a short file, made by a test
    of crates/text3-app/src/extensions.rs with the app's own code."""
    with open(os.path.join(HERE, "samples.json"), encoding="utf-8") as f:
        return json.load(f)


def kind(package):
    """How much of what: "3 languages"."""
    counts = (("language", package.languages), ("theme", package.themes), ("recipe", package.recipes))
    return ", ".join(f"{len(x)} {word}{'' if len(x) == 1 else 's'}" for word, x in counts if x)


def coloured(lines):
    return [f"<span class=\"p-{key}\">{e(text)}</span>" if key else e(text) for key, text in lines]


def window(package, sample):
    """The Text³ window on the stage. A language's sample is a picture, as
    the text beside it says the same; what a recipe does is there to read."""
    if package.themes:
        return gallery.preview(package.themes[0], False)
    if not sample:
        return ""
    if "recipe" in sample:
        parts = "".join(f"<figure><figcaption>{title}</figcaption><pre>{e(sample[key])}</pre></figure>"
                        for title, key in (("Before", "before"), ("After", "after")))
        return f'<div class="pv"><div class="pv-tabs"><span class="now">Recipe: {e(sample["recipe"])}</span></div>{parts}</div>'
    rows = "".join(f"<p><i>{n}</i>{''.join(coloured(line))}</p>" for n, line in enumerate(sample["lines"], 1))
    return (f'<div class="pv" aria-hidden="true"><div class="pv-tabs"><span class="now">{e(sample["file"])}</span></div>'
            f'<div class="pv-main"><div class="pv-code">{rows}</div></div>'
            f'<div class="pv-status"><span>Ln 1, Col 1</span><span class="pv-more">UTF-8</span>'
            f'<span class="pv-more">LF</span><span>{e(sample["language"])}</span></div></div>')


def bit(package, sample):
    """A few lines of the sample for the tile."""
    if package.themes:
        rows = [coloured([("" if key == "text" else key, text) for key, text in gallery.tokens(line)])
                for line in gallery.CODE[5:10]]
    elif not sample:
        return ""
    elif "recipe" in sample:
        rows = [[e(line)] for line in sample["after"].splitlines()[:5]]
    else:
        rows = [coloured(line) for line in sample["lines"][:5]]
    return '<div class="bit" aria-hidden="true">' + "".join(f"<p>{''.join(row) or ' '}</p>" for row in rows) + "</div>"


def details(package, size):
    i, digest = package.info, sha256(package.files)
    groups = " ".join(digest[n:n + 8] for n in range(0, 64, 8))
    return (f'<details><summary>Details and SHA-256<span class="vh"> of {e(i["name"])}</span></summary>'
            f'<div class="does">{contents(package)}</div>'
            f'<p class="meta">{e(i["author"])} · <a href="{gallery.LICENCES[package.licence]}">{package.licence}</a>'
            f' · version {e(i["version"])} · {kb(size)}</p><p class="sha">{groups}</p></details>')


def download(package, style):
    return (f'<a class="{style}" href="extensions/{package.id}.zip" download>'
            f'Download<span class="vh"> {e(package.info["name"])}</span></a>')


def on_stage(package, size, sample):
    """(what is beside the window, the window)."""
    i = package.info
    return (f"""<h2 class="name" tabindex="-1" style="--n:{gallery.width(i['name'])}">{gallery.words(i['name'])}</h2>
<p class="does">{e(i['description'])}</p><p class="meta">{kind(package)}</p>
<p class="acts">{download(package, 'get-it')}</p>{details(package, size)}""", window(package, sample))


def colours(package):
    """A theme package has its first theme's colours, others the app's own."""
    return f' style="{gallery.variables(package.themes[0])}"' if package.themes else ""


def stage(package, size, sample):
    about, shot = on_stage(package, size, sample)
    return f"""<section class="stage app"{colours(package)} aria-label="Extension on show">
<div class="stage-in">
<div class="on-show">
<h1>Extensions</h1>
<div class="about">{about}</div>
<div class="steer" hidden><button type="button" data-step="-1">Previous</button><button type="button" data-step="1">Next</button></div>
</div>
<div class="shot">{shot}</div>
</div>
</section>"""


def card(package, size, sample=None):
    """One package on the wall. Its button, which extensions.js shows, puts
    what is in the template on the stage."""
    i, name = package.info, e(package.info["name"])
    about, shot = on_stage(package, size, sample)
    return (
        f'<li class="tile app"{colours(package)} data-id="{package.id}" data-name="{name}">'
        f'<template><div class="about">{about}</div><div class="shot">{shot}</div></template>'
        f'<button type="button" class="try" hidden aria-pressed="false"><span class="vh">Show {name} above</span></button>'
        f'{bit(package, sample)}<h3>{name}</h3><p class="meta">{kind(package)}</p><p class="does">{e(i["description"])}</p>'
        f'<p class="acts">{download(package, "get")}</p>{details(package, size)}</li>')


def content(packages, sizes, repo, release):
    """What the page has between the header and the footer (#1146, #1325):
    one package on the stage, all of them on the wall, how to install and
    share them at the end. `release` is the newest release as (major, minor,
    patch)."""
    old = ".".join(map(str, TOO_OLD))
    early, needs = "", f" You need a Text³ newer than {old}."
    if release <= TOO_OLD:
        early = (f'<p class="early wrap">Text³ {old} cannot install these yet. Until the next release, use the '
                 f'<a href="{repo}/releases/tag/nightly">nightly build</a>.</p>\n')
        needs = ""
    shown = samples()
    lead = next((p for p in packages if p.id == LEAD), packages[0] if packages else None)
    top = stage(lead, sizes[lead.id], shown.get(lead.id)) if lead else '<div class="wrap page"><h1>Extensions</h1></div>'
    order = sorted(packages, key=lambda p: p is not lead)
    cards = "".join(card(p, sizes[p.id], shown.get(p.id)) for p in order)
    return f"""{early}{top}
<div class="bar-row"><a href="#share">Share an extension</a><a href="#install">How to install</a></div>
<p class="said vh" role="status"></p>
<h2 class="vh">All extensions</h2>
<ul class="wall pkgs" role="list">{cards}</ul>
<div class="wrap page"><div class="pair sec">
<section id="install"><h2>Install an extension</h2>
<ol class="steps"><li>Download a .zip file.{needs}</li>
<li>In Text³, choose Tools › Extensions › Install Extension from File… and pick the file.</li>
<li>Check what it contains, then choose Install.</li></ol>
<div class="notes"><p>An extension is data only and runs no code. A recipe changes text only when you run it, and one Undo reverts it.</p>
<p>If your browser unpacked the file, choose Install Extension from Folder… instead.</p>
<p>Before installing, Text³ shows a SHA-256. It should match the one in the details here. It covers the files inside, not the .zip.</p></div></section>
<section id="share"><h2>Share an extension</h2>
<p class="intro">Made an extension? Attach its .zip to the form on GitHub, and we will look at it before it is added. You need a GitHub account.</p>
<p class="actions"><a class="btn" href="{repo}/issues/new?template=share-extension.yml">Share an extension</a> <a class="btn" href="{repo}/wiki/Extension-packages">Make your own extension</a></p></section>
</div>
</div>
<script src="extensions.js" defer></script>"""


def main():
    packages, errors = load()
    if errors:
        raise SystemExit("\n".join(errors))
    if len(sys.argv) > 1:
        pack(packages, sys.argv[1])
    for p in packages:
        print(sha256(p.files), p.id)


if __name__ == "__main__":
    main()
