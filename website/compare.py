"""The comparison pages (#1309): Text³ beside one other editor, with the
measured results of docs/performance/scoreboard.json and facts checked on
the other program's own pages on CHECKED. Every fact about it has its source
here; say plainly where it is the better choice. Nothing of its texts or
pictures is copied, and its name only names it (docs/BRAND.md)."""
from gallery import e

CHECKED = "2 January 2027"
TEXT3 = {
    "price": "Free, every feature", "licence": "MPL 2.0", "languages": "40",
    "extend": "Language, theme and recipe packages; none that run code",
    "macros": "Recorded, saved and played many times",
}

PAGES = (
    {
        "file": "notepad-plus-plus.html", "name": "Notepad++", "system": "Windows",
        "title": "Text³ and Notepad++ compared: speed, memory and features",
        "desc": "Text³ and Notepad++ measured on the same Windows PC, what each does, and where Notepad++ is the better choice. Text³ also runs on macOS and Linux.",
        "lead": "Both are free, open-source editors. Notepad++ is for Windows; Text³ runs on Windows, macOS and Linux.",
        "site": "https://notepad-plus-plus.org/",
        "facts": (
            ("Systems", "Windows 10 and 11, macOS 11 or later, Linux", "Windows 8.1, 10 and 11",
             "https://github.com/notepad-plus-plus/notepad-plus-plus/blob/master/SUPPORTED_SYSTEM.md"),
            ("Price", TEXT3["price"], "Free", "https://notepad-plus-plus.org/"),
            ("Licence", TEXT3["licence"], "GNU GPL", "https://github.com/notepad-plus-plus/notepad-plus-plus"),
            ("Languages highlighted", TEXT3["languages"], "About 90, and your own",
             "https://npp-user-manual.org/docs/programing-languages/"),
            ("Extensions", TEXT3["extend"], "Plugins that run code, with a manager",
             "https://npp-user-manual.org/docs/plugins/"),
            ("Macros", TEXT3["macros"], "Recorded, saved and played many times",
             "https://npp-user-manual.org/docs/macros/"),
        ),
        "other": (
            "You rely on a plugin. Text³ has none that run code.",
            "You want a finished program. Text³ is a pre-alpha: expect changes and some faults.",
            "You need a language Text³ does not highlight, or Windows 8.1 or 32-bit Windows.",
        ),
        "ours": (
            "You use more than one system: Text³ is the same on Windows, macOS and Linux, and has a set of shortcuts like those of Notepad++.",
            "You want a Markdown preview, JSON, XML and YAML trees, a CSV grid and file comparison without adding anything.",
            "You open large logs: files of any size open in the log viewer, with a filter and follow mode.",
        ),
    },
    {
        "file": "coteditor.html", "name": "CotEditor", "system": "macOS",
        "title": "Text³ and CotEditor compared: speed, memory and features",
        "desc": "Text³ and CotEditor measured on the same Mac, what each does, and where CotEditor is the better choice. Text³ also runs on Windows and Linux.",
        "lead": "Both are free, open-source editors. CotEditor is made for the Mac alone; Text³ runs on macOS, Windows and Linux.",
        "site": "https://coteditor.com/",
        "facts": (
            ("Systems", "macOS 11 or later, Windows 10 and 11, Linux", "macOS 26 or later",
             "https://github.com/coteditor/CotEditor"),
            ("Price", TEXT3["price"], "Free", "https://coteditor.com/"),
            ("Licence", TEXT3["licence"], "Apache 2.0", "https://github.com/coteditor/CotEditor"),
            ("Languages highlighted", TEXT3["languages"], "More than 60", "https://coteditor.com/"),
            ("Extensions", TEXT3["extend"], "Your own scripts, in AppleScript, Python, shell and others",
             "https://coteditor.com/"),
            ("Vertical text", "No", "Yes", "https://coteditor.com/"),
        ),
        "other": (
            "You write scripts for your editor. CotEditor runs them in several languages; Text³ runs none.",
            "You write vertical Japanese or Chinese text.",
            "You want a finished program made with Apple's own controls. Text³ is a pre-alpha: expect changes and some faults.",
        ),
        "ours": (
            "You also work on Windows or Linux, or your Mac has a macOS older than 26.",
            "You want a Markdown preview, JSON, XML and YAML trees, a CSV grid and file comparison beside the text.",
            "You record macros, or open large logs with a filter and follow mode.",
        ),
    },
)


def scroll(label, caption, head, body):
    return (f'<div class="scroll" tabindex="0" role="region" aria-label="{e(label)}"><table class="score two">'
            f"<caption>{caption}</caption><thead><tr><td></td>{head}</tr></thead><tbody>{body}</tbody></table></div>")


def on(page, sb):
    """The results on the system both run on."""
    return next(s for s in sb["systems"] if s["name"] == page["system"])


def ahead(page, sb, num):
    """The tests the other editor won, for the head of the page: taken from
    the results, so that they are neither left out nor out of date. `num`
    turns a shown value into a number."""
    won = []
    for row in sb["rows"]:
        values = on(page, sb)["cells"].get(row, {}).get("all", {})
        ours, other = values.get("Text³"), values.get(page["name"])
        if ours and other and num(other) < num(ours):
            won.append(f"{row[0].lower()}{row[1:]} ({other} against {ours})")
    return [f"These matter most to you, where it was ahead: {'; '.join(won)}."] if won else []


def measured(page, sb):
    """Every test; one without a figure for the other editor says so."""
    system = on(page, sb)
    rows = []
    for row in sb["rows"]:
        values = system["cells"].get(row, {}).get("all", {})
        if "Text³" not in values:
            continue
        cells = "".join(f"<td>{e(values.get(n, 'No result')).replace(' ', '&nbsp;')}</td>" for n in ("Text³", page["name"]))
        rows.append(f'<tr><th scope="row">{e(row)}</th>{cells}</tr>')
    names = "".join(f'<th scope="col">{e(n)}<span class="sub">{e(system["versions"][n])}</span></th>'
                    for n in ("Text³", page["name"]))
    return scroll("Measured", e(f"{system['name']} computer with {system['machine']}, {system['date']}. Medians; lower is better."),
                  names, "".join(rows))


def facts(page):
    rows = "".join(f'<tr><th scope="row">{e(what)}</th><td>{e(ours)}</td><td><a href="{source}">{e(other)}</a></td></tr>'
                   for what, ours, other, source in page["facts"])
    names = f'<th scope="col">Text³</th><th scope="col">{e(page["name"])}</th>'
    return scroll("What each is", e(f"{page['name']}'s own pages, read on {CHECKED}; each link is the source."), names, rows)


def points(items):
    return '<ul class="steps">' + "".join(f"<li>{e(i)}</li>" for i in items) + "</ul>"


def content(page, sb, repo, num):
    name = e(page["name"])
    return f"""<div class="wrap page">
<div class="page-top"><h1>Text³ and {name}</h1><a href="./#download">Download Text³</a></div>
<p class="intro">{e(page['lead'])}</p>
<div class="pair">
<section><h2>Choose <a href="{page['site']}">{name}</a> if</h2>{points([*ahead(page, sb, num), *page['other']])}</section>
<section><h2>Choose Text³ if</h2>{points(page['ours'])}</section>
</div>
<section class="sec"><h2>Measured on the same computer</h2>
{measured(page, sb)}
<p><a href="{repo}/blob/main/docs/PERFORMANCE.md">Method, machine, versions and all numbers</a></p></section>
<section class="sec"><h2>What each is</h2>
{facts(page)}
<p>Something wrong here? <a href="{repo}/issues">Tell us</a> and we will correct it. {name} is a separate project that has nothing to do with Text³.</p></section>
</div>"""
