#!/usr/bin/env python3
"""Answer a "Share an extension" or "Share a theme" issue (#1325): what is in
the package or theme, or what to correct. Run by check-shared.yml.

What was sent is from a stranger. It is only parsed, in memory and within
limits, with the rules the website uses; nothing of it is written to disk or
run, and its words are only shown inside a code block. Nothing is published
by this: a maintainer looks at every one."""
import http.client
import io
import json
import os
import re
import sys
import urllib.request
import zipfile
import zlib

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, os.path.join(ROOT, "website"))
import extensions  # noqa: E402
import gallery  # noqa: E402
from gallery import Bad  # noqa: E402

API = "https://api.github.com/repos/Zanttux/text3"
MARK = "<!-- text3 shared check -->"
# Only what GitHub itself stores for an issue is fetched, never another link.
ATTACHED = re.compile(r"https://github\.com/user-attachments/files/[0-9]+/[A-Za-z0-9._-]+\.zip(?![\w./-])", re.ASCII)
MAX_ZIP = 2 * 1024 * 1024
# What the archivers of macOS and Windows add by themselves.
JUNK = re.compile(r"(?:^|/)(?:__MACOSX/.*|\.DS_Store|Thumbs\.db|desktop\.ini)$")


def section(body, title):
    """The answer under `title` in an issue made with a form."""
    found = re.search(rf"^### {re.escape(title)}[ \t]*\n(.*?)(?=^### |\Z)", body.replace("\r\n", "\n"), re.M | re.S)
    return found[1].strip() if found else None


def read_zip(data, name):
    """(id, {path: bytes}) of a package .zip, or Bad. The files may be in one
    folder, which then names the package, or at the top: the .zip does then."""
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as z:
            entries = z.infolist()
            if len(entries) > 4 * extensions.MAX_FILES:
                raise Bad(f"more than {extensions.MAX_FILES} files")
            entries = [i for i in entries if not i.is_dir() and not JUNK.search(i.filename)]
            tops = {i.filename.split("/")[0] for i in entries}
            inside = len(tops) == 1 and all("/" in i.filename for i in entries)
            id = tops.pop() if inside else re.sub(r"\.zip\Z", "", name)
            extensions.check_id(id)
            files = {}
            for i in entries:
                path = i.filename[len(id) + 1:] if inside else i.filename
                most = limit(path)
                if path in files:
                    raise Bad(f"{path!r} is in the .zip twice")
                if i.flag_bits & 1:
                    raise Bad("the .zip has a password")
                # As the app. Python also reads other kinds, but not within a
                # limit: a small .zip of those can fill the memory.
                if i.compress_type not in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED):
                    raise Bad("the .zip is packed in a way Text³ does not read: use the usual one, Deflate")
                if (i.external_attr >> 16) & 0o170000 not in (0, 0o100000):
                    raise Bad(f"{path}: not a plain file")
                # The size in the .zip can be untrue, so no more is read.
                with z.open(i) as f:
                    files[path] = f.read(most + 1)
                if len(files[path]) > most:
                    raise Bad(f"{path}: larger than {most // 1024} KB")
                if len(files) > extensions.MAX_FILES:
                    raise Bad(f"more than {extensions.MAX_FILES} files")
    except (zipfile.BadZipFile, zlib.error, NotImplementedError, EOFError, OSError, ValueError, RuntimeError):
        raise Bad("the .zip cannot be read") from None
    if "package.toml" not in files or len(files) < 2:
        raise Bad("package.toml and at least one language, theme or recipe are needed")
    return id, files


def limit(path):
    """How large the file at `path` may be; Bad if it does not belong."""
    folder, slash, _ = path.partition("/")
    if folder.lower() == "code":
        raise Bad(f"code: {extensions.NO_CODE}")
    if path == "package.toml":
        return extensions.MAX_MANIFEST
    if not slash or folder not in extensions.PARTS:
        raise Bad(f"{path!r} does not belong in a package")
    extensions.file_name(path)
    return extensions.MAX_FILE


def block(lines):
    """`lines`, which may hold a stranger's words, as a code block: no link,
    picture, mention or markup in them works there."""
    def plain(line):
        line = "".join(c if c.isprintable() else " " for c in line)
        return (line[:400] + "…" if len(line) > 400 else line).replace("`", "'")
    return "```text\n" + "\n".join(map(plain, lines)) + "\n```"


def refused(what, why):
    return f"{what} cannot be added yet:\n\n{block([why])}\n\nCorrect it and edit the issue. It is then checked again."


def accepted(what, lines):
    return (f"{what} can be read, and this is what is in it:\n\n{block(lines)}\n\n"
            "Nothing more is needed from you now. A maintainer looks at it before it is added.")


def package_answer(answer, fetch):
    links = list(dict.fromkeys(ATTACHED.findall(answer)))
    if not links:
        return ("No .zip file is attached to this issue, so there is nothing to check automatically. "
                "If you gave a link to a repository, a maintainer looks at it. Otherwise edit the issue and drop the .zip in it.")
    if len(links) > 1:
        return "More than one .zip file is attached. Edit the issue so that it has one package."
    try:
        data = fetch(links[0])
    except (OSError, http.client.HTTPException):
        return "The .zip file could not be fetched from GitHub. Edit the issue and attach it again."
    try:
        if len(data) > MAX_ZIP:
            raise Bad(f"the .zip is larger than {MAX_ZIP // 1024 // 1024} MB")
        p = extensions.check(*read_zip(data, links[0].rsplit("/", 1)[1]))
        for other in extensions.load()[0]:
            if other.id == p.id or other.info["name"].casefold() == p.info["name"].casefold():
                raise Bad(f"{other.info['name']} ({other.id}) is already on the page: choose another name and folder name, "
                          "or say in a comment that this replaces it")
    except Bad as err:
        return refused("The extension", str(err))
    i = p.info
    return accepted("The extension", [
        f"{i['name']} {i['version']} by {i['author']}, {p.licence}", i["description"],
        *(f"Language: {name} ({' '.join(files)})" for name, files in p.languages),
        *(f"Theme: {t.name} ({'dark' if t.dark else 'light'})" for t in p.themes),
        *(f"Recipe: {name}" for name in p.recipes), f"SHA-256: {extensions.sha256(p.files)}"])


def theme_text(body):
    """The pasted file. Its comments may look like the form's headings, so it
    ends where the form's code block does."""
    found = re.search(r"^### Theme file[ \t]*\n\s*```ini\n(.*?)^```[ \t]*$", body.replace("\r\n", "\n"), re.M | re.S)
    return found[1] if found else section(body, "Theme file")


def taken_names():
    """The names in the app's theme list (gallery_themes_load in themes.rs
    compares them too), the gallery and the packages, in lower case."""
    with open(os.path.join(ROOT, "crates", "text3-app", "src", "themes.rs"), encoding="utf-8") as f:
        source = f.read()
    bundled = source[source.index("BUNDLED: ["):]
    names = re.findall(r'\(\s*"[a-z0-9-]+",\s*"([^"]+)"', bundled[:bundled.index("\n];")])
    themes = gallery.load()[0] + [t for p in extensions.load()[0] for t in p.themes]
    return {n.casefold() for n in ["system", "light", "dark", "high contrast", *names, *(t.name for t in themes)]}


def theme_answer(text):
    name = re.search(r"^[ \t]*name[ \t]*=(.*)$", text, re.M)
    # As the files of themes/ are named; a name without a-z or 0-9 gets its
    # file name from the maintainer.
    stem = re.sub(r"[^a-z0-9]+", "-", name[1].lower()).strip("-")[:40].strip("-") if name else ""
    file = (stem or "theme") + ".theme"
    if gallery.DEVICE_RE.fullmatch(file):
        file = "theme.theme"
    try:
        t = gallery.parse(file, text.encode("utf-8", "replace"))
        if t.name.casefold() in taken_names():
            raise Bad(f"the name {t.name} is already used in Text³ or on its website")
    except Bad as err:
        return refused("The theme", str(err))
    return accepted("The theme", [f"{t.name} ({'dark' if t.dark else 'light'}) by {t.author}, {t.licence}",
                                  "Every text in it is readable on its background."])


def download(url):
    """At most one byte over the limit, and without the job's token."""
    with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "text3-check"}), timeout=30) as r:
        return r.read(MAX_ZIP + 1)


def answer(body, fetch=download):
    """The comment for an issue, or None when it is not from a share form."""
    files, theme = section(body, "Files"), section(body, "Theme file")
    if files is not None and section(body, "Extension name") is not None:
        return package_answer(files, fetch)
    if theme is not None and section(body, "Theme name") is not None:
        return theme_answer(theme_text(body))
    return None


def api(path, data=None, method=None):
    request = urllib.request.Request(
        API + path, None if data is None else json.dumps(data).encode(), method=method,
        headers={"User-Agent": "text3-check", "Accept": "application/vnd.github+json",
                 "Authorization": "Bearer " + os.environ["GITHUB_TOKEN"]})
    with urllib.request.urlopen(request, timeout=30) as r:
        return json.load(r)


def post(number, text, api=api):
    """One comment for an issue, however often it is edited."""
    body = f"{MARK}\n{text}"
    for page in range(1, 11):
        comments = api(f"/issues/{number}/comments?per_page=100&page={page}")
        for c in comments:
            if c["user"]["login"] == "github-actions[bot]" and c["body"].startswith(MARK):
                if c["body"] != body:
                    api(f"/issues/comments/{int(c['id'])}", {"body": body}, "PATCH")
                return
        if len(comments) < 100:
            break
    api(f"/issues/{number}/comments", {"body": body}, "POST")


def main():
    with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as f:
        issue = json.load(f)["issue"]
    text = answer(issue["body"] or "")
    if text:
        post(int(issue["number"]), text)


if __name__ == "__main__":
    main()
